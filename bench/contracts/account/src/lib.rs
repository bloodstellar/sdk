#![no_std]
use soroban_sdk::{
  auth::{Context, CustomAccountInterface},
  contract, contracterror, contractimpl, contracttype,
  crypto::Hash,
  symbol_short, BytesN, Env, Symbol, Vec,
};

/// Why the account does not agree to something.
#[contracterror]
#[derive(Copy, Clone)]
#[repr(u32)]
pub enum Error {
  /// Fewer of its keys signed than it takes.
  NotEnough = 1,
  /// A key signed that does not belong to it.
  Unknown = 2,
  /// Those who signed are not in the order of their keys, or one is there twice.
  OutOfOrder = 3,
  /// No keys, keys that are not in order, or more of them needed than there are.
  Unusable = 4,
}

/// What one of the keys says to it.
#[contracttype]
#[derive(Clone)]
pub struct Signed {
  pub key: BytesN<32>,
  pub signature: BytesN<64>,
}

/// Whose keys they are, and how many of them it takes.
#[contracttype]
#[derive(Clone)]
pub struct Owners {
  pub keys: Vec<BytesN<32>>,
  pub needed: u32,
}

const OWNERS: Symbol = symbol_short!("Owners");

/// An account that several people share. Enough of them have to sign for whatever it does,
/// and all of them for who they are.
#[contract]
pub struct Account;

#[contractimpl]
impl Account {
  pub fn __constructor(env: Env, owners: Owners) -> Result<(), Error> {
    keep(&env, owners)
  }

  pub fn owners(env: Env) -> Owners {
    read(&env)
  }

  /// Gives the account to others.
  pub fn change(env: Env, owners: Owners) -> Result<(), Error> {
    env.current_contract_address().require_auth();
    keep(&env, owners)
  }
}

#[contractimpl]
impl CustomAccountInterface for Account {
  type Signature = Vec<Signed>;
  type Error = Error;

  /// The network asks this when a contract wants something of the account.
  fn __check_auth(
    env: Env,
    payload: Hash<32>,
    signed: Vec<Signed>,
    contexts: Vec<Context>,
  ) -> Result<(), Error> {
    let owners = read(&env);
    let mut last: Option<BytesN<32>> = None;
    for one in signed.iter() {
      if last.is_some_and(|before| before >= one.key) {
        return Err(Error::OutOfOrder);
      }
      if !owners.keys.contains(&one.key) {
        return Err(Error::Unknown);
      }
      env
        .crypto()
        .ed25519_verify(&one.key, &payload.clone().into(), &one.signature);
      last = Some(one.key);
    }
    let needed = if concerns_owners(&env, &contexts) {
      owners.keys.len()
    } else {
      owners.needed
    };
    if signed.len() < needed {
      return Err(Error::NotEnough);
    }
    Ok(())
  }
}

fn read(env: &Env) -> Owners {
  env.storage().instance().get(&OWNERS).unwrap()
}

fn keep(env: &Env, owners: Owners) -> Result<(), Error> {
  if owners.needed == 0 || owners.needed > owners.keys.len() {
    return Err(Error::Unusable);
  }
  for i in 1..owners.keys.len() {
    if owners.keys.get_unchecked(i - 1) >= owners.keys.get_unchecked(i) {
      return Err(Error::Unusable);
    }
  }
  env.storage().instance().set(&OWNERS, &owners);
  Ok(())
}

/// Whatever is asked of the account itself.
fn concerns_owners(env: &Env, contexts: &Vec<Context>) -> bool {
  let own = env.current_contract_address();
  contexts
    .iter()
    .any(|context| matches!(context, Context::Contract(call) if call.contract == own))
}
