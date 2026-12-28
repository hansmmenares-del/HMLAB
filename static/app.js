document.addEventListener('DOMContentLoaded', function () {
  // Confirmation before deleting and loading state while a POST request runs.
  document.querySelectorAll('form').forEach(function (form) {
    form.addEventListener('submit', function (event) {
      var mensaje = form.getAttribute('data-confirm');
      if (mensaje && !window.confirm(mensaje)) {
        event.preventDefault();
        return;
      }
      if ((form.getAttribute('method') || 'get').toLowerCase() === 'post') {
        form.querySelectorAll('button[type="submit"], button:not([type])').forEach(function (boton) {
          if (!boton.dataset.textoOriginal) {
            boton.dataset.textoOriginal = boton.textContent;
          }
          if (boton.name) return;
          boton.disabled = true;
          boton.textContent = 'Procesando...';
        });
      }
    });
  });

  // Work form: show only the fields of the selected prosthesis type.
  var tipo = document.getElementById('tipo');
  var camposFija = document.getElementById('campos-fija');
  var camposRemovible = document.getElementById('campos-removible');
  if (tipo && camposFija && camposRemovible) {
    var actualizarTipo = function () {
      camposFija.hidden = tipo.value !== 'Prótesis fija';
      camposRemovible.hidden = tipo.value !== 'Prótesis removible';
    };
    tipo.addEventListener('change', actualizarTipo);
    actualizarTipo();
  }

  // Work form: show the field for the selected responsible type.
  var tipoResponsable = document.getElementById('tipo_responsable');
  var campoIdTrabajador = document.getElementById('campo-id-trabajador');
  var campoTelefono = document.getElementById('campo-telefono-responsable');
  if (tipoResponsable && campoIdTrabajador && campoTelefono) {
    var actualizarResponsable = function () {
      campoIdTrabajador.hidden = tipoResponsable.value !== 'TRABAJADOR';
      campoTelefono.hidden = tipoResponsable.value !== 'EXTERNO';
    };
    tipoResponsable.addEventListener('change', actualizarResponsable);
    actualizarResponsable();
  }
});

// Restore buttons if the browser shows a cached page with the Back button.
window.addEventListener('pageshow', function () {
  document.querySelectorAll('button[disabled]').forEach(function (boton) {
    boton.disabled = false;
    if (boton.dataset.textoOriginal) {
      boton.textContent = boton.dataset.textoOriginal;
    }
  });
});

document.addEventListener('DOMContentLoaded', () => {
  const byId = id => document.getElementById(id);
  if (byId('ids')) byId('ids').value = new URLSearchParams(location.search).get('ids') || '';
  byId('imprimir')?.addEventListener('click', () => window.print());
  document.querySelectorAll('[data-visible]').forEach(box => {
    box.onchange = () => document.querySelectorAll('[data-dato]').forEach(item => {
      if (item.dataset.dato === box.dataset.visible) item.hidden = !box.checked;
    });
  });
  if (!byId('informe')) return;
  const rows = Array.from(byId('resultados').tBodies[0].rows, row => ({
    row, fields: Object.fromEntries(Array.from(row.querySelectorAll('[data-k]'),
      cell => [cell.dataset.k, cell.textContent]))
  }));
  const filters = Array.from(document.querySelectorAll('[data-filtro]'));
  const value = id => byId(id)?.value || '';
  const lower = s => s.toLocaleLowerCase('es');
  const number = n => n.toLocaleString('es-CL', {maximumFractionDigits: 2});

  function chart(visible) {
    const groups = new Map();
    visible.forEach(({fields}) => {
      const key = fields[value('grupo')] || 'Sin datos';
      const amount = value('medida') === 'Cantidad' ? 1 : Number(fields.Total);
      groups.set(key, (groups.get(key) || 0) + amount);
    });
    const total = Array.from(groups.values()).reduce((a,b) => a+b, 0);
    const figure = byId('figura'), legend = byId('leyenda');
    figure.replaceChildren();
    legend.replaceChildren();
    figure.removeAttribute('style');
    if (!total) { figure.textContent = 'Sin valores para graficar'; return; }
    let start = 0;
    const stops = [];
    groups.forEach((amount, label) => {
      const color = 'hsl(' + (stops.length * 137 + 184) % 360 + ' 60% 40%)';
      const end = start + amount / total * 100;
      const line = document.createElement('p');
      line.textContent = label + ' · ' + number(amount) + ' (' + number(end-start) + '%)';
      line.style.borderLeft = '12px solid ' + color;
      line.style.paddingLeft = '8px';
      if (value('tipoGrafico') === 'Barras') {
        const bar = document.createElement('div');
        bar.style.cssText = 'height:12px;background:' + color + ';width:' + (end-start) + '%';
        line.append(bar);
      }
      legend.append(line);
      stops.push(color + ' ' + start + '% ' + end + '%');
      start = end;
    });
    figure.hidden = value('tipoGrafico') === 'Barras';
    if (!figure.hidden) {
      figure.style.background = 'conic-gradient(' + stops.join(',') + ')';
      if (value('tipoGrafico') === 'Anillo') figure.style.mask = 'radial-gradient(circle,transparent 34%,black 35%)';
    }
  }
  function update() {
    const visible = rows.filter(({row,fields:f}) => {
      row.hidden = !filters.every(i => lower(f[i.dataset.filtro]).includes(lower(i.value))) ||
        !Object.values(f).some(v => lower(v).includes(lower(value('texto')))) ||
        (value('desde') && f.Fecha < value('desde')) || (value('hasta') && f.Fecha > value('hasta')) ||
        (value('minimo') && +f.Total < +value('minimo')) || (value('maximo') && +f.Total > +value('maximo'));
      return !row.hidden;
    });
    byId('resumen').textContent = visible.length + ' registros' +
      ('Total' in rows[0].fields ? ' · $' + number(visible.reduce((n,r) => n + Number(r.fields.Total),0)) : '');
    if (!byId('visual').hidden) chart(visible);
  }
  byId('informe').addEventListener('input', update);
  byId('grafico').onclick = () => {
    byId('visual').hidden = !byId('visual').hidden;
    byId('grafico').textContent = byId('visual').hidden ? 'Mostrar gráfico' : 'Ocultar gráfico';
    update();
  };
  byId('facturar')?.addEventListener('click', () => {
    const ids = rows.filter(r => !r.row.hidden && r.row.querySelector('input').checked).map(r => r.fields.ID);
    if (!ids.length) return window.alert('Seleccione trabajos visibles.');
    location.assign('/cuentas?ids=' + ids.join(','));
  });
  update();
});

document.getElementById('sii')?.addEventListener('submit', async event => {
  event.preventDefault();
  const form = event.currentTarget;
  const ambiente = form.elements.ambiente.value;
  if (!confirm('¿Enviar el archivo seleccionado al SII en ' + ambiente + '?')) return;
  const output = document.getElementById('respuesta');
  const button = form.querySelector('button');
  button.disabled = true;
  output.textContent = 'Enviando…';
  try {
    const r = await fetch('/sii', {method: 'POST', redirect: 'error',
      headers: {'x-csrf-token': form.dataset.token, 'x-ambiente': ambiente},
      body: form.elements.archivo.files[0]});
    output.textContent = await r.text() || 'HTTP ' + r.status;
  } catch {
    output.textContent = 'Sin confirmación. Consulte el SII antes de reintentar.';
  } finally { button.disabled = false; }
});
