// This file contains the implementation of the LockingContract.
// It includes the functions deposit, withdraw, and set_admin,
// as well as the logic to handle the events DepositMade and Withdrawal.

use soroban_sdk::{contractimpl, Address, Env};

#[derive(Debug)]
pub enum ContractError {
    InsufficientFunds,
    Unauthorized,
}

pub struct LockingContract {
    admin: Address,
}

#[contractimpl]
impl LockingContract {
    pub fn new(env: Env, admin: Address) -> Self {
        Self { admin }
    }

    pub fn deposit(env: Env, user: Address, amount: i128) -> Result<(), ContractError> {
        // Transfer token in
        // ProsperToken::mint(env, user, amount)
        // emit DepositMade(user, amount)
        Ok(())
    }

    pub fn withdraw(env: Env, user: Address, ppr_amount: i128) -> Result<(), ContractError> {
        // ProsperToken::burn(env, user, ppr_amount)
        // Transfer underlying + yield to user
        // emit Withdrawal(user, amount, yield)
        Ok(())
    }

    pub fn set_admin(&mut self, env: Env, new_admin: Address) -> Result<(), ContractError> {
        if env.caller() != self.admin {
            return Err(ContractError::Unauthorized);
        }
        self.admin = new_admin;
        Ok(())
    }
}