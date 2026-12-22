## ADDED Requirements

### Requirement: Pantalla del público
El sistema MUST ofrecer una segunda ventana con el bolillero, la bola actual, las anteriores y el tablero.

#### Scenario: COMP-040 Sincronía
- **WHEN** sale, se registra o se deshace una bola, o se reinicia la partida
- **THEN** la pantalla del público muestra lo mismo que la de quien dirige

#### Scenario: COMP-041 Sin resultados
- **WHEN** hay tablas ganadoras
- **THEN** la pantalla del público no muestra tablas ni ganadoras

#### Scenario: COMP-042 Segundo monitor
- **WHEN** hay un segundo monitor o proyector y se abre la pantalla del público
- **THEN** aparece en él a pantalla completa

### Requirement: Pantalla de quien dirige
El sistema MUST mostrar a quien dirige el bolillero, las bolas, las tablas ganadoras y la verificación de una tabla.

#### Scenario: COMP-043 Cierre
- **WHEN** se cierra la ventana de quien dirige
- **THEN** se cierra también la del público
