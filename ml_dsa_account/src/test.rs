#![cfg(test)]
extern crate std;

use ml_dsa::signature::Signer;
use ml_dsa::{Keypair, MlDsa65, SigningKey};
use soroban_sdk::Error;
use soroban_sdk::Val;
use soroban_sdk::{testutils::BytesN as _, vec, BytesN, Env, IntoVal};

use crate::{MlDsaAccount, MlDsaAccountArgs, MlDsaAccountClient};

// Keys are derived from a fixed seed so that the test is deterministic.
fn generate_keypair(seed: u8) -> SigningKey<MlDsa65> {
    SigningKey::from_seed(&[seed; 32].into())
}

// Signs with the empty context that the account verifies with.
fn sign(e: &Env, signer: &SigningKey<MlDsa65>, payload: &BytesN<32>) -> Val {
    let signature = signer.sign(payload.to_array().as_slice());
    BytesN::<3309>::from_array(e, &signature.encode().into()).into_val(e)
}

#[test]
fn test_account() {
    let env = Env::default();

    let signer = generate_keypair(0);
    let public_key = BytesN::<1952>::from_array(&env, &signer.verifying_key().encode().into());
    let contract_id = env.register(MlDsaAccount, MlDsaAccountArgs::__constructor(&public_key));
    let account_contract = MlDsaAccountClient::new(&env, &contract_id);

    let payload = BytesN::random(&env);
    // `__check_auth` can't be called directly, hence we need to use
    // `try_invoke_contract_check_auth` testing utility that emulates being
    // called by the Soroban host during a `require_auth` call.
    env.try_invoke_contract_check_auth::<Error>(
        &account_contract.address,
        &payload,
        sign(&env, &signer, &payload),
        &vec![&env],
    )
    // Unwrap the result to make sure there is no error.
    .unwrap();

    // A signature of the same payload by a different key is rejected.
    let other_signer = generate_keypair(1);
    assert!(env
        .try_invoke_contract_check_auth::<Error>(
            &account_contract.address,
            &payload,
            sign(&env, &other_signer, &payload),
            &vec![&env],
        )
        .is_err());

    // A signature by the owner of a different payload is rejected.
    let other_payload = BytesN::random(&env);
    assert!(env
        .try_invoke_contract_check_auth::<Error>(
            &account_contract.address,
            &payload,
            sign(&env, &signer, &other_payload),
            &vec![&env],
        )
        .is_err());

    // Now pass a random bytes array instead of the signature - this should
    // result in an error as this is not a valid signature.
    assert!(env
        .try_invoke_contract_check_auth::<Error>(
            &account_contract.address,
            &payload,
            BytesN::<3309>::random(&env).into(),
            &vec![&env],
        )
        .is_err());
}
