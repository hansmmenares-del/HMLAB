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
