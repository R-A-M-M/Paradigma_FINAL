# 📚 Biblioteca – CRUD con Rust, Axum y MySQL

Aplicación web para administrar una biblioteca. Implementa un **CRUD completo**
(Create, Read, Update, Delete) sobre **4 tablas relacionadas** de MySQL, con el servidor escrito en **Rust**.

## Guión explicativo del programa

### 1. ¿Qué hace?
Permite registrar autores, libros, socios y préstamos. Desde el navegador se puede
crear, ver, editar y eliminar registros de cada tabla.

### 2. Base de datos (`schema.sql`)
| Tabla | Descripción | Relaciones |
|---|---|---|
| `autores` | Escritores de los libros | — |
| `libros` | Libros de la biblioteca | `autor_id` → `autores.id` |
| `socios` | Personas que piden prestado | — |
| `prestamos` | Qué socio tiene qué libro | `libro_id` → `libros.id`, `socio_id` → `socios.id` |

Las **llaves foráneas** mantienen la integridad: no se puede borrar un autor con libros,
ni un libro/socio con préstamos (la app muestra un mensaje claro).

### 3. Servidor (`src/main.rs`)
- **Axum** (sobre **Tokio**) crea el servidor y sirve la carpeta `public/`.
- **sqlx** gestiona el pool de conexiones a MySQL.
- La función `tabla()` describe cada tabla (columnas y consulta con `JOIN`) y con ella se
  generan las mismas 4 rutas REST para todas:

| Operación | Método | Ruta | SQL | Función Rust |
|---|---|---|---|---|
| Create | POST | `/api/:tabla` | `INSERT` | `crear` |
| Read | GET | `/api/:tabla` | `SELECT` (con `JOIN`) | `listar` |
| Update | PUT | `/api/:tabla/:id` | `UPDATE` | `actualizar` |
| Delete | DELETE | `/api/:tabla/:id` | `DELETE` | `borrar` |

- Consultas **parametrizadas** (`?` + `.bind()`) contra inyección SQL, y nombres de tabla
  validados con `tabla()`.
- La función `err()` traduce los errores de MySQL (1451, 1452, 1062) a mensajes legibles.

### 4. Frontend (`public/index.html`)
Una sola página con pestañas por tabla. Con `fetch` consume la API, dibuja el formulario
y la tabla dinámicamente, y las llaves foráneas se eligen con listas desplegables.

## Instalación y uso
Requisitos: [Rust](https://rustup.rs) (cargo) y MySQL 8.

```bash
mysql -u root -p < schema.sql      # 1. Crear la base de datos
cp .env.example .env               # 2. Editar DATABASE_URL con tu contraseña
cargo run                          # 3. Compilar y ejecutar
```
Abrir **http://localhost:3000**

## Estructura
```
biblioteca-crud-rust/
├── public/index.html   # interfaz
├── src/main.rs         # servidor + API REST
├── schema.sql          # tablas y datos de ejemplo
├── Cargo.toml          # dependencias
├── .env.example
└── README.md
```

## Subir a GitHub
```bash
git init
git add .
git commit -m "CRUD biblioteca con Rust, Axum y MySQL"
git branch -M main
git remote add origin https://github.com/TU_USUARIO/biblioteca-crud-rust.git
git push -u origin main
```
> El `.gitignore` evita subir `target/` y tu archivo `.env`.
