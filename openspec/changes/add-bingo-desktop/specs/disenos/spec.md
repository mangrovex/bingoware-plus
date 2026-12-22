## ADDED Requirements

### Requirement: Diseños de tabla
El sistema MUST permitir crear, editar y eliminar varios diseños (colores, símbolo de la casilla libre y tipo de cuadrícula)
y elegir uno para cada serie.

#### Scenario: COMP-030 Editar un diseño
- **WHEN** se guarda un cambio en un diseño
- **THEN** las series que lo usan se ven e imprimen con el cambio

#### Scenario: COMP-031 Eliminar un diseño
- **WHEN** se elimina un diseño que alguna serie usa
- **THEN** la serie conserva su aspecto

#### Scenario: COMP-034 Impresión
- **WHEN** se crea el PDF de una serie
- **THEN** las tablas llevan el diseño de la serie
