# Locking Contract

Este proyecto implementa un contrato inteligente llamado `LockingContract` utilizando Rust y Soroban. El contrato permite a los usuarios depositar y retirar tokens, así como establecer un administrador para el contrato.

## Estructura del Proyecto

El proyecto tiene la siguiente estructura de archivos:

```
locking-contract
├── src
│   ├── lib.rs          # Punto de entrada de la biblioteca
│   ├── contract.rs     # Implementación del LockingContract
│   └── types.rs        # Definición de tipos y estructuras
├── Cargo.toml          # Configuración del proyecto Rust
├── README.md           # Documentación del proyecto
└── tests
    └── integration.rs  # Pruebas de integración
```

## Funcionalidades

### LockingContract

- **Funciones:**
  - `deposit`: Permite a los usuarios depositar tokens (USDC/Worldcoin) en el contrato.
  - `withdraw`: Permite a los usuarios retirar tokens y los rendimientos acumulados.
  - `set_admin`: Permite establecer un administrador para el contrato.

- **Eventos:**
  - `DepositMade(user, amount)`: Emitido cuando un usuario realiza un depósito.
  - `Withdrawal(user, amount, yield)`: Emitido cuando un usuario retira tokens.

## Instrucciones

Para compilar y ejecutar el contrato, asegúrate de tener Rust y Soroban instalados. Luego, puedes usar los siguientes comandos:

1. Compilar el proyecto:
   ```
   cargo build
   ```

2. Ejecutar las pruebas:
   ```
   cargo test
   ```

## Contribuciones

Las contribuciones son bienvenidas. Si deseas contribuir, por favor abre un issue o envía un pull request.