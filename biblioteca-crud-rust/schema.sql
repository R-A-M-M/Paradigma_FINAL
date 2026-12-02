CREATE DATABASE IF NOT EXISTS biblioteca CHARACTER SET utf8mb4;
USE biblioteca;

CREATE TABLE autores (
  id INT AUTO_INCREMENT PRIMARY KEY,
  nombre VARCHAR(100) NOT NULL,
  nacionalidad VARCHAR(60)
);

CREATE TABLE libros (
  id INT AUTO_INCREMENT PRIMARY KEY,
  titulo VARCHAR(150) NOT NULL,
  anio INT,
  autor_id INT NOT NULL,
  FOREIGN KEY (autor_id) REFERENCES autores(id)
);

CREATE TABLE socios (
  id INT AUTO_INCREMENT PRIMARY KEY,
  nombre VARCHAR(100) NOT NULL,
  email VARCHAR(120) UNIQUE
);

CREATE TABLE prestamos (
  id INT AUTO_INCREMENT PRIMARY KEY,
  libro_id INT NOT NULL,
  socio_id INT NOT NULL,
  fecha_prestamo DATE NOT NULL,
  fecha_devolucion DATE,
  FOREIGN KEY (libro_id) REFERENCES libros(id),
  FOREIGN KEY (socio_id) REFERENCES socios(id)
);

INSERT INTO autores (nombre, nacionalidad) VALUES
  ('Gabriel García Márquez','Colombiana'), ('Isabel Allende','Chilena');
INSERT INTO libros (titulo, anio, autor_id) VALUES
  ('Cien años de soledad',1967,1), ('La casa de los espíritus',1982,2);
INSERT INTO socios (nombre, email) VALUES ('Ana Pérez','ana@correo.com');
INSERT INTO prestamos (libro_id, socio_id, fecha_prestamo) VALUES (1,1,'2026-12-01');
