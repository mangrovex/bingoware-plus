## ADDED Requirements

### Requirement: Sacar bolas
El sistema MUST sacar al azar bolas del 1 al 75 sin repetir, y SHALL permitir registrarlas a mano.

#### Scenario: COMP-010 Sin repetición
- **WHEN** se sacan 75 bolas
- **THEN** salen los 75 números una sola vez y la siguiente petición se rechaza

#### Scenario: COMP-011 Registro manual
- **WHEN** se registra un número fuera de 1–75 o que ya salió
- **THEN** se rechaza con un mensaje y la partida no cambia

#### Scenario: COMP-012 Sorteo uniforme
- **WHEN** se saca la primera bola en muchas partidas
- **THEN** cada número aparece con frecuencia similar

#### Scenario: COMP-013 Sorteo automático
- **WHEN** el sorteo automático está activo y una tabla completa una figura
- **THEN** el sorteo continúa, y se detiene cuando se registra una tabla que cantó

### Requirement: Verificar tablas ganadoras
Tras cada bola, el sistema MUST indicar todas las tablas en juego que completan alguna figura activa y con qué bola.

#### Scenario: COMP-014 Línea
- **WHEN** una tabla completa una fila o una columna
- **THEN** aparece como tabla que completó la línea, con la bola que la completó
- **AND** la diagonal no cuenta como línea

#### Scenario: COMP-015 Otras figuras
- **WHEN** una tabla completa exactamente las casillas de una figura activa
- **THEN** aparece como ganadora de esa figura, y no antes

#### Scenario: COMP-016 Tablas en juego
- **WHEN** se limita el número de tablas en juego
- **THEN** las tablas no repartidas no aparecen como ganadoras

#### Scenario: COMP-017 Verificar una tabla
- **WHEN** se consulta el número de una tabla
- **THEN** se muestra con sus casillas marcadas y si gana o no

### Requirement: Corregir y reiniciar
El sistema MUST permitir deshacer la última bola y reiniciar la partida sin alterar las tablas.

#### Scenario: COMP-018 Deshacer
- **WHEN** se deshace la última bola
- **THEN** desaparecen las ganadoras que dependían de ella

#### Scenario: COMP-019 Reiniciar
- **WHEN** se reinicia la partida
- **THEN** no quedan bolas ni figuras terminadas y se conservan tablas y figuras

### Requirement: Figuras propias
El sistema MUST permitir crear, editar y eliminar varias figuras propias con nombre, disponibles en todas las series.

#### Scenario: COMP-026 Ganar con una figura propia
- **WHEN** hay varias figuras propias activas y una tabla completa las casillas de una de ellas
- **THEN** aparece como ganadora de esa figura

#### Scenario: COMP-027 Biblioteca de figuras
- **WHEN** se guarda una figura con nombre único y al menos dos casillas
- **THEN** queda disponible al reabrir la aplicación; en otro caso se rechaza

#### Scenario: COMP-028 Figura en uso
- **WHEN** se intenta cambiar el dibujo con la partida empezada, o eliminar una figura activa en alguna serie
- **THEN** se rechaza e indica qué serie la usa

#### Scenario: COMP-032 Datos anteriores
- **WHEN** se abre una serie o partida de una versión anterior a la 0.3
- **THEN** conserva su color y su figura propia

#### Scenario: COMP-033 Biblioteca dañada
- **WHEN** el archivo de figuras o de diseños no se puede leer
- **THEN** se aparta con otro nombre, se avisa y la aplicación sigue funcionando
