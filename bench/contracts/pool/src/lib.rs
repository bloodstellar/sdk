#![no_std]
use soroban_sdk::{
  contract, contracterror, contractevent, contractimpl, contracttype, symbol_short, token, Address,
  Env, MuxedAddress, Symbol,
};

/// Why the pool refuses something.
#[contracterror]
#[derive(Copy, Clone)]
pub enum Error {
  /// An amount of nothing, or less.
  NotPositive = 1,
  /// It would give less than what someone wants at least.
  TooLittle = 2,
  /// More shares than someone has.
  NotEnough = 3,
}

/// One of the two tokens.
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum Side {
  First,
  Second,
}

/// How much of both tokens there is, and how many shares of that.
#[contracttype]
pub struct State {
  pub first: i128,
  pub second: i128,
  pub shares: i128,
}

#[contractevent]
pub struct Deposit {
  #[topic]
  pub who: Address,
  pub first: i128,
  pub second: i128,
  pub shares: i128,
}

#[contractevent]
pub struct Withdraw {
  #[topic]
  pub who: Address,
  pub first: i128,
  pub second: i128,
  pub shares: i128,
}

#[contractevent]
pub struct Swap {
  #[topic]
  pub who: Address,
  #[topic]
  pub sells: Side,
  pub paid: i128,
  pub got: i128,
}

const TOKENS: Symbol = symbol_short!("Tokens");
const STATE: Symbol = symbol_short!("State");

#[contracttype]
enum Key {
  Shares(Address),
}

// a ledger is made about every five seconds
const DAY: u32 = 17_280;

/// Holds two tokens and changes one for the other. The product of what it has of both never
/// falls, and that makes the price. Whoever fills it gets shares, which grow with the part
/// of each change that stays here.
#[contract]
pub struct Pool;

#[contractimpl]
impl Pool {
  pub fn __constructor(env: Env, first: Address, second: Address) {
    env.storage().instance().set(&TOKENS, &(first, second));
    env.storage().instance().set(
      &STATE,
      &State {
        first: 0,
        second: 0,
        shares: 0,
      },
    );
  }

  pub fn tokens(env: Env) -> (Address, Address) {
    env.storage().instance().get(&TOKENS).unwrap()
  }

  pub fn state(env: Env) -> State {
    env.storage().instance().get(&STATE).unwrap()
  }

  /// How many shares `who` has.
  pub fn shares(env: Env, who: Address) -> i128 {
    shares_of(&env, &who)
  }

  /// Takes both tokens from `who`, in the proportion in which they are here and never more
  /// than what is named. Gives back how many shares they are worth.
  pub fn deposit(
    env: Env,
    who: Address,
    most_first: i128,
    most_second: i128,
    least_shares: i128,
  ) -> Result<i128, Error> {
    who.require_auth();
    if most_first <= 0 || most_second <= 0 {
      return Err(Error::NotPositive);
    }
    let s = Self::state(env.clone());
    // the first to come sets the price, and what a share is
    let (first, second, shares) = if s.shares == 0 {
      (most_first, most_second, most_first)
    } else {
      let shares = mul_div(most_first, s.shares, s.first, false).min(mul_div(
        most_second,
        s.shares,
        s.second,
        false,
      ));
      (
        mul_div(shares, s.first, s.shares, true),
        mul_div(shares, s.second, s.shares, true),
        shares,
      )
    };
    if shares == 0 || shares < least_shares {
      return Err(Error::TooLittle);
    }
    keep(
      &env,
      &State {
        first: s.first + first,
        second: s.second + second,
        shares: s.shares + shares,
      },
    );
    set_shares(&env, &who, shares_of(&env, &who) + shares);
    let (one, other) = Self::tokens(env.clone());
    let here = env.current_contract_address();
    pay(&env, &one, &who, &here, first);
    pay(&env, &other, &who, &here, second);
    Deposit {
      who,
      first,
      second,
      shares,
    }
    .publish(&env);
    Ok(shares)
  }

  /// Gives `who` the part of both tokens that belongs to `shares`.
  pub fn withdraw(
    env: Env,
    who: Address,
    shares: i128,
    least_first: i128,
    least_second: i128,
  ) -> Result<(i128, i128), Error> {
    who.require_auth();
    if shares <= 0 {
      return Err(Error::NotPositive);
    }
    let had = shares_of(&env, &who);
    if had < shares {
      return Err(Error::NotEnough);
    }
    let s = Self::state(env.clone());
    let first = mul_div(shares, s.first, s.shares, false);
    let second = mul_div(shares, s.second, s.shares, false);
    if first < least_first || second < least_second {
      return Err(Error::TooLittle);
    }
    keep(
      &env,
      &State {
        first: s.first - first,
        second: s.second - second,
        shares: s.shares - shares,
      },
    );
    set_shares(&env, &who, had - shares);
    let (one, other) = Self::tokens(env.clone());
    let here = env.current_contract_address();
    pay(&env, &one, &here, &who, first);
    pay(&env, &other, &here, &who, second);
    Withdraw {
      who,
      first,
      second,
      shares,
    }
    .publish(&env);
    Ok((first, second))
  }

  /// Takes `amount` of one token from `who`, and gives the other one for it. Three
  /// thousandths of `amount` earn nothing, and stay for those who have shares.
  pub fn swap(
    env: Env,
    who: Address,
    sells: Side,
    amount: i128,
    least: i128,
  ) -> Result<i128, Error> {
    who.require_auth();
    if amount <= 0 {
      return Err(Error::NotPositive);
    }
    let s = Self::state(env.clone());
    let (here, there) = if sells == Side::First {
      (s.first, s.second)
    } else {
      (s.second, s.first)
    };
    let counted = mul_div(amount, 997, 1000, false);
    let got = mul_div(there, counted, here + counted, false);
    if got == 0 || got < least {
      return Err(Error::TooLittle);
    }
    let (one, other) = Self::tokens(env.clone());
    let (taken, given) = if sells == Side::First {
      keep(
        &env,
        &State {
          first: here + amount,
          second: there - got,
          shares: s.shares,
        },
      );
      (one, other)
    } else {
      keep(
        &env,
        &State {
          first: there - got,
          second: here + amount,
          shares: s.shares,
        },
      );
      (other, one)
    };
    let pool = env.current_contract_address();
    pay(&env, &taken, &who, &pool, amount);
    pay(&env, &given, &pool, &who, got);
    Swap {
      who,
      sells,
      paid: amount,
      got,
    }
    .publish(&env);
    Ok(got)
  }
}

fn shares_of(env: &Env, who: &Address) -> i128 {
  env
    .storage()
    .persistent()
    .get(&Key::Shares(who.clone()))
    .unwrap_or(0)
}

fn keep(env: &Env, s: &State) {
  env.storage().instance().set(&STATE, s);
  env.storage().instance().extend_ttl(29 * DAY, 30 * DAY);
}

fn set_shares(env: &Env, who: &Address, amount: i128) {
  let key = Key::Shares(who.clone());
  env.storage().persistent().set(&key, &amount);
  env
    .storage()
    .persistent()
    .extend_ttl(&key, 29 * DAY, 30 * DAY);
}

fn pay(env: &Env, token: &Address, from: &Address, to: &Address, amount: i128) {
  token::TokenClient::new(env, token).transfer(from, &MuxedAddress::from(to.clone()), &amount);
}

/// `a * b / c` of numbers from 0 on, where only the result has to fit.
fn mul_div(a: i128, b: i128, c: i128, up: bool) -> i128 {
  let (a, b, c) = (a as u128, b as u128, c as u128);
  let half = u64::MAX as u128;
  let low = (a & half) * (b & half);
  let middle = (a >> 64) * (b & half) + (low >> 64);
  let other = (a & half) * (b >> 64) + (middle & half);
  let high = (a >> 64) * (b >> 64) + (middle >> 64) + (other >> 64);
  let low = (other << 64) | (low & half);
  if high == 0 {
    let more = up && low % c != 0;
    return (low / c + more as u128).try_into().unwrap();
  }
  if high >= c {
    panic!();
  }
  // one bit after the other
  let (mut rest, mut quotient) = (high, 0u128);
  for i in (0..128).rev() {
    let carry = rest >> 127;
    rest = (rest << 1) | ((low >> i) & 1);
    quotient <<= 1;
    if carry != 0 || rest >= c {
      rest = rest.wrapping_sub(c);
      quotient |= 1;
    }
  }
  (quotient + (up && rest != 0) as u128).try_into().unwrap()
}
