#![no_std]
use soroban_sdk::{
  contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error,
  symbol_short, Address, Env, MuxedAddress, String, Symbol,
};

/// Why the token refuses something.
#[contracterror]
#[derive(Copy, Clone)]
pub enum Error {
  /// An amount below zero.
  Negative = 1,
  /// More than there is.
  NotEnough = 2,
  /// More than was allowed.
  NotAllowed = 3,
  /// An end that has passed already.
  TooLate = 4,
}

#[contractevent(data_format = "single-value")]
pub struct Mint {
  #[topic]
  pub to: Address,
  pub amount: i128,
}

#[contractevent(data_format = "single-value")]
pub struct Burn {
  #[topic]
  pub from: Address,
  pub amount: i128,
}

#[contractevent]
pub struct Transfer {
  #[topic]
  pub from: Address,
  #[topic]
  pub to: Address,
  /// The number of the one behind the address, if it stands for many.
  pub to_muxed_id: Option<u64>,
  pub amount: i128,
}

#[contractevent(data_format = "vec")]
pub struct Approve {
  #[topic]
  pub from: Address,
  #[topic]
  pub spender: Address,
  pub amount: i128,
  pub live_until_ledger: u32,
}

/// What the token is called and how its amounts are written.
#[contracttype]
struct About {
  decimals: u32,
  name: String,
  symbol: String,
}

#[contracttype]
struct Allowance {
  amount: i128,
  live_until_ledger: u32,
}

#[contracttype]
enum Key {
  Balance(Address),
  Allowance((Address, Address)),
}

const MINTER: Symbol = symbol_short!("Minter");
const ABOUT: Symbol = symbol_short!("About");

// a ledger is made about every five seconds
const DAY: u32 = 17_280;

/// A token as SEP-41 describes it. One address, the minter, can make more of it.
#[contract]
pub struct Token;

#[contractimpl]
impl Token {
  pub fn __constructor(env: Env, minter: Address, decimals: u32, name: String, symbol: String) {
    let instance = env.storage().instance();
    instance.set(&MINTER, &minter);
    instance.set(
      &ABOUT,
      &About {
        decimals,
        name,
        symbol,
      },
    );
  }

  /// Who can make more.
  pub fn minter(env: Env) -> Address {
    the_minter(&env)
  }

  /// Hands the right to make more to `to`.
  pub fn set_minter(env: Env, to: Address) {
    stay_alive(&env);
    the_minter(&env).require_auth();
    env.storage().instance().set(&MINTER, &to);
  }

  /// Makes `amount` more, for `to`.
  pub fn mint(env: Env, to: Address, amount: i128) {
    stay_alive(&env);
    not_negative(&env, amount);
    the_minter(&env).require_auth();
    give(&env, &to, amount);
    Mint { to, amount }.publish(&env);
  }

  /// How much `spender` can still take from `from`.
  pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
    allowed(&env, &Key::Allowance((from, spender))).amount
  }

  /// Lets `spender` take up to `amount` from `from`, until the ledger `live_until_ledger`.
  pub fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
    stay_alive(&env);
    from.require_auth();
    not_negative(&env, amount);
    let now = env.ledger().sequence();
    if live_until_ledger < now && amount != 0 {
      panic_with_error!(&env, Error::TooLate);
    }
    let key = Key::Allowance((from.clone(), spender.clone()));
    let temporary = env.storage().temporary();
    temporary.set(
      &key,
      &Allowance {
        amount,
        live_until_ledger,
      },
    );
    if amount != 0 {
      let life = live_until_ledger - now;
      temporary.extend_ttl(&key, life, life);
    }
    Approve {
      from,
      spender,
      amount,
      live_until_ledger,
    }
    .publish(&env);
  }

  /// How much `id` has.
  pub fn balance(env: Env, id: Address) -> i128 {
    has(&env, &Key::Balance(id))
  }

  pub fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
    stay_alive(&env);
    from.require_auth();
    move_to(&env, from, to.address(), to.id(), amount);
  }

  /// A transfer that `spender` makes, out of what `from` allows.
  pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
    stay_alive(&env);
    spender.require_auth();
    use_up(&env, &from, &spender, amount);
    move_to(&env, from, to, None, amount);
  }

  /// Destroys `amount` of what `from` has.
  pub fn burn(env: Env, from: Address, amount: i128) {
    stay_alive(&env);
    from.require_auth();
    take(&env, &from, amount);
    Burn { from, amount }.publish(&env);
  }

  pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
    stay_alive(&env);
    spender.require_auth();
    use_up(&env, &from, &spender, amount);
    take(&env, &from, amount);
    Burn { from, amount }.publish(&env);
  }

  /// How many digits of an amount are behind the point.
  pub fn decimals(env: Env) -> u32 {
    about(&env).decimals
  }

  pub fn name(env: Env) -> String {
    about(&env).name
  }

  pub fn symbol(env: Env) -> String {
    about(&env).symbol
  }
}

fn the_minter(env: &Env) -> Address {
  env.storage().instance().get(&MINTER).unwrap()
}

fn about(env: &Env) -> About {
  env.storage().instance().get(&ABOUT).unwrap()
}

fn not_negative(env: &Env, amount: i128) {
  if amount < 0 {
    panic_with_error!(env, Error::Negative);
  }
}

fn stay_alive(env: &Env) {
  env.storage().instance().extend_ttl(29 * DAY, 30 * DAY);
}

fn has(env: &Env, key: &Key) -> i128 {
  env.storage().persistent().get(key).unwrap_or(0)
}

fn set(env: &Env, key: &Key, amount: i128) {
  env.storage().persistent().set(key, &amount);
  env
    .storage()
    .persistent()
    .extend_ttl(key, 29 * DAY, 30 * DAY);
}

fn give(env: &Env, to: &Address, amount: i128) {
  let key = Key::Balance(to.clone());
  set(env, &key, has(env, &key) + amount);
}

fn take(env: &Env, from: &Address, amount: i128) {
  not_negative(env, amount);
  let key = Key::Balance(from.clone());
  let before = has(env, &key);
  if before < amount {
    panic_with_error!(env, Error::NotEnough);
  }
  set(env, &key, before - amount);
}

fn move_to(env: &Env, from: Address, to: Address, to_muxed_id: Option<u64>, amount: i128) {
  take(env, &from, amount);
  give(env, &to, amount);
  Transfer {
    from,
    to,
    to_muxed_id,
    amount,
  }
  .publish(env);
}

// an allowance whose end has passed is none, even while its entry is still there
fn allowed(env: &Env, key: &Key) -> Allowance {
  let none = Allowance {
    amount: 0,
    live_until_ledger: 0,
  };
  match env.storage().temporary().get::<_, Allowance>(key) {
    Some(found) if found.live_until_ledger >= env.ledger().sequence() => found,
    _ => none,
  }
}

fn use_up(env: &Env, from: &Address, spender: &Address, amount: i128) {
  not_negative(env, amount);
  let key = Key::Allowance((from.clone(), spender.clone()));
  let left = allowed(env, &key);
  if left.amount < amount {
    panic_with_error!(env, Error::NotAllowed);
  }
  if amount != 0 {
    env.storage().temporary().set(
      &key,
      &Allowance {
        amount: left.amount - amount,
        ..left
      },
    );
  }
}
