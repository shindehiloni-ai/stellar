#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Struct to represent a sponsorship token
#[contracttype]
#[derive(Clone)]
pub struct SponsorshipToken {
    pub token_id: u64,
    pub event_name: String,
    pub sponsor_address: Address,
    pub slot_level: String,      // e.g., "Gold", "Silver", "Bronze"
    pub slot_value: u64,          // Sponsorship value in stroops
    pub is_active: bool,
}

// Counter for generating unique token IDs
const TOKEN_COUNTER: Symbol = symbol_short!("T_COUNT");

// Mapping token_id to SponsorshipToken
#[contracttype]
pub enum TokenBook {
    Token(u64)
}

// Track total tokens issued
const TOTAL_TOKENS: Symbol = symbol_short!("T_TOTAL");

#[contract]
pub struct EventSponsorshipContract;

#[contractimpl]
impl EventSponsorshipContract {

    // Function to issue a new sponsorship token
    pub fn issue_sponsorship(
        env: Env, 
        event_name: String, 
        sponsor_address: Address,
        slot_level: String,
        slot_value: u64
    ) -> u64 {
        // Require authorization from the sponsor
        sponsor_address.require_auth();

        // Get and increment token counter
        let mut token_counter: u64 = env.storage().instance().get(&TOKEN_COUNTER).unwrap_or(0);
        token_counter += 1;

        // Create new sponsorship token
        let new_token = SponsorshipToken {
            token_id: token_counter,
            event_name,
            sponsor_address: sponsor_address.clone(),
            slot_level,
            slot_value,
            is_active: true,
        };

        // Store the token
        env.storage().instance().set(&TokenBook::Token(token_counter), &new_token);
        
        // Update counters
        env.storage().instance().set(&TOKEN_COUNTER, &token_counter);
        
        let mut total: u64 = env.storage().instance().get(&TOTAL_TOKENS).unwrap_or(0);
        total += 1;
        env.storage().instance().set(&TOTAL_TOKENS, &total);

        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Sponsorship Token Issued - ID: {}", token_counter);
        
        token_counter
    }

    // Function to view a specific sponsorship token
    pub fn view_sponsorship(env: Env, token_id: u64) -> SponsorshipToken {
        let key = TokenBook::Token(token_id);
        
        env.storage().instance().get(&key).unwrap_or(SponsorshipToken {
            token_id: 0,
            event_name: String::from_str(&env, "Not_Found"),
            sponsor_address: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            slot_level: String::from_str(&env, "Not_Found"),
            slot_value: 0,
            is_active: false,
        })
    }

    // Function to revoke/deactivate a sponsorship token
    pub fn revoke_sponsorship(env: Env, token_id: u64, sponsor_address: Address) {
        // Require authorization
        sponsor_address.require_auth();

        let mut token = Self::view_sponsorship(env.clone(), token_id);
        
        // Verify the caller owns this token
        if token.sponsor_address == sponsor_address && token.is_active {
            token.is_active = false;
            
            // Update the token
            env.storage().instance().set(&TokenBook::Token(token_id), &token);
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Sponsorship Token {} Revoked", token_id);
        } else {
            log!(&env, "Unauthorized or Invalid Token");
            panic!("Cannot revoke this token");
        }
    }

    // Function to get total number of tokens issued
    pub fn get_total_tokens(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_TOKENS).unwrap_or(0)
    }
}
