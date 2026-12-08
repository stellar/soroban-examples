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

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Owner,
}

#[contractimpl]
impl MlDsaAccount {
    // Initialize the contract with the ML-DSA-65 public key as the owner.
    // An encoded ML-DSA-65 public key is 1952 bytes.
    pub fn __constructor(env: Env, public_key: BytesN<1952>) {
        env.storage().instance().set(&DataKey::Owner, &public_key);
    }
}

#[contractimpl]
impl CustomAccountInterface for MlDsaAccount {
    type Signature = BytesN<3309>;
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
    // with an empty context.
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
        let public_key: BytesN<1952> = env
            .storage()
            .instance()
            .get::<_, BytesN<1952>>(&DataKey::Owner)
            .unwrap();
        // Empty FIPS 204 context, the default used by most signers. A
        // signature made with any other context does not verify.
        let context = Bytes::new(&env);
        // Panics if the signature is not valid, which fails the authorization.
        env.crypto()
            .ml_dsa_65_verify(&public_key, &signature_payload.into(), &signature, &context);
        Ok(())
    }
}

mod test;
