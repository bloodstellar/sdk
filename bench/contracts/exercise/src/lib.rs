#![no_std]
use soroban_sdk::{
  contract, contracterror, contractevent, contractimpl, contracttype, symbol_short, vec, Address,
  Bytes, BytesN, Duration, Env, Map, MuxedAddress, String, Symbol, Timepoint, Val, Vec, I256, U256,
};

/// One field of every type.
#[contracttype]
pub struct Everything {
  pub flag: bool,
  pub small: u32,
  pub small_signed: i32,
  pub wide: u64,
  pub wide_signed: i64,
  pub moment: Timepoint,
  pub span: Duration,
  pub large: u128,
  pub amount: i128,
  pub huge: U256,
  pub huge_signed: I256,
  pub data: Bytes,
  pub hash: BytesN<32>,
  pub text: String,
  pub name: Symbol,
  pub who: Address,
  pub target: MuxedAddress,
  pub maybe: Option<u32>,
  pub list: Vec<u32>,
  pub table: Map<Symbol, i128>,
  pub pair: (u32, Symbol),
}

/// Something with or without content.
#[contracttype]
#[allow(non_camel_case_types)]
pub enum Shape {
  Nothing,
  /// All sides are as long.
  Square(u32),
  Rectangle(u32, u32),
  Drawing_with_a_long_name(Point),
}

#[contracttype]
pub struct Point {
  pub x: i64,
  /// From below.
  pub y: i64,
}

/// A number each.
#[contracttype]
#[derive(Copy, Clone)]
pub enum Color {
  Red = 0,
  Green = 1,
  /// The one of the sky.
  Blue = 7,
}

#[contracterror]
#[derive(Copy, Clone)]
pub enum Trouble {
  /// Nothing can be divided by it.
  ByZero = 1,
  TooLarge = 40,
  NotYours = 41,
}

/// Someone paid.
#[contractevent]
pub struct Paid {
  #[topic]
  pub from: Address,
  #[topic]
  pub to: Address,
  pub amount: i128,
  pub what_for_exactly: String,
}

#[contractevent(topics = ["moved"], data_format = "vec")]
pub struct PieceMoved {
  #[topic]
  pub piece: Symbol,
  pub from: u32,
  pub to: u32,
}

#[contractevent(data_format = "single-value")]
pub struct AVeryLongNameOfAnEvent {
  pub count: u32,
}

#[contractevent(topics = ["piece", "promoted_to_queen"])]
pub struct Promoted {
  #[topic]
  pub piece: Symbol,
  pub at: u32,
}

#[contractevent(topics = [], data_format = "single-value")]
pub struct Nameless {
  pub count: u32,
}

#[contracttype]
#[derive(Copy, Clone)]
pub enum Place {
  Temporary = 0,
  Persistent = 1,
  Instance = 2,
}

#[contracttype]
enum Key {
  Briefly(Symbol),
  Lasting(Symbol),
  WithUs(Symbol),
}

const OWNER: Symbol = symbol_short!("Owner");

/// Does a bit of everything.
#[contract]
pub struct Exercise;

#[contractimpl]
impl Exercise {
  pub fn __constructor(env: Env, owner: Address, start: u32) {
    env.storage().instance().set(&OWNER, &owner);
    env
      .storage()
      .persistent()
      .set(&Symbol::new(&env, "StartOfEverything"), &start);
  }

  pub fn everything(_env: Env, x: Everything) -> Everything {
    x
  }

  /// The same in a different color.
  pub fn shape(_env: Env, x: Shape) -> Shape {
    x
  }

  pub fn color(_env: Env, x: Color) -> Color {
    x
  }

  pub fn any(_env: Env, x: Val) -> Val {
    x
  }

  pub fn nothing(_env: Env) {}

  #[allow(clippy::too_many_arguments)]
  pub fn many(
    _env: Env,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
    j: u32,
  ) -> u64 {
    [a, b, c, d, e, f, g, h, i, j]
      .iter()
      .fold(0u64, |sum, x| sum * 10 + u64::from(*x))
  }

  /// The quotient of two numbers.
  pub fn divide(_env: Env, a: u32, b: u32) -> Result<u32, Trouble> {
    a.checked_div(b).ok_or(Trouble::ByZero)
  }

  pub fn refuse(_env: Env, why: u32) -> Result<(), Trouble> {
    match why {
      0 => Ok(()),
      1 => Err(Trouble::ByZero),
      2 => Err(Trouble::TooLarge),
      _ => Err(Trouble::NotYours),
    }
  }

  /// What an operation makes of two numbers.
  pub fn count(_env: Env, operation: u32, a: u128, b: u128) -> u128 {
    match operation {
      0 => a + b,
      1 => a - b,
      2 => a * b,
      3 => a / b,
      _ => a % b,
    }
  }

  pub fn count_signed(_env: Env, operation: u32, a: i128, b: i128) -> i128 {
    match operation {
      0 => a + b,
      1 => a - b,
      2 => a * b,
      3 => a / b,
      _ => a % b,
    }
  }

  pub fn count_wide(_env: Env, operation: u32, a: U256, b: U256) -> U256 {
    match operation {
      0 => a.add(&b),
      1 => a.sub(&b),
      2 => a.mul(&b),
      3 => a.div(&b),
      _ => a.rem_euclid(&b),
    }
  }

  /// Puts a value, and gives the one that was there.
  pub fn keep(env: Env, where_to: Place, key: Symbol, value: Option<u64>) -> Option<u64> {
    match where_to {
      Place::Temporary => {
        let key = Key::Briefly(key);
        let store = env.storage().temporary();
        let before = store.get(&key);
        if let Some(value) = value {
          store.set(&key, &value);
          store.extend_ttl(&key, 1_000, 2_000);
        } else {
          store.remove(&key);
        }
        before
      }
      Place::Persistent => {
        let key = Key::Lasting(key);
        let store = env.storage().persistent();
        let before = store.get(&key);
        if let Some(value) = value {
          store.set(&key, &value);
          store.extend_ttl(&key, 1_000, 2_000);
        } else {
          store.remove(&key);
        }
        before
      }
      Place::Instance => {
        let key = Key::WithUs(key);
        let store = env.storage().instance();
        let before = store.get(&key);
        if let Some(value) = value {
          store.set(&key, &value);
        } else {
          store.remove(&key);
        }
        before
      }
    }
  }

  pub fn owner(env: Env) -> Address {
    env
      .storage()
      .instance()
      .get(&OWNER)
      .unwrap_or_else(|| env.current_contract_address())
  }

  pub fn tell(env: Env, from: Address, to: Address, amount: i128, what_for: String) {
    Paid {
      from,
      to,
      amount,
      what_for_exactly: what_for,
    }
    .publish(&env);
    PieceMoved {
      piece: symbol_short!("knight"),
      from: 1,
      to: 18,
    }
    .publish(&env);
    AVeryLongNameOfAnEvent { count: 3 }.publish(&env);
    Promoted {
      piece: symbol_short!("pawn"),
      at: 63,
    }
    .publish(&env);
    Nameless { count: 4 }.publish(&env);
  }

  pub fn agree(_env: Env, who: Address, amount: i128) {
    let _ = amount;
    who.require_auth();
  }

  /// Asks another contract like this one.
  pub fn ask(env: Env, other: Address, a: u32, b: u32) -> Result<u32, Trouble> {
    match ExerciseClient::new(&env, &other).try_divide(&a, &b) {
      Ok(Ok(quotient)) => Ok(quotient),
      Err(Ok(why)) => Err(why),
      _ => panic!(),
    }
  }

  pub fn ask_everything(env: Env, other: Address, x: Everything) -> Everything {
    ExerciseClient::new(&env, &other).everything(&x)
  }

  pub fn hashes(env: Env, data: Bytes) -> Vec<BytesN<32>> {
    vec![
      &env,
      env.crypto().sha256(&data).to_bytes(),
      env.crypto().keccak256(&data).to_bytes(),
    ]
  }

  pub fn check(env: Env, key: BytesN<32>, message: Bytes, signature: BytesN<64>) {
    env.crypto().ed25519_verify(&key, &message, &signature);
  }

  pub fn lists(_env: Env, x: Vec<u32>, y: u32) -> Vec<u32> {
    let mut out = x;
    out.push_back(y);
    out.insert(0, y);
    if out.contains(y + 1) {
      out.remove(1);
    }
    out
  }

  pub fn ledger(env: Env) -> (u32, u64, BytesN<32>, Address) {
    (
      env.ledger().sequence(),
      env.ledger().timestamp(),
      env.ledger().network_id(),
      env.current_contract_address(),
    )
  }
}
