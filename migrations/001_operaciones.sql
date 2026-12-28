-- MariaDB 11. Aplicar una vez sobre laboratorio_dental antes del despliegue.
CREATE TABLE IF NOT EXISTS hm_perfil (
 nombre VARCHAR(64) COLLATE utf8mb4_bin PRIMARY KEY,
 permiso ENUM('tecnico','secretaria','admin') NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
INSERT IGNORE INTO hm_perfil VALUES ('Técnico','tecnico'),('Secretaría','secretaria'),('Administrador','admin');
CREATE TABLE IF NOT EXISTS hm_usuario (
 usuario VARCHAR(64) COLLATE utf8mb4_bin PRIMARY KEY,
 perfil VARCHAR(64) COLLATE utf8mb4_bin NOT NULL REFERENCES hm_perfil(nombre) ON UPDATE CASCADE,
 clave VARCHAR(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
ALTER TABLE dentista ADD COLUMN IF NOT EXISTS receptor JSON NULL;
CREATE TABLE IF NOT EXISTS hm_cuenta (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 fecha DATETIME DEFAULT CURRENT_TIMESTAMP,
 autor VARCHAR(64) NOT NULL,
 detalle JSON NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS hm_tarifa (
 id INT AUTO_INCREMENT PRIMARY KEY,
 concepto VARCHAR(150) NOT NULL UNIQUE,
 precio DECIMAL(14,2) UNSIGNED NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
