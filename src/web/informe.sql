SELECT JSON_OBJECT(
 'ID',t.id,'Trabajo',t.codigo,'Fecha',DATE_FORMAT(t.fecha_retiro,'%Y-%m-%d'),
 'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica,'ID paciente',p.id,
 'Dentista',d.nombre_completo,'ID dentista',d.id,'Teléfono',d.telefono,
 'Clínica',c.razon_social,'Comuna',c.comuna,'Dirección',c.direccion,
 'Técnicos',COALESCE((SELECT GROUP_CONCAT(w.nombre_completo ORDER BY w.id SEPARATOR ', ')
 FROM trabajo_tecnico tt JOIN trabajador w ON w.id=tt.trabajador_id WHERE tt.trabajo_id=t.id),''),
 'Tipo',t.tipo,'Material',COALESCE(f.material,r.estructura),'Estado',t.estado,
 'Descripción',t.descripcion,'Cantidad',COALESCE(f.cantidad_unidades,r.cantidad_piezas),
 'Unitario',CAST(COALESCE(f.valor_unitario,r.valor_unitario) AS CHAR),
 'Total',CAST(COALESCE(30000+f.cantidad_unidades*f.valor_unitario,35000+r.cantidad_piezas*r.valor_unitario) AS CHAR),
 'Receptor',JSON_EXTRACT(d.receptor,'$')
)
FROM trabajo_dental t
JOIN paciente p ON p.id=t.paciente_id
JOIN dentista d ON d.id=t.dentista_id
JOIN clinica c ON c.id=t.clinica_id
LEFT JOIN protesis_fija f ON f.trabajo_id=t.id
LEFT JOIN protesis_removible r ON r.trabajo_id=t.id
