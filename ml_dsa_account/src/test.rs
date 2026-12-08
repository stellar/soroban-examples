#![cfg(test)]
extern crate std;

use ml_dsa::{ExpandedSigningKey, MlDsa65};
use soroban_sdk::xdr::{ScErrorCode, ScErrorType};
use soroban_sdk::Error;
use soroban_sdk::Val;
use soroban_sdk::{testutils::BytesN as _, vec, Address, BytesN, Env, IntoVal};

use crate::{MlDsaAccount, MlDsaAccountArgs};

// Keys are derived from a fixed seed so that the tests are deterministic.
fn generate_keypair(seed: u8) -> ExpandedSigningKey<MlDsa65> {
    ExpandedSigningKey::from_seed(&[seed; 32].into())
}

// Signs the payload with the given FIPS 204 context. The account verifies
// signatures made with the empty context.
fn sign(
    e: &Env,
    signer: &ExpandedSigningKey<MlDsa65>,
    payload: &BytesN<32>,
    context: &[u8],
) -> Val {
    let signature = signer
        .sign_deterministic(payload.to_array().as_slice(), context)
        .unwrap();
    BytesN::<3309>::from_array(e, &signature.encode().into()).into_val(e)
}

// Registers an account owned by the signer's public key.
fn create_account(e: &Env, signer: &ExpandedSigningKey<MlDsa65>) -> Address {
    let public_key = BytesN::<1952>::from_array(e, &signer.verifying_key().encode().into());
    e.register(MlDsaAccount, MlDsaAccountArgs::__constructor(&public_key))
}

// The error the host returns when an ML-DSA signature does not verify.
fn invalid_signature_error() -> Error {
    Error::from_type_and_code(ScErrorType::Crypto, ScErrorCode::InvalidInput)
}

#[test]
fn test_valid_signature() {
    let env = Env::default();
    let signer = generate_keypair(0);
    let account = create_account(&env, &signer);

    let payload = BytesN::random(&env);
    // `__check_auth` can't be called directly, hence we need to use
    // `try_invoke_contract_check_auth` testing utility that emulates being
    // called by the Soroban host during a `require_auth` call.
    assert_eq!(
        env.try_invoke_contract_check_auth::<Error>(
            &account,
            &payload,
            sign(&env, &signer, &payload, &[]),
            &vec![&env],
        ),
        Ok(())
    );
}

#[test]
fn test_signature_by_other_key() {
    let env = Env::default();
    let signer = generate_keypair(0);
    let account = create_account(&env, &signer);

    // A signature of the payload by a key that does not own the account.
    let other_signer = generate_keypair(1);
    let payload = BytesN::random(&env);
    assert_eq!(
        env.try_invoke_contract_check_auth::<Error>(
            &account,
            &payload,
            sign(&env, &other_signer, &payload, &[]),
            &vec![&env],
        ),
        Err(Ok(invalid_signature_error()))
    );
}

#[test]
fn test_signature_of_other_payload() {
    let env = Env::default();
    let signer = generate_keypair(0);
    let account = create_account(&env, &signer);

    // A signature by the owner, but of a different payload.
    let payload = BytesN::random(&env);
    let other_payload = BytesN::random(&env);
    assert_eq!(
        env.try_invoke_contract_check_auth::<Error>(
            &account,
            &payload,
            sign(&env, &signer, &other_payload, &[]),
            &vec![&env],
        ),
        Err(Ok(invalid_signature_error()))
    );
}

#[test]
fn test_signature_with_non_empty_context() {
    let env = Env::default();
    let signer = generate_keypair(0);
    let account = create_account(&env, &signer);

    // A signature by the owner of the payload, but made with a non-empty
    // FIPS 204 context, while the account verifies with the empty context.
    let payload = BytesN::random(&env);
    assert_eq!(
        env.try_invoke_contract_check_auth::<Error>(
            &account,
            &payload,
            sign(&env, &signer, &payload, b"some-context"),
            &vec![&env],
        ),
        Err(Ok(invalid_signature_error()))
    );
}

#[test]
fn test_random_bytes_signature() {
    let env = Env::default();
    let signer = generate_keypair(0);
    let account = create_account(&env, &signer);

    // Random bytes in place of the signature are not a valid signature.
    let payload = BytesN::random(&env);
    assert_eq!(
        env.try_invoke_contract_check_auth::<Error>(
            &account,
            &payload,
            BytesN::<3309>::random(&env).into(),
            &vec![&env],
        ),
        Err(Ok(invalid_signature_error()))
    );
}
