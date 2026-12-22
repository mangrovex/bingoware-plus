## ADDED Requirements

### Requirement: Cantar las bolas
El sistema MUST cantar en voz alta cada bola que sale o se registra, con letra, número y un dicho, usando la voz del sistema
y sin necesidad de internet. El dicho SHALL verse también en las dos pantallas.

#### Scenario: COMP-060 Dicho por bola
- **WHEN** sale una bola
- **THEN** se dice su letra y número seguidos de su dicho, por ejemplo «Be, 11. Las canillas del flaco»

#### Scenario: COMP-061 Editar
- **WHEN** se cambia un dicho, la voz o la velocidad
- **THEN** el cambio se conserva al reabrir, y se puede volver a los dichos originales

#### Scenario: COMP-062 Sorteo automático
- **WHEN** el canto dura más que el intervalo del sorteo automático
- **THEN** la siguiente bola espera a que termine

#### Scenario: COMP-063 Silenciar
- **WHEN** se desactiva la voz o los chistes
- **THEN** las bolas salen sin voz, o solo con letra y número

### Requirement: Anunciar los bingos
El sistema MUST anunciar en voz alta la figura y la tabla solo después de que quien dirige registra la tabla que cantó.

#### Scenario: COMP-064 Anuncio
- **WHEN** se presiona la tabla que cantó
- **THEN** se dice, por ejemplo, «¡Bingo! Cuatro esquinas para la tabla 61» y el nombre del jugador si lo tiene
- **AND** antes de presionarla no se dice nada, aunque la figura esté completa

#### Scenario: COMP-065 Sorteo
- **WHEN** cantan varias tablas y se sortea el premio
- **THEN** se anuncia la tabla que se lleva el premio y las que reciben premio consuelo

#### Scenario: COMP-066 Sin cortar la bola
- **WHEN** se presiona la tabla mientras se canta una bola
- **THEN** el anuncio espera a que termine

