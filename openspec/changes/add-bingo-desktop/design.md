# Diseño

## Decisiones
- **D1. Ganadoras calculadas, no guardadas.** Se obtienen de tablas + bolas + figuras. Bingoware guardaba marcas en
  cada tabla y listas de ganadoras. Así, deshacer una bola o cambiar una figura nunca deja datos incoherentes.
- **D2. Sorteo sin reposición en Rust.** Se elige entre las bolas que quedan con un generador criptográfico
  (`rand::rng`). La animación solo muestra un resultado ya decidido.
- **D3. Archivos JSON locales.** Un archivo por serie y otro por partida, escritos con archivo temporal y renombrado.
  Se descartó SQLite: son como máximo 5 000 tablas y siempre se leen completas.
- **D4. PDF generado en Rust.** Se descartó imprimir desde el webview porque cada sistema pagina distinto.
- **D5. Interfaz sin framework ni empaquetador.** No se usa Node ni npm: todo se compila con `cargo`.

- **D6. Completar y ganar son cosas distintas.** Qué tablas completaron una figura se calcula (D1). Quién ganó se guarda como
  cierre: figura, número de bolas, tablas que cantaron y premio, porque depende de lo que pasó en la sala.
  Una sola pulsación termina la figura; hasta la siguiente bola se pueden sumar tablas o corregir.

- **D7. Bibliotecas de figuras y diseños.** Son comunes a todas las series (`figuras.json`, `disenos.json`). La partida
  guarda el id de la figura; no se puede cambiar su dibujo con la partida empezada ni eliminarla en uso. La serie guarda
  una copia del diseño, que se actualiza al editarlo y permite eliminarlo de la biblioteca sin afectarla.
- **D8. Pantalla del público como segunda ventana.** Rust le envía un evento tras cada cambio con solo el título y las bolas:
  no recibe tablas ni ganadoras. Ambas ventanas animan el mismo tiempo antes de mostrar la bola.
- **D9. Voz del sistema.** Se usa la síntesis de voz del webview, que en macOS y Windows trae voces en español sin internet.
  Se descartó grabar audios: no permitiría editar los dichos. Solo canta la ventana de quien dirige, para no duplicar el sonido.

## Modelo de datos
- Serie: id, título, pie, casilla libre, nombres, diseño, tablas (25 números por filas; 0 = libre).
- Figura propia: id, nombre, máscara de 25 bits.
- Diseño: id, nombre, colores de encabezado, fondo y números, símbolo libre, tipo de cuadrícula.
- Partida: bolas en orden, tablas en juego, figuras activas, modo, cierres.

## Seguridad
Sin acceso a red. La interfaz solo llama a comandos propios; no tiene permisos sobre archivos ni procesos.
