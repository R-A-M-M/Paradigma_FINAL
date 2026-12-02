use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
    Json, Router,
};
use serde_json::{json, Value};
use sqlx::{mysql::{MySqlDatabaseError, MySqlPoolOptions}, MySqlPool, Row};
use tower_http::services::ServeDir;

type Res<T> = Result<T, (StatusCode, Json<Value>)>;

// Describe cada tabla: columnas editables y consulta para listar (con JOIN).
// La consulta devuelve cada fila como un objeto JSON en la columna `j`.
struct Tabla {
    campos: &'static [&'static str],
    listar: &'static str,
}

fn tabla(nombre: &str) -> Option<Tabla> {
    match nombre {
        "autores" => Some(Tabla {
            campos: &["nombre", "nacionalidad"],
            listar: "SELECT JSON_OBJECT('id', id, 'nombre', nombre, 'nacionalidad', nacionalidad) AS j
                     FROM autores ORDER BY id",
        }),
        "libros" => Some(Tabla {
            campos: &["titulo", "anio", "autor_id"],
            listar: "SELECT JSON_OBJECT('id', l.id, 'titulo', l.titulo, 'anio', l.anio,
                            'autor', a.nombre, 'autor_id', l.autor_id) AS j
                     FROM libros l JOIN autores a ON a.id = l.autor_id ORDER BY l.id",
        }),
        "socios" => Some(Tabla {
            campos: &["nombre", "email"],
            listar: "SELECT JSON_OBJECT('id', id, 'nombre', nombre, 'email', email) AS j
                     FROM socios ORDER BY id",
        }),
        "prestamos" => Some(Tabla {
            campos: &["libro_id", "socio_id", "fecha_prestamo", "fecha_devolucion"],
            listar: "SELECT JSON_OBJECT('id', p.id, 'libro', l.titulo, 'socio', s.nombre,
                            'fecha_prestamo', p.fecha_prestamo, 'fecha_devolucion', p.fecha_devolucion,
                            'libro_id', p.libro_id, 'socio_id', p.socio_id) AS j
                     FROM prestamos p JOIN libros l ON l.id = p.libro_id
                     JOIN socios s ON s.id = p.socio_id ORDER BY p.id",
        }),
        _ => None,
    }
}

// Descripción de las tablas para que el frontend dibuje formularios y pestañas.
async fn meta() -> Json<Value> {
    Json(json!({
        "autores": {"label": "Autores", "fields": [
            {"name": "nombre", "label": "Nombre", "type": "text", "required": true},
            {"name": "nacionalidad", "label": "Nacionalidad", "type": "text"}]},
        "libros": {"label": "Libros", "fields": [
            {"name": "titulo", "label": "Título", "type": "text", "required": true},
            {"name": "anio", "label": "Año", "type": "number"},
            {"name": "autor_id", "label": "Autor", "type": "select", "fk": "autores", "show": "nombre", "required": true}]},
        "socios": {"label": "Socios", "fields": [
            {"name": "nombre", "label": "Nombre", "type": "text", "required": true},
            {"name": "email", "label": "Email", "type": "email"}]},
        "prestamos": {"label": "Préstamos", "fields": [
            {"name": "libro_id", "label": "Libro", "type": "select", "fk": "libros", "show": "titulo", "required": true},
            {"name": "socio_id", "label": "Socio", "type": "select", "fk": "socios", "show": "nombre", "required": true},
            {"name": "fecha_prestamo", "label": "Fecha préstamo", "type": "date", "required": true},
            {"name": "fecha_devolucion", "label": "Fecha devolución", "type": "date"}]}
    }))
}

fn error(codigo: StatusCode, msg: &str) -> (StatusCode, Json<Value>) {
    (codigo, Json(json!({ "error": msg })))
}

fn no_tabla() -> (StatusCode, Json<Value>) {
    error(StatusCode::NOT_FOUND, "Tabla no válida")
}

// Traduce errores de MySQL a mensajes comprensibles.
fn err(e: sqlx::Error) -> (StatusCode, Json<Value>) {
    let numero = e
        .as_database_error()
        .and_then(|d| d.try_downcast_ref::<MySqlDatabaseError>())
        .map(|m| m.number());
    let msg = match numero {
        Some(1451) => "No se puede borrar: hay registros que dependen de este.".to_string(),
        Some(1452) => "El registro relacionado no existe.".to_string(),
        Some(1062) => "Ya existe un registro con ese valor único.".to_string(),
        _ => e.to_string(),
    };
    error(StatusCode::BAD_REQUEST, &msg)
}

// Convierte el JSON recibido en valores a enlazar (vacío -> NULL).
fn valores(tb: &Tabla, body: &Value) -> Vec<Option<String>> {
    tb.campos
        .iter()
        .map(|c| match &body[*c] {
            Value::Null => None,
            Value::String(s) if s.is_empty() => None,
            Value::String(s) => Some(s.clone()),
            otro => Some(otro.to_string()),
        })
        .collect()
}

// READ
async fn listar(State(pool): State<MySqlPool>, Path(t): Path<String>) -> Res<Json<Value>> {
    let tb = tabla(&t).ok_or_else(no_tabla)?;
    let filas = sqlx::query(tb.listar).fetch_all(&pool).await.map_err(err)?;
    let datos: Vec<Value> = filas.iter().map(|f| f.get::<Value, _>("j")).collect();
    Ok(Json(Value::Array(datos)))
}

// CREATE
async fn crear(
    State(pool): State<MySqlPool>,
    Path(t): Path<String>,
    Json(body): Json<Value>,
) -> Res<(StatusCode, Json<Value>)> {
    let tb = tabla(&t).ok_or_else(no_tabla)?;
    let marcas = vec!["?"; tb.campos.len()].join(",");
    let sql = format!("INSERT INTO {} ({}) VALUES ({})", t, tb.campos.join(","), marcas);
    let mut q = sqlx::query(&sql);
    for v in valores(&tb, &body) {
        q = q.bind(v);
    }
    let r = q.execute(&pool).await.map_err(err)?;
    Ok((StatusCode::CREATED, Json(json!({ "id": r.last_insert_id() }))))
}

// UPDATE
async fn actualizar(
    State(pool): State<MySqlPool>,
    Path((t, id)): Path<(String, u64)>,
    Json(body): Json<Value>,
) -> Res<Json<Value>> {
    let tb = tabla(&t).ok_or_else(no_tabla)?;
    let sets: Vec<String> = tb.campos.iter().map(|c| format!("{c}=?")).collect();
    let sql = format!("UPDATE {} SET {} WHERE id=?", t, sets.join(","));
    let mut q = sqlx::query(&sql);
    for v in valores(&tb, &body) {
        q = q.bind(v);
    }
    q.bind(id).execute(&pool).await.map_err(err)?;
    Ok(Json(json!({ "ok": true })))
}

// DELETE
async fn borrar(
    State(pool): State<MySqlPool>,
    Path((t, id)): Path<(String, u64)>,
) -> Res<Json<Value>> {
    tabla(&t).ok_or_else(no_tabla)?;
    let sql = format!("DELETE FROM {} WHERE id=?", t);
    sqlx::query(&sql).bind(id).execute(&pool).await.map_err(err)?;
    Ok(Json(json!({ "ok": true })))
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("Falta DATABASE_URL en el archivo .env");
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("No se pudo conectar a MySQL");

    let app = Router::new()
        .route("/api/meta", get(meta))
        .route("/api/:t", get(listar).post(crear))
        .route("/api/:t/:id", put(actualizar).delete(borrar))
        .fallback_service(ServeDir::new("public"))
        .with_state(pool);

    let puerto: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", puerto)).await.unwrap();
    println!("Servidor en http://localhost:{puerto}");
    axum::serve(listener, app).await.unwrap();
}
