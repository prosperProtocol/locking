#![no_std]
use soroban_sdk::token::TokenClient;
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, panic_with_error};
use soroban_sdk::{Env, Address, Symbol};
use soroban_sdk::{IntoVal, symbol_short};

const ADMIN_KEY: &str = "ADMIN";
const INDEX_YIELD: &str = "YIELD";
const INDEX_ACTIVO: &str = "ACTIVO";

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StrategyStatus {
    Active,
    Expired,
    Completed,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strategy {
    pub user: Address,
    pub memo: u64,
    pub amount: i128,
    pub pct: i128,
    pub token: Address,
    pub created_at: u64,
    pub expires_at: u64,
    pub status: StrategyStatus,
}

#[contracterror]
#[derive(Debug, PartialEq, Eq)]
pub enum YieldError {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    ManagerNotSet = 3,
    InvalidPercentage = 4,
    InvalidStatus = 5,
    NotEnoughBalance = 6,
    InvalidStrategy = 7,
    StrategyStillActive = 8,
}

pub struct YieldDistributorClient<'a> {
    env: &'a Env,
    contract_id: &'a Address,
}

impl<'a> YieldDistributorClient<'a> {
    pub fn new(env: &'a Env, contract_id: &'a Address) -> Self {
        Self { env, contract_id }
    }

    fn set_pct_y(&self, pct: u32, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("set_pct"),
            (pct,).into_val(self.env),
        );
    }

    fn set_token_y(&self, token_id: Symbol, token: &Address, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("set_token"),
            (token_id, token).into_val(self.env),
        );
    }

    fn set_strat_y(&self, user: &Address, memo: &u64, amount: &i128, token_id: Symbol, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("set_strat"),
            (user, memo, amount, token_id).into_val(self.env),
        );
    }

    fn get_strat_y(&self, user: &Address, memo: &u64, auth_source: &Address) -> Result<Strategy, YieldError> {
        auth_source.require_auth();
        self.env.invoke_contract::<Result<Strategy, YieldError>>(
            self.contract_id,
            &symbol_short!("get_strat"),
            (user, memo).into_val(self.env),
        )
    }

    fn get_all_strats_y(&self, user: &Address, auth_source: &Address) -> soroban_sdk::Vec<Strategy> {
        auth_source.require_auth();
        self.env.invoke_contract::<soroban_sdk::Vec<Strategy>>(
            self.contract_id,
            &soroban_sdk::Symbol::new(self.env, "get_all_strats"),
            (user,).into_val(self.env),
        )
    }

    fn accrue_y(&self, user: &Address, memo: &u64, amount: &i128, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("accrue"),
            (user, memo, amount).into_val(self.env),
        );
    }

    fn get_apy_y(&self, user: &Address, memo: &u64, auth_source: &Address) -> i128 {
        auth_source.require_auth();
        self.env.invoke_contract::<i128>(
            self.contract_id,
            &symbol_short!("get_apy"),
            (user, memo).into_val(self.env),
        )
    }

    fn set_s_exp_y(&self, user: &Address, memo: &u64, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("set_s_exp"),
            (user, memo).into_val(self.env),
        );
    }

    fn set_s_cmp_y(&self, user: &Address, memo: &u64, auth_source: &Address) {
        auth_source.require_auth();
        self.env.invoke_contract::<()> (
            self.contract_id,
            &symbol_short!("set_s_cmp"),
            (user, memo).into_val(self.env),
        );
    }

    fn withdraw_y(&self, amount: i128, user: &Address, memo: &u64, auth_source: &Address) -> Result<Strategy, YieldError> {
        auth_source.require_auth();
        self.env.invoke_contract::<Result<Strategy, YieldError>>(
            self.contract_id,
            &symbol_short!("withdraw"),
            (amount, user, memo).into_val(self.env),
        )
    }
}

#[contract]
pub struct LockingContract;

#[contractimpl]
impl LockingContract {
    pub fn initialize(env: &Env, admin: Address) {
        if env.storage().instance().has(&ADMIN_KEY) {
            panic_with_error!(&env, YieldError::AlreadyInitialized);
        }

        admin.require_auth();

        env.storage().instance().set(&ADMIN_KEY, &admin);
    }

    fn get_admin(env: &Env) -> Address {
        let admin: Address = env.storage().instance().get(&ADMIN_KEY)
            .unwrap_or_else(|| panic_with_error!(env, YieldError::NotInitialized));
        admin
    }

    pub fn set_yield(
        env: &Env,
        token: Address,
    ) {
        let admin = Self::get_admin(&env);
        admin.require_auth();

        env.storage().instance().set(&INDEX_YIELD, &token);
    }

    fn get_yield(env: &Env) -> Address {
        env.storage().instance().get(&INDEX_YIELD)
            .unwrap_or_else(|| panic_with_error!(env, YieldError::NotInitialized))
    }

    pub fn set_activo(
        env: &Env,
        activo_id: Symbol,
        activo: Address,
    ) {
        let admin = Self::get_admin(&env);
        admin.require_auth();

        env.storage().instance().set(&(Symbol::new(env, INDEX_ACTIVO), activo_id), &activo);
    }

    fn get_activo(env: &Env, activo_id: Symbol) -> Address {
        env.storage().instance().get(&(Symbol::new(env, INDEX_ACTIVO), activo_id))
            .unwrap_or_else(|| panic_with_error!(env, YieldError::NotInitialized))
    }

    pub fn set_pct(env: &Env, pct: u32) {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        token_client.set_pct_y(pct, &admin);
    }

    pub fn set_token(env: &Env, token_id: Symbol, token: Address) {
        let admin = Self::get_admin(env);
        let token_y = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token_y);
        token_client.set_token_y(token_id, &token, &admin);
    }

    pub fn set_strat(env: &Env, user: Address, memo: u64, amount: i128, token_id: Symbol) {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        token_client.set_strat_y(&user, &memo, &amount, token_id, &admin);
    }

    // Funcion para verificar strategy si esta vencida entonces cambia el status y mintea.
    pub fn end_stkg(env: &Env, user: Address, memo: u64) {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        let strategy = token_client.get_strat_y(&user, &memo, &admin).unwrap();
        let now = env.ledger().timestamp();
        if now < strategy.expires_at {
            panic_with_error!(&env, YieldError::StrategyStillActive);
        }
        token_client.set_s_exp_y(&user, &memo, &admin);
    }

    pub fn get_apy(env: &Env, user: Address, memo: u64) -> i128 {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        token_client.get_apy_y(&user, &memo, &admin)
    }

    pub fn accrue(env: Env, user: Address, memo: u64, amount: i128) {
        let admin = Self::get_admin(&env);
        let token = Self::get_yield(&env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(&env, &token);
        token_client.accrue_y(&user, &memo, &amount, &admin);
    }

    pub fn set_s_exp(env: Env, user: Address, memo: u64) {
        let admin = Self::get_admin(&env);
        let token = Self::get_yield(&env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(&env, &token);
        token_client.set_s_exp_y(&user, &memo, &admin);
    }

    pub fn set_s_cmp(env: Env, user: Address, memo: u64) {
        let admin = Self::get_admin(&env);
        let token = Self::get_yield(&env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(&env, &token);
        token_client.set_s_cmp_y(&user, &memo, &admin);
    }

    pub fn withdraw(env: Env, amount: i128, user: Address, memo: u64, activo_id: Symbol) {
        let admin = Self::get_admin(&env);
        admin.require_auth();
        let token = Self::get_yield(&env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(&env, &token);
        let _withdraw = token_client.withdraw_y(amount, &user, &memo, &admin);
        let activo = Self::get_activo(&env, activo_id);
        let activo_client: TokenClient<'_> = TokenClient::new(&env, &activo);
        activo_client.transfer(&admin, &user, &amount);
    }

    pub fn get_strat(env: &Env, user: Address, memo: u64) -> Result<Strategy, YieldError> {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        token_client.get_strat_y(&user, &memo, &admin)
    }

    pub fn get_all_strats(env: &Env, user: Address) -> soroban_sdk::Vec<Strategy> {
        let admin = Self::get_admin(env);
        let token = Self::get_yield(env);
        let token_client: YieldDistributorClient<'_> = YieldDistributorClient::new(env, &token);
        token_client.get_all_strats_y(&user, &admin)
    }
}