## ADDED Requirements

### Requirement: Generar series de tablas de bingo
El sistema MUST generar series de 1 a 5000 tablas 5×5 donde B usa 1–15, I 16–30, N 31–45, G 46–60 y O 61–75.

#### Scenario: COMP-001 Números por columna
- **WHEN** se genera una serie
- **THEN** cada columna contiene solo números de su rango y ninguno repetido

#### Scenario: COMP-002 Tablas únicas
- **WHEN** se genera una serie de 5000 tablas
- **THEN** no hay dos tablas iguales

#### Scenario: COMP-003 Casilla libre
- **WHEN** se elige casilla libre al centro, en posición aleatoria o sin casilla libre
- **THEN** cada tabla tiene la casilla libre según lo elegido

### Requirement: Conservar las series
El sistema MUST guardar cada serie con un código único y SHALL impedir que una serie nueva reemplace a otra.

#### Scenario: COMP-004 Código repetido
- **WHEN** se crea una serie con un código que ya existe
- **THEN** se rechaza y la serie anterior queda intacta

#### Scenario: COMP-005 Persistencia
- **WHEN** se cierra y se vuelve a abrir la aplicación
- **THEN** la serie y su partida siguen como estaban

### Requirement: Importar series de Bingoware
El sistema MUST importar archivos `set.X.dat` de Bingoware conservando números y orden de las tablas.

#### Scenario: COMP-006 Importar archivo válido
- **WHEN** se importa un archivo de Bingoware 1.5
- **THEN** se crea una serie con las mismas tablas

#### Scenario: COMP-007 Archivo no válido
- **WHEN** el archivo está dañado o no es de Bingoware
- **THEN** se rechaza con un mensaje y no se crea nada
