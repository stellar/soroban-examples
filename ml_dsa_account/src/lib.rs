//! This is a minimal example of an account contract.
//!
//! The account is owned by a single ML-DSA-65 (FIPS 204) public key, so its
//! authorization uses a post-quantum signature verified by the host function
//! added in protocol 30 (CAP-0087).
//!
//! For a more advanced example that demonstrates all the capabilities of the
//! Soroban account contracts see the `account` example.
#![no_std]

#[contract]
struct MlDsaAccount;

use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contractimpl, contracttype,
    crypto::Hash,
    Bytes, BytesN, Env, Error, Vec,
};

// Size in bytes of an encoded ML-DSA-65 public key (FIPS 204).
pub const PUBLIC_KEY_LEN: usize = 1952;
// Size in bytes of an encoded ML-DSA-65 signature (FIPS 204).
pub const SIGNATURE_LEN: usize = 3309;

// FIPS 204 context string the owner signs with. The context provides domain
// separation: a signature made under one context does not verify under
// another. This account uses the empty context, the default used by most
// signers. Set it to an application-specific value to bind signatures to it.
pub const CONTEXT: &[u8] = b"";

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Owner,
}

#[contractimpl]
impl MlDsaAccount {
    // Initialize the contract with the ML-DSA-65 public key as the owner.
    pub fn __constructor(env: Env, public_key: BytesN<PUBLIC_KEY_LEN>) {
        env.storage().instance().set(&DataKey::Owner, &public_key);
    }
}

#[contractimpl]
impl CustomAccountInterface for MlDsaAccount {
    type Signature = BytesN<SIGNATURE_LEN>;
    type Error = Error;

    // This is the 'entry point' of the account contract and every account
    // contract has to implement it. `require_auth` calls for the Address of
    // this contract will result in calling this `__check_auth` function with
    // the appropriate arguments. Implementing `CustomAccountInterface` makes
    // the compiler check that its signature matches what the host expects.
    //
    // This should return `Ok(())` if authentication and authorization checks
    // have been passed and return an error (or panic) otherwise.
    //
    // `__check_auth` takes the payload that needed to be signed, the
    // signature (`Self::Signature`, an encoded ML-DSA-65 signature here) and
    // authorization context that contains all the invocations that this call
    // tries to verify (not used in this example).
    //
    // In this example `__check_auth` only verifies the signature: a pure (not
    // pre-hashed) ML-DSA-65 signature over the raw 32-byte `signature_payload`
    // with `CONTEXT`.
    //
    // Note, that `__check_auth` function shouldn't call `require_auth` on the
    // contract's own address in order to avoid infinite recursion.
    #[allow(non_snake_case)]
    fn __check_auth(
        env: Env,
        signature_payload: Hash<32>,
        signature: Self::Signature,
        _auth_contexts: Vec<Context>,
    ) -> Result<(), Self::Error> {
        let public_key: BytesN<PUBLIC_KEY_LEN> =
            env.storage().instance().get(&DataKey::Owner).unwrap();
        // A signature made with any other context does not verify.
        let context = Bytes::from_slice(&env, CONTEXT);
        // Panics if the signature is not valid, which fails the authorization.
        env.crypto()
            .ml_dsa_65_verify(&public_key, &signature_payload.into(), &signature, &context);
        Ok(())
    }
}

mod test;
