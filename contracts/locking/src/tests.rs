#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation}, Env, IntoVal};

#[test]
fn test_auth() {
    let env = Env::default();
    env.mock_all_auths();
    // we just want to see if the contracts can compile and run with mocked auths
}
