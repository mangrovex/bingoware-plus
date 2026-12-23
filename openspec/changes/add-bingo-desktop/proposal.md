# Aplicación de escritorio para bingo: tablas y bolillero

## Why
Bingoware 1.5 (PHP, 2003) resuelve bien un bingo presencial, pero exige servidor web y PHP antiguo.
Se necesita lo mismo como aplicación de escritorio, sin servidor y sin internet.
Lo justifica el pedido de Manuel (2026-12-22): generar tablas de **bingo, no loto**; sacar bolas con un
bolillero virtual; y verificar si alguna tabla del conjunto generado hace bingo.

## What Changes
- Nueva aplicación Tauri 2 (`bingoware/`), con la lógica en Rust y la interfaz en HTML, CSS y JavaScript.
- `tablas`: series de tablas 5×5 con números del 1 al 75, sin tablas repetidas dentro de la serie.
- `juego`: bolillero automático o registro manual, figuras ganadoras y verificación en cada bola.
- `premios`: registro de la tabla que canta, sorteo del premio si cantan varias y premio consuelo.
- `pantallas`: una ventana para quien dirige y otra para el público.
- `disenos`: biblioteca de diseños de tabla.
- `canto`: voz que canta cada bola con un dicho editable.
- `impresion`: PDF A4 con 1, 2 o 4 tablas por hoja.

## Fuera de alcance
- Loto y bingo de 90 bolas. Bingo en línea, apuestas y cobros.
- Bingos de otro máximo (Bingoware permitía cambiar el 75 en el código).
- Página de reglas al reverso de cada tabla (queda un texto de pie).

## Diferencias con Bingoware
- No hay tablas repetidas en una serie (el original no lo comprobaba).
- Se puede deshacer la última bola y verificar una tabla concreta.
- Las ganadoras muestran con qué bola ganaron.
- Las figuras incluidas no se editan; se pueden crear todas las figuras propias que se quiera.

## Impact
- El código PHP no se modifica ni se reutiliza. Los gráficos son nuevos.
- Los archivos de Bingoware 1.5 no traen licencia, pero su página en SourceForge indica GPL versión 2 y su FAQ permite
  convertirlo si sigue siendo libre. Esta versión es código nuevo, se presenta como fork y agradece a su autor.

## Decisiones de Manuel (2026-12-22)
- La aplicación se llama **Bingoware Plus** y se publica con licencia AGPL-3.0 o posterior.
- Si varias tablas cantan con la misma bola, todas ganan: se sortea el premio y las restantes reciben premio consuelo.

- Se pueden crear varios diseños y figuras propias.
- Hay dos pantallas: la primera muestra el bolillero y las bolas; la otra muestra lo mismo más las tablas ganadoras
  y la verificación de una tabla.
- Una figura no termina al detectar la tabla ganadora, sino cuando quien dirige registra la tabla que cantó bingo.
  Si nadie canta, se siguen sacando bolas. Después continúa con las demás figuras.
- La línea es horizontal o vertical, no diagonal. Con cuatro esquinas y línea, primero se juegan las cuatro esquinas.

## Preguntas abiertas
- pregunta: se asume que el sorteo del premio es entre las tablas que cantaron, no entre todas las que completaron la figura. ¿Es correcto?
