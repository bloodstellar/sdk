#![no_std]
use soroban_sdk::{
  address_payload::AddressPayload,
  auth::{
    Context, ContractContext, CustomAccountInterface, InvokerContractAuthEntry,
    SubContractInvocation,
  },
  contract, contractclient, contracterror, contractimpl, contracttype,
  crypto::{
    bls12_381::{Bls12381Fp, Bls12381Fp2, Bls12381Fr, Bls12381G1Affine, Bls12381G2Affine},
    bn254::{Bn254Fr, Bn254G1Affine, Bn254G2Affine},
    Hash,
  },
  symbol_short, token, vec,
  xdr::{FromXdr, ScErrorType, ToXdr},
  Address, Bytes, BytesN, ContractExecutable, ContractExecutableRef, Env, Error, Executable,
  IntoVal, InvokeError, Map, MuxedAddress, String, Symbol, Val, Vec, I256, U256,
};

const NOTE: Symbol = symbol_short!("Note");
const BRIEF: Symbol = symbol_short!("Brief");

#[contracttype]
enum Key {
  Notes(u32),
}

#[contracterror]
#[derive(Copy, Clone)]
pub enum Trouble {
  /// Nobody signs for the contract.
  Alone = 1,
}

/// What a token is not.
#[contractclient(name = "MisunderstoodClient")]
pub trait Misunderstood {
  fn name(env: Env) -> u32;
}

/// What came of asking, as a number: 0 and what was said, 1 and the number of the refusal, or 2
/// if there is no answer.
fn outcome<T, C>(
  asked: Result<Result<T, C>, Result<Error, InvokeError>>,
  number: fn(T) -> u32,
) -> (u32, u32) {
  match asked {
    Ok(Ok(said)) => (0, number(said)),
    Err(Ok(why)) if why.is_type(ScErrorType::Contract) => (1, why.get_code()),
    _ => (2, 0),
  }
}

/// Goes through what a contract can ask of its host.
#[contract]
pub struct Tour;

#[contractimpl]
impl Tour {
  /// What an operation makes of two large numbers, or nothing if it does not fit.
  pub fn wide(_env: Env, operation: u32, a: U256, b: U256, by: u32) -> Option<U256> {
    match operation {
      0 => a.checked_add(&b),
      1 => a.checked_sub(&b),
      2 => a.checked_mul(&b),
      3 => a.checked_pow(by),
      4 => Some(a.pow(by)),
      5 => Some(a.shl(by)),
      _ => Some(a.shr(by)),
    }
  }

  pub fn wide_signed(_env: Env, operation: u32, a: I256, b: I256, by: u32) -> Option<I256> {
    match operation {
      0 => a.checked_add(&b),
      1 => a.checked_sub(&b),
      2 => a.checked_mul(&b),
      3 => a.checked_pow(by),
      4 => Some(a.pow(by)),
      5 => Some(a.shl(by)),
      6 => Some(a.shr(by)),
      7 => Some(a.add(&b)),
      8 => Some(a.sub(&b)),
      9 => Some(a.mul(&b)),
      10 => Some(a.div(&b)),
      _ => Some(a.rem_euclid(&b)),
    }
  }

  /// The same number in other forms.
  pub fn forms(env: Env, a: U256) -> (Option<u128>, BytesN<32>, U256) {
    let bytes = a.to_be_bytes();
    (
      a.to_u128(),
      bytes.clone().try_into().unwrap(),
      U256::from_be_bytes(&env, &bytes),
    )
  }

  pub fn forms_signed(env: Env, a: I256) -> (Option<i128>, BytesN<32>, I256) {
    let bytes = a.to_be_bytes();
    (
      a.to_i128(),
      bytes.clone().try_into().unwrap(),
      I256::from_be_bytes(&env, &bytes),
    )
  }

  /// A large number out of two halves, and a small one.
  pub fn joined(env: Env, high: u128, low: u128, small: u32) -> (U256, U256) {
    (
      U256::from_parts(
        &env,
        (high >> 64) as u64,
        high as u64,
        (low >> 64) as u64,
        low as u64,
      ),
      U256::from_u32(&env, small),
    )
  }

  pub fn joined_signed(env: Env, high: i128, low: u128, small: i32) -> (I256, I256) {
    (
      I256::from_parts(
        &env,
        (high >> 64) as i64,
        high as u64,
        (low >> 64) as u64,
        low as u64,
      ),
      I256::from_i32(&env, small),
    )
  }

  /// Everything that can be done with bytes, one after the other.
  pub fn bytes(env: Env, data: Bytes, i: u32, byte: u32) -> Vec<Bytes> {
    let byte = byte as u8;
    let mut out = vec![&env, Bytes::from_slice(&env, b"from the contract")];
    let mut x = data.clone();
    x.push_back(byte);
    out.push_back(x.clone());
    x.insert(i, byte);
    out.push_back(x.clone());
    x.set(i + 1, byte);
    out.push_back(x.clone());
    x.remove(i);
    out.push_back(x.clone());
    if let Some(last) = x.pop_back() {
      x.insert(0, last);
    }
    out.push_back(x.clone());
    x.append(&data);
    out.push_back(x.clone());
    out.push_back(x.slice(i..x.len() - 1));
    out
  }

  pub fn look_at(_env: Env, data: Bytes, i: u32) -> (u32, bool, u32, u32) {
    let mut four = [0u8; 4];
    data.slice(i..i + 4).copy_into_slice(&mut four);
    (
      data.len(),
      data.is_empty(),
      data.get_unchecked(i).into(),
      u32::from_be_bytes(four),
    )
  }

  /// The first and the last byte.
  pub fn edges(_env: Env, data: Bytes) -> (Option<u32>, Option<u32>) {
    (data.first().map(u32::from), data.last().map(u32::from))
  }

  pub fn text(env: Env, text: String, i: u32) -> (u32, Bytes, String, u32) {
    let mut four = [0u8; 4];
    text.to_bytes().slice(i..i + 4).copy_into_slice(&mut four);
    let mut bytes = text.to_bytes();
    bytes.append(&String::from_str(&env, ", and more").to_bytes());
    (
      text.len(),
      text.to_bytes(),
      bytes.to_string(),
      u32::from_be_bytes(four),
    )
  }

  /// How many letters a name has, and what they are.
  pub fn letters(env: Env, name: Symbol) -> (u32, Bytes) {
    // in front of the letters are the type of the value and their number, each in four bytes
    let all = name.to_xdr(&env);
    let len = u32::from(all.get_unchecked(7));
    (len, all.slice(8..8 + len))
  }

  pub fn list(env: Env, items: Vec<u32>, item: u32, i: u32) -> Vec<Vec<u32>> {
    let mut out = Vec::new(&env);
    let mut x = items.clone();
    x.push_back(item);
    out.push_back(x.clone());
    x.insert(i, item);
    out.push_back(x.clone());
    x.set(i + 1, item);
    out.push_back(x.clone());
    x.remove(i);
    out.push_back(x.clone());
    if let Some(last) = x.pop_back() {
      x.push_front(last);
    }
    out.push_back(x.clone());
    x.append(&items);
    out.push_back(x.clone());
    if let Some(first) = x.pop_front() {
      x.push_back(first);
    }
    out.push_back(x.clone());
    out.push_back(x.slice(i..x.len() - 1));
    out
  }

  pub fn ends(_env: Env, items: Vec<u32>) -> (Option<u32>, Option<u32>, u32, bool) {
    (items.first(), items.last(), items.len(), items.is_empty())
  }

  /// Where an item is, seen from both ends, and where it is or belongs in a list that is in
  /// order.
  pub fn places(
    _env: Env,
    items: Vec<Symbol>,
    item: Symbol,
  ) -> (Option<u32>, Option<u32>, bool, u32) {
    let (is_there, at) = match items.binary_search(&item) {
      Ok(at) => (true, at),
      Err(at) => (false, at),
    };
    (
      items.first_index_of(&item),
      items.last_index_of(&item),
      is_there,
      at,
    )
  }

  pub fn map(env: Env, table: Map<Symbol, u32>, key: Symbol, value: u32) -> Vec<Map<Symbol, u32>> {
    let mut out = vec![&env, Map::new(&env)];
    let mut x = table;
    x.set(key.clone(), value);
    out.push_back(x.clone());
    x.set(Symbol::new(&env, "a_name_with_more_than_nine"), value);
    out.push_back(x.clone());
    x.remove(key);
    out.push_back(x);
    out
  }

  pub fn look_up(
    _env: Env,
    table: Map<Symbol, u32>,
    key: Symbol,
  ) -> (Option<u32>, bool, u32, bool) {
    (
      table.get(key.clone()),
      table.contains_key(key),
      table.len(),
      table.is_empty(),
    )
  }

  /// Keys, values, and both at one place.
  pub fn both(_env: Env, table: Map<Symbol, u32>, i: u32) -> (Vec<Symbol>, Vec<u32>, Symbol, u32) {
    let keys = table.keys();
    let values = table.values();
    let key = keys.get_unchecked(i);
    let value = values.get_unchecked(i);
    (keys, values, key, value)
  }

  /// A value as bytes, and back.
  pub fn packed(env: Env, x: Val) -> (Bytes, Val) {
    let bytes = x.to_xdr(&env);
    let back = Val::from_xdr(&env, &bytes).unwrap();
    (bytes, back)
  }

  pub fn address(_env: Env, text: String) -> (Address, String, MuxedAddress) {
    let who = Address::from_string(&text);
    (who.clone(), who.to_string(), who.into())
  }

  pub fn muxed(_env: Env, text: String) -> (MuxedAddress, String, Address, Option<u64>) {
    let who = MuxedAddress::from_string(&text);
    (who.clone(), who.to_strkey(), who.address(), who.id())
  }

  /// What is behind an address, after 0 for an account and 1 for a contract, and the address
  /// that is made of it.
  pub fn behind(env: Env, who: Address) -> (u32, BytesN<32>, Address) {
    match who.to_payload() {
      Some(AddressPayload::AccountIdPublicKeyEd25519(key)) => (
        0,
        key.clone(),
        AddressPayload::AccountIdPublicKeyEd25519(key).to_address(&env),
      ),
      Some(AddressPayload::ContractIdHash(number)) => (
        1,
        number.clone(),
        AddressPayload::ContractIdHash(number).to_address(&env),
      ),
      None => (2, env.ledger().network_id(), who),
    }
  }

  /// The first and the last byte of an address elsewhere, and the address.
  pub fn foreign(_env: Env, who: BytesN<20>) -> (u32, u32, BytesN<20>) {
    (
      who.first_unchecked() as u32,
      who.last_unchecked() as u32,
      who,
    )
  }

  /// Writes a word over what is there, from place `i` on.
  pub fn written(_env: Env, data: Bytes, i: u32) -> Bytes {
    let mut out = data;
    out.copy_from_slice(i, b"blood");
    out
  }

  /// Does something with an asset as its administrator, and says who that is and if `who` can use
  /// what they have.
  pub fn asset(env: Env, token: Address, what: u32, who: Address, amount: i128) -> (Address, bool) {
    let asset = token::StellarAssetClient::new(&env, &token);
    match what {
      0 => {}
      1 => asset.set_admin(&who),
      2 => asset.mint(&who, &amount),
      3 => asset.clawback(&who, &amount),
      4 => asset.set_authorized(&who, &(amount > 0)),
      _ => asset.trust(&who),
    }
    (asset.admin(), asset.authorized(&who))
  }

  /// If two values are the same, and which one is first.
  pub fn order(env: Env, a: Val, b: Val) -> (bool, i32) {
    // the keys of a map are in order
    let mut both = Map::<Val, u32>::new(&env);
    both.set(a, 0);
    both.set(b, 1);
    let is_same = both.len() == 1;
    let which = if is_same {
      0
    } else if both.values().first_unchecked() == 0 {
      -1
    } else {
      1
    };
    (is_same, which)
  }

  pub fn chance(
    env: Env,
    seed: BytesN<32>,
    low: u64,
    high: u64,
    items: Vec<u32>,
  ) -> (Bytes, u64, Vec<u32>) {
    env.prng().seed(seed.into());
    let bytes = env.prng().gen_len(5);
    let number = env.prng().gen_range(low..=high);
    let mut mixed = items;
    env.prng().shuffle(&mut mixed);
    (bytes, number, mixed)
  }

  pub fn moment(env: Env) -> (u32, u32) {
    (
      env.ledger().protocol_version(),
      env.ledger().max_live_until_ledger(),
    )
  }

  pub fn recover(
    env: Env,
    hash: BytesN<32>,
    signature: BytesN<64>,
    recovery_id: u32,
  ) -> BytesN<65> {
    env
      .crypto_hazmat()
      .secp256k1_recover(&hash, &signature, recovery_id)
  }

  pub fn passkey(env: Env, key: BytesN<65>, hash: BytesN<32>, signature: BytesN<64>) {
    env
      .crypto_hazmat()
      .secp256r1_verify(&key, &hash, &signature);
  }

  pub fn ml_dsa(
    env: Env,
    strength: u32,
    key: Bytes,
    message: Bytes,
    signature: Bytes,
    context: Bytes,
  ) {
    match strength {
      44 => env.crypto().ml_dsa_44_verify(
        &key.try_into().unwrap(),
        &message,
        &signature.try_into().unwrap(),
        &context,
      ),
      65 => env.crypto().ml_dsa_65_verify(
        &key.try_into().unwrap(),
        &message,
        &signature.try_into().unwrap(),
        &context,
      ),
      _ => env.crypto().ml_dsa_87_verify(
        &key.try_into().unwrap(),
        &message,
        &signature.try_into().unwrap(),
        &context,
      ),
    }
  }

  pub fn bls_g1(
    env: Env,
    message: Bytes,
    tag: Bytes,
    number: BytesN<48>,
    times: U256,
  ) -> Vec<BytesN<96>> {
    let bls = env.crypto().bls12_381();
    let a = bls.hash_to_g1(&message, &tag);
    let b = bls.map_fp_to_g1(&Bls12381Fp::from_bytes(number));
    let times = Bls12381Fr::from_u256(times);
    let two = Bls12381Fr::from_u256(U256::from_u32(&env, 2));
    vec![
      &env,
      a.to_bytes(),
      b.to_bytes(),
      bls.g1_add(&a, &b).to_bytes(),
      bls.g1_mul(&a, &times).to_bytes(),
      bls
        .g1_msm(vec![&env, a.clone(), a], vec![&env, times, two])
        .to_bytes(),
    ]
  }

  pub fn bls_g2(
    env: Env,
    message: Bytes,
    tag: Bytes,
    pair: BytesN<96>,
    times: U256,
  ) -> Vec<BytesN<192>> {
    let bls = env.crypto().bls12_381();
    let a = bls.hash_to_g2(&message, &tag);
    let b = bls.map_fp2_to_g2(&Bls12381Fp2::from_bytes(pair));
    let times = Bls12381Fr::from_u256(times);
    let two = Bls12381Fr::from_u256(U256::from_u32(&env, 2));
    vec![
      &env,
      a.to_bytes(),
      b.to_bytes(),
      bls.g2_add(&a, &b).to_bytes(),
      bls.g2_mul(&a, &times).to_bytes(),
      bls
        .g2_msm(vec![&env, a.clone(), a], vec![&env, times, two])
        .to_bytes(),
    ]
  }

  pub fn bls_facts(env: Env, p: BytesN<96>, q: BytesN<192>) -> Vec<bool> {
    let bls = env.crypto().bls12_381();
    let p = Bls12381G1Affine::from_bytes(p);
    let q = Bls12381G2Affine::from_bytes(q);
    let mut out = vec![&env, bls.g1_is_on_curve(&p), bls.g2_is_on_curve(&q)];
    if out.contains(false) {
      return out;
    }
    out.push_back(bls.g1_is_in_subgroup(&p));
    out.push_back(bls.g2_is_in_subgroup(&q));
    out
  }

  pub fn bls_pairing(env: Env, left: Vec<Bls12381G1Affine>, right: Vec<Bls12381G2Affine>) -> bool {
    env.crypto().bls12_381().pairing_check(left, right)
  }

  pub fn bls_numbers(env: Env, a: U256, b: U256, times: u64) -> Vec<U256> {
    let bls = env.crypto().bls12_381();
    let a = Bls12381Fr::from_u256(a);
    let b = Bls12381Fr::from_u256(b);
    vec![
      &env,
      bls.fr_add(&a, &b).to_u256(),
      bls.fr_sub(&a, &b).to_u256(),
      bls.fr_mul(&a, &b).to_u256(),
      bls.fr_pow(&a, times).to_u256(),
      bls.fr_inv(&a).to_u256(),
    ]
  }

  pub fn bn_g1(env: Env, a: BytesN<64>, b: BytesN<64>, times: U256) -> Vec<BytesN<64>> {
    let bn = env.crypto().bn254();
    let a = Bn254G1Affine::from_bytes(a);
    let b = Bn254G1Affine::from_bytes(b);
    let times = Bn254Fr::from_u256(times);
    let two = Bn254Fr::from_u256(U256::from_u32(&env, 2));
    vec![
      &env,
      bn.g1_add(&a, &b).to_bytes(),
      bn.g1_mul(&a, &times).to_bytes(),
      bn.g1_msm(vec![&env, a, b], vec![&env, times, two])
        .to_bytes(),
    ]
  }

  pub fn bn_is_on_curve(env: Env, p: BytesN<64>) -> bool {
    env
      .crypto()
      .bn254()
      .g1_is_on_curve(&Bn254G1Affine::from_bytes(p))
  }

  pub fn bn_pairing(env: Env, left: Vec<Bn254G1Affine>, right: Vec<Bn254G2Affine>) -> bool {
    env.crypto().bn254().pairing_check(left, right)
  }

  pub fn bn_numbers(env: Env, a: U256, b: U256, times: u64) -> Vec<U256> {
    let bn = env.crypto().bn254();
    let a = Bn254Fr::from_u256(a);
    let b = Bn254Fr::from_u256(b);
    vec![
      &env,
      bn.fr_add(&a, &b).to_u256(),
      bn.fr_sub(&a, &b).to_u256(),
      bn.fr_mul(&a, &b).to_u256(),
      bn.fr_pow(&a, times).to_u256(),
      bn.fr_inv(&a).to_u256(),
    ]
  }

  pub fn poseidon(
    env: Env,
    input: Vec<U256>,
    field: Symbol,
    rounds: Vec<u32>,
    matrix: Vec<Vec<U256>>,
    constants: Vec<Vec<U256>>,
  ) -> Vec<U256> {
    env.crypto_hazmat().poseidon_permutation(
      &input,
      field,
      input.len(),
      5,
      rounds.get_unchecked(0),
      rounds.get_unchecked(1),
      &matrix,
      &constants,
    )
  }

  pub fn poseidon2(
    env: Env,
    input: Vec<U256>,
    field: Symbol,
    rounds: Vec<u32>,
    diagonal: Vec<U256>,
    constants: Vec<Vec<U256>>,
  ) -> Vec<U256> {
    env.crypto_hazmat().poseidon2_permutation(
      &input,
      field,
      input.len(),
      5,
      rounds.get_unchecked(0),
      rounds.get_unchecked(1),
      &diagonal,
      &constants,
    )
  }

  pub fn upload(env: Env, code: Bytes) -> BytesN<32> {
    env.deployer().upload_contract_wasm(code)
  }

  /// Makes a contract, and says if it is where it was expected.
  pub fn make(env: Env, code: BytesN<32>, salt: BytesN<32>, args: Vec<Val>) -> (Address, bool) {
    let maker = env.deployer().with_current_contract(salt);
    let expected = maker.deployed_address();
    let made = maker.deploy_contract(ContractExecutable::Wasm(code), args);
    let is_there = made == expected;
    (made, is_there)
  }

  pub fn make_asset(env: Env, asset: Bytes) -> bool {
    let maker = env.deployer().with_stellar_asset(asset);
    let expected = maker.deployed_address();
    maker.deploy() == expected
  }

  /// What is behind an address.
  pub fn executable(_env: Env, who: Address) -> Option<Executable> {
    who.executable()
  }

  /// Offers code to others, and gives what was offered before.
  pub fn offer(env: Env, name: String, code: BytesN<32>) -> Option<BytesN<32>> {
    let before = env.executable_refs().get(&name);
    env.executable_refs().set(&name, &code);
    env
      .executable_refs()
      .extend_ttl(&name, 1_000_000, 1_500_000);
    before
  }

  /// Makes a contract that runs what this one offers.
  pub fn make_following(env: Env, name: String, salt: BytesN<32>, args: Vec<Val>) -> Address {
    env.deployer().with_current_contract(salt).deploy_contract(
      ContractExecutable::ExternalRef(ContractExecutableRef {
        owner: env.current_contract_address(),
        tag: name,
      }),
      args,
    )
  }

  pub fn follow(env: Env, owner: Address, name: String) {
    env
      .deployer()
      .update_current_contract(ContractExecutable::ExternalRef(ContractExecutableRef {
        owner,
        tag: name,
      }));
  }

  pub fn upgrade(env: Env, code: BytesN<32>) {
    env
      .deployer()
      .update_current_contract(ContractExecutable::Wasm(code));
  }

  /// Gives something a longer life, in each of the ways that there are.
  pub fn extend(env: Env, way: u32, to: u32, least: u32, most: u32) {
    let me = env.current_contract_address();
    let lasting = env.storage().persistent();
    let brief = env.storage().temporary();
    let maker = env.deployer();
    match way {
      0 => {
        lasting.set(&NOTE, &1u32);
        lasting.set(&Key::Notes(5), &1u32);
        brief.set(&BRIEF, &1u32);
      }
      1 => env.storage().instance().extend_ttl(least, to),
      2 => maker.extend_ttl(me, least, to),
      3 => maker.extend_ttl_for_contract_instance(me, least, to),
      4 => maker.extend_ttl_for_code(me, least, to),
      5 => maker.extend_ttl_with_limits(me, to, least, most),
      6 => maker.extend_ttl_for_contract_instance_with_limits(me, to, least, most),
      7 => maker.extend_ttl_for_code_with_limits(me, to, least, most),
      8 => lasting.extend_ttl(&NOTE, least, to),
      9 => lasting.extend_ttl(&Key::Notes(5), least, to),
      10 => brief.extend_ttl(&BRIEF, least, to),
      11 => lasting.extend_ttl_with_limits(&NOTE, to, least, most),
      12 => lasting.extend_ttl_with_limits(&Key::Notes(5), to, least, most),
      _ => {}
    }
  }

  /// Pays with a token through another contract, which needs a permission for it.
  pub fn pay_through(env: Env, other: Address, token: Address, to: Address, amount: i128) {
    let me = env.current_contract_address();
    env.authorize_as_current_contract(vec![
      &env,
      InvokerContractAuthEntry::Contract(SubContractInvocation {
        context: ContractContext {
          contract: token.clone(),
          fn_name: symbol_short!("transfer"),
          args: (me.clone(), to.clone(), amount).into_val(&env),
        },
        sub_invocations: vec![&env],
      }),
    ]);
    TourClient::new(&env, &other).pay(&token, &me, &to, &amount);
  }

  pub fn pay(env: Env, token: Address, from: Address, to: Address, amount: i128) {
    token::TokenClient::new(&env, &token).transfer(&from, &to, &amount);
  }

  /// Asks for permission for something else than the call itself.
  pub fn agree_to(_env: Env, who: Address, words: Vec<Val>) {
    who.require_auth_for_args(words);
  }

  /// Takes twelve things of different types, and gives them back, the last one first.
  #[allow(clippy::too_many_arguments, clippy::type_complexity)]
  pub fn many(
    a: u32,
    b: i32,
    c: u64,
    d: i64,
    e: bool,
    f: u128,
    g: i128,
    h: Symbol,
    i: String,
    j: Bytes,
    k: Option<u32>,
    l: Vec<u32>,
  ) -> (
    Vec<u32>,
    Option<u32>,
    Bytes,
    String,
    Symbol,
    i128,
    u128,
    bool,
    i64,
    u64,
    i32,
    u32,
  ) {
    (l, k, j, i, h, g, f, e, d, c, b, a)
  }

  /// Says no with an error that is only a number, if there is one.
  pub fn refuse(code: u32) -> Result<u32, Error> {
    if code != 0 {
      return Err(Error::from_contract_error(code));
    }
    Ok(7)
  }

  /// The number with which another contract says no.
  pub fn refused(env: Env, other: Address, code: u32) -> u32 {
    match TourClient::new(&env, &other).try_refuse(&code) {
      Ok(Ok(n)) => n,
      Err(Ok(why)) if why.is_type(ScErrorType::Contract) => why.get_code(),
      _ => panic!(),
    }
  }

  /// Asks another contract, whatever it is, and goes on: 0 and what it said, 1 and the
  /// number with which it said no, or 2 if there is no answer.
  pub fn go_on(env: Env, other: Address, what: u32, code: u32) -> (u32, u32) {
    let me = env.current_contract_address();
    let token = token::Client::new(&env, &other);
    match what % 5 {
      0 => outcome(TourClient::new(&env, &other).try_refuse(&code), |n| n),
      1 => outcome(token.try_decimals(), |n| n),
      2 => outcome(token.try_balance(&me), |n| (n > 0) as u32),
      3 => outcome(token.try_transfer(&me, &other, &(code as i128)), |_| 0),
      _ => outcome(MisunderstoodClient::new(&env, &other).try_name(), |n| n),
    }
  }
}

#[contractimpl]
impl CustomAccountInterface for Tour {
  type Signature = ();
  type Error = Trouble;

  /// Agrees to whatever those agree to who sign for it.
  fn __check_auth(
    env: Env,
    _payload: Hash<32>,
    _signed: (),
    _contexts: Vec<Context>,
  ) -> Result<(), Trouble> {
    let others = env.custom_account().get_delegated_signers();
    if others.is_empty() {
      return Err(Trouble::Alone);
    }
    for who in others.iter() {
      env.custom_account().delegate_auth(&who);
    }
    Ok(())
  }
}
