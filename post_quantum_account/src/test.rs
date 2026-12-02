#![cfg(test)]
extern crate std;

use ml_dsa::{MlDsa65, SigningKey};
use soroban_sdk::{testutils::BytesN as _, vec, Bytes, BytesN, Env};

use crate::{AccError, PostQuantumAccount, PostQuantumAccountArgs, PostQuantumAccountClient};

// Deterministically derive an ML-DSA-65 key from the seed and sign `msg` with an
// empty context, returning the encoded verifying key and signature. This is the
// same construction the Soroban host verifies.
fn sign(env: &Env, seed: u8, msg: &[u8]) -> (BytesN<1952>, BytesN<3309>) {
    let sk = SigningKey::<MlDsa65>::from_seed(&[seed; 32].into());
    let sk = sk.expanded_key();
    let sig = sk.sign_deterministic(msg, &[]).unwrap();
    let pk = Bytes::from_slice(env, &sk.verifying_key().encode());
    let sig = Bytes::from_slice(env, &sig.encode());
    (pk.try_into().unwrap(), sig.try_into().unwrap())
}

#[test]
fn test() {
    let env = Env::default();
    env.mock_all_auths();

    // The 32 byte authorization payload the account must sign.
    let payload = BytesN::<32>::random(&env);
    let (pk, sig) = sign(&env, 1, &payload.to_array());

    let contract_id = env.register(
        PostQuantumAccount,
        PostQuantumAccountArgs::__constructor(&pk),
    );
    let client = PostQuantumAccountClient::new(&env, &contract_id);

    // A valid ML-DSA-65 signature authorizes the account.
    env.try_invoke_contract_check_auth::<AccError>(
        &client.address,
        &payload,
        sig.clone().to_val(),
        &vec![&env],
    )
    .unwrap();

    // A signature with a single flipped byte must be rejected.
    let mut tampered = sig.to_array();
    tampered[0] ^= 0x01;
    let tampered_sig = BytesN::<3309>::from_array(&env, &tampered);
    assert!(env
        .try_invoke_contract_check_auth::<AccError>(
            &client.address,
            &payload,
            tampered_sig.to_val(),
            &vec![&env],
        )
        .is_err());
}
