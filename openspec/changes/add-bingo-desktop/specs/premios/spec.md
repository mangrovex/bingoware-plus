## ADDED Requirements

### Requirement: Terminar una figura cuando alguien canta
Detectar una tabla ganadora no termina la figura. El sistema MUST seguir sacando bolas hasta que quien dirige registre
la tabla que cantó bingo, y SHALL continuar con las demás figuras activas.

#### Scenario: COMP-024 Nadie canta
- **WHEN** una o más tablas completan una figura y nadie canta
- **THEN** la figura sigue en juego y la puede ganar cualquier tabla que la complete, también con una bola posterior

#### Scenario: COMP-023 Canta una tabla
- **WHEN** quien dirige registra una tabla que completó la figura
- **THEN** la figura termina y esa tabla recibe el premio, aunque otras también la hubieran completado

#### Scenario: COMP-050 Siguiente figura
- **WHEN** termina una figura y quedan otras activas
- **THEN** la partida continúa con las mismas bolas
- **AND** cuando terminan todas, no se sacan más bolas

#### Scenario: COMP-051 Orden libre
- **WHEN** alguien canta una figura antes de que termine otra
- **THEN** termina solo la figura cantada y la otra sigue en juego

#### Scenario: COMP-053 Primero cuatro esquinas
- **WHEN** están activas cuatro esquinas y línea
- **THEN** la línea no se puede cantar hasta que terminen las cuatro esquinas
- **AND** al empezar cuenta las bolas que ya salieron

#### Scenario: COMP-052 Corregir
- **WHEN** se registró una tabla por error y no ha salido otra bola ni se ha sorteado el premio
- **THEN** se puede anular y la figura vuelve a estar en juego

### Requirement: Repartir el premio entre las que cantan a la vez
Mientras no salga otra bola, el sistema MUST permitir registrar más tablas que cantaron la misma figura. Todas ganan:
el premio se sortea entre ellas y las restantes SHALL recibir premio consuelo.

#### Scenario: COMP-022 Sorteo
- **WHEN** se registraron dos o más tablas y se sortea el premio
- **THEN** una de ellas, con igual probabilidad, recibe el premio y las demás el premio consuelo
- **AND** el sorteo no se puede repetir

#### Scenario: COMP-025 Deshacer
- **WHEN** se deshace la bola con la que se cantó
- **THEN** la figura vuelve a estar en juego
