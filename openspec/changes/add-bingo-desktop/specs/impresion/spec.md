## ADDED Requirements

### Requirement: Imprimir tablas
El sistema MUST crear un PDF A4 del rango de tablas elegido, con 1, 2 o 4 por hoja, y con código, título, pie y nombre.

#### Scenario: COMP-020 Páginas
- **WHEN** se piden 10 tablas a 4 por hoja
- **THEN** el PDF tiene 3 páginas y contiene los 10 códigos

#### Scenario: COMP-021 No sobrescribir
- **WHEN** ya existe un PDF con el mismo nombre
- **THEN** se crea otro con un número adicional
