//! This is a basic custom account contract whose authorization is a single
//! post quantum ML-DSA signature. It uses the ML-DSA-65 verification host
//! function added in CAP-0087 (FIPS 204, the NIST module lattice digital
//! signature standard), so the account stays secure against an adversary with
//! a capable quantum computer, unlike Ed25519 or ECDSA accounts.
//!
//! The shape mirrors the other custom account examples (`simple_account`,
//! `bls_signature`): a verifying key is stored at construction, and
//! `__check_auth` verifies the signature over the authorization payload.
//!
//! WARNING it is intended for demonstration purpose only. It is not
//! security audited and not safe to use in production.
#![no_std]
use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contracterror, contractimpl, contracttype,
    crypto::Hash,
    Bytes, BytesN, Env, Vec,
};

#[contract]
pub struct PostQuantumAccount;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Owner,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum AccError {
    NotInitialized = 1,
}

// ML-DSA-65 encoded sizes from FIPS 204, also listed in CAP-0087.
// Verifying key is 1952 bytes and the signature is 3309 bytes.
#[contractimpl]
impl PostQuantumAccount {
    pub fn __constructor(env: Env, owner: BytesN<1952>) {
        // Store the ML-DSA-65 verifying key that owns this account.
        env.storage().instance().set(&DataKey::Owner, &owner);
    }
}

#[contractimpl(contracttrait)]
impl CustomAccountInterface for PostQuantumAccount {
    type Signature = BytesN<3309>;

    type Error = AccError;

    #[allow(non_snake_case)]
    fn __check_auth(
        env: Env,
        signature_payload: Hash<32>,
        signature: Self::Signature,
        _auth_contexts: Vec<Context>,
    ) -> Result<(), AccError> {
        let owner: BytesN<1952> = env
            .storage()
            .instance()
            .get(&DataKey::Owner)
            .ok_or(AccError::NotInitialized)?;

        // Verify the signature over the 32 byte authorization payload using the
        // pure (non pre hashed) ML-DSA.Verify interface with an empty context.
        // The host function traps if the signature does not verify, which fails
        // authorization, so reaching the end means the signature is valid.
        let message: Bytes = signature_payload.into();
        let context = Bytes::new(&env);
        env.crypto()
            .ml_dsa_65_verify(&owner, &message, &signature, &context);

        Ok(())
    }
}

mod test;
