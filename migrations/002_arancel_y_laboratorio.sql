CREATE TABLE IF NOT EXISTS hm_laboratorio (
  id TINYINT UNSIGNED PRIMARY KEY,
  nombre VARCHAR(150) NOT NULL,
  propietario VARCHAR(150) NOT NULL,
  correo_personal VARCHAR(150) NOT NULL,
  correo_laboratorio VARCHAR(150) NOT NULL,
  telefono VARCHAR(50) NOT NULL,
  direccion VARCHAR(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

INSERT INTO hm_laboratorio
  (id,nombre,propietario,correo_personal,correo_laboratorio,telefono,direccion)
VALUES
  (1,'Laboratorio Dental HM','Hans Menares','Hansmenares@hotmail.com','Laboratoriohmdental@outlook.es',
   '+56984202937','Presidente Jose Batlle y Ordoñez, 4502 of 203, Nuñoa')
ON DUPLICATE KEY UPDATE
  nombre=VALUES(nombre),
  propietario=VALUES(propietario),
  correo_personal=VALUES(correo_personal),
  correo_laboratorio=VALUES(correo_laboratorio),
  telefono=VALUES(telefono),
  direccion=VALUES(direccion);

ALTER TABLE hm_tarifa
  ADD COLUMN IF NOT EXISTS categoria VARCHAR(80) NULL AFTER concepto;

INSERT INTO hm_tarifa (concepto,categoria,precio) VALUES
('Emax y Circonio (Corona, Carilla, Onlay, Inlay)','Prótesis fija',98000),
('Corona metal ceramica','Prótesis fija',68000),
('Corona sobre implante','Prótesis fija',78500),
('Inlay-Onlay Cerómero','Prótesis fija',48000),
('Inlay-Onlay Metálico','Prótesis fija',48000),
('Pilar sobre implante Emax','Implante',68000),
('Cerámica gingival por pieza','Implante',15000),
('Tallado Pilar por pieza','Implante',14500),
('Pilar colado de implante (no incluye Ucla)','Implante',28000),
('Pilar angulado de implante','Implante',48500),
('Muñón metálico','Implante',42500),
('Solo colado de muñón metalico','Implante',28000),
('Muñón estético fibra resina','Implante',42000),
('Ucla','Implante',38000),
('Perno Sandri Preformado (mas plásticos)','Implante',42500),
('Punto soldadura láser','Implante',30000),
('Duralay por pieza','Implante',8000),
('Provisorio por pieza','Implante',18000),
('Encerado de diagnóstico por pieza','Implante',7000),
('Encerado de diagnóstico por grupo','Implante',24000),
('Prótesis ADMODUM','Prótesis removible',580000),
('Prótesis sobre implante provisional','Prótesis removible',120000),
('Prótesis Barra Dolder, Pilar Barra Pilar','Prótesis removible',220000),
('Segmento adicional a Barra Dolder','Prótesis removible',45000),
('Prótesis sobre Perno Sandri','Prótesis removible',82000),
('Prótesis acrílica total','Prótesis removible',82000),
('Prótesis acrílica parcial','Prótesis removible',82000),
('Prótesis unilateral acrílica','Prótesis removible',42000),
('Base metálica','Prótesis removible',120000),
('Plano de relajación Mixto Duro-Blando','Prótesis removible',48500),
('Plano de relajación Staback-Acrílico, Mantenedor de espacio','Prótesis removible',36000),
('Reparaciones','Reparaciones y accesorios',40000),
('Rodete de altura','Reparaciones y accesorios',6500),
('Cubeta individual','Reparaciones y accesorios',6500),
('Modelos de estudio','Reparaciones y accesorios',6000),
('Guía quirúrgica','Reparaciones y accesorios',32000),
('Cubeta de blanqueamiento','Reparaciones y accesorios',12000)
ON DUPLICATE KEY UPDATE precio=VALUES(precio), categoria=VALUES(categoria);
