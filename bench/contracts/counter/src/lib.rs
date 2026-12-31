#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol};

const COUNT: Symbol = symbol_short!("COUNT");

#[contract]
pub struct Counter;

#[contractimpl]
impl Counter {
  /// Adds one, and says how many there are by now.
  pub fn increment(env: Env) -> u32 {
    let count: u32 = env.storage().instance().get(&COUNT).unwrap_or(0) + 1;
    env.storage().instance().set(&COUNT, &count);
    count
  }

  /// How many there are.
  pub fn count(env: Env) -> u32 {
    env.storage().instance().get(&COUNT).unwrap_or(0)
  }
}
