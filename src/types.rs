// Este archivo define los tipos y estructuras utilizados en el contrato.

pub type Address = String;

pub struct Env {
    // Aquí se pueden definir los campos necesarios para el entorno
}

pub struct ContractError {
    // Aquí se pueden definir los campos necesarios para los errores del contrato
}

pub struct LockingContract {
    // Aquí se pueden definir los campos necesarios para el contrato
}

pub struct DepositEvent {
    pub user: Address,
    pub amount: i128,
}

pub struct WithdrawalEvent {
    pub user: Address,
    pub amount: i128,
    pub yield_amount: i128,
}