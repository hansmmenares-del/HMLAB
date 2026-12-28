-- Normaliza únicamente registros huérfanos que tienen IDs de demostración anómalos.
-- No modifica registros reales con trabajos, pacientes o relaciones asociadas.
SET @fk = @@FOREIGN_KEY_CHECKS;
SET FOREIGN_KEY_CHECKS=0;

UPDATE paciente
SET id=7
WHERE id=32982398
  AND identificador_clinica='PAC-003'
  AND nombre_completo='Alvaro Maurelia'
  AND NOT EXISTS (SELECT 1 FROM trabajo_dental WHERE paciente_id=32982398);

UPDATE dentista
SET id=3, clinica_id=3
WHERE id=39023
  AND nombre_completo='Hans Menares'
  AND clinica_id=9283982
  AND NOT EXISTS (SELECT 1 FROM trabajo_dental WHERE dentista_id=39023);

UPDATE clinica
SET id=3
WHERE id=9283982
  AND razon_social='Clinica feliz sonrisa'
  AND NOT EXISTS (SELECT 1 FROM trabajo_dental WHERE clinica_id=9283982);

UPDATE trabajador
SET id=5
WHERE id=8383
  AND nombre_completo='Mister alguien'
  AND NOT EXISTS (
    SELECT 1 FROM trabajo_dental
    WHERE responsable_retiro_trabajador_id=8383
  )
  AND NOT EXISTS (
    SELECT 1 FROM trabajo_tecnico
    WHERE trabajador_id=8383
  );

SET FOREIGN_KEY_CHECKS=@fk;

DROP PROCEDURE IF EXISTS seed_demo_hmlab;
DELIMITER //
CREATE PROCEDURE seed_demo_hmlab(IN cantidad INT)
BEGIN
  DECLARE i INT DEFAULT 1;
  DECLARE j INT;
  DECLARE p INT;
  DECLARE c INT;
  DECLARE d INT;
  DECLARE k INT;
  DECLARE w INT;
  DECLARE material_demo VARCHAR(30);
  DECLARE precio DECIMAL(12,2);
  DECLARE q INT;

  IF cantidad IS NULL OR cantidad < 1 THEN
    SET cantidad=30;
  ELSEIF cantidad>500 THEN
    SET cantidad=500;
  END IF;

  -- Las pruebas anteriores se eliminan por su marca, sin borrar datos reales.
  DELETE FROM trabajo_dental
  WHERE descripcion LIKE '[DEMO]%';

  INSERT IGNORE INTO clinica(id,razon_social,direccion,comuna,telefono) VALUES
    (4,'Clínica Demo Centro','Av. Demo 100','Santiago','+56 2 1111 1111'),
    (5,'Clínica Demo Norte','Av. Norte 200','Independencia','+56 2 2222 2222'),
    (6,'Clínica Demo Sur','Av. Sur 300','San Miguel','+56 2 3333 3333');

  INSERT IGNORE INTO dentista(id,clinica_id,nombre_completo,telefono,receptor) VALUES
    (4,4,'Dentista Demo 1','+56 9 4000 0001',NULL),
    (5,5,'Dentista Demo 2','+56 9 4000 0002',NULL),
    (6,6,'Dentista Demo 3','+56 9 4000 0003',NULL);

  SET i=1;
  WHILE i<=cantidad DO
    SET p=7+i;
    INSERT IGNORE INTO paciente(id,identificador_clinica,nombre_completo)
    VALUES(p,CONCAT('DEMO-',LPAD(i,3,'0')),CONCAT('Paciente Demo ',i));
    SET i=i+1;
  END WHILE;

  SET i=1;
  WHILE i<=cantidad DO
    SET j=900000+i;
    SET p=7+i;
    SET c=4+MOD(i-1,3);
    SET d=c;
    SET k=1+MOD(i-1,5);
    SET q=1+MOD(i+3,10);
    SET precio=ELT(k,45000,52000,38000,16000,28000)+500*MOD(i,9);

    IF k<=3 THEN
      SET material_demo=ELT(k,'ZIRCONIA','DISILICATO_DE_LITIO','METAL_PORCELANA');
    ELSE
      SET material_demo=ELT(k-3,'ACRILICA','METALICA');
    END IF;

    INSERT INTO trabajo_dental(
      codigo,paciente_id,clinica_id,dentista_id,descripcion,
      fecha_retiro,responsable_retiro_tipo,responsable_retiro_nombre,
      responsable_retiro_telefono,tipo,estado
    )
    VALUES(
      CONCAT('LAB-',LPAD(j,6,'0')),p,c,d,
      CONCAT('[DEMO] Trabajo de demostración ',i),
      TIMESTAMP(DATE_SUB(CURDATE(),INTERVAL MOD(17*i,180) DAY),'10:00:00'),
      'EXTERNO',CONCAT('Retiro Demo ',i),'240000000',
      IF(k<=3,'FIJA','REMOVIBLE'),
      IF(MOD(i,3)=0,'REGISTRADO','RETIRADO')
    );

    SET w=LAST_INSERT_ID();
    IF k<=3 THEN
      INSERT INTO protesis_fija(trabajo_id,material,cantidad_unidades,valor_unitario)
      VALUES(w,material_demo,q,precio);
    ELSE
      INSERT INTO protesis_removible(trabajo_id,estructura,cantidad_piezas,valor_unitario)
      VALUES(w,material_demo,q,precio);
    END IF;

    SET i=i+1;
  END WHILE;
END//
DELIMITER ;

CALL seed_demo_hmlab(30);
DROP PROCEDURE seed_demo_hmlab;

SELECT COUNT(*) AS trabajos_demo
FROM trabajo_dental
WHERE descripcion LIKE '[DEMO]%';
