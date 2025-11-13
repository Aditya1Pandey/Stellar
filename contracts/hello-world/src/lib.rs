#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to track donations for each cause
#[contracttype]
#[derive(Clone)]
pub struct Cause {
    pub cause_id: u64,
    pub name: String,
    pub description: String,
    pub total_donated: i128,
    pub donor_count: u64,
    pub is_active: bool,
}

// Structure to track individual donation records
#[contracttype]
#[derive(Clone)]
pub struct DonationRecord {
    pub donor: Address,
    pub cause_id: u64,
    pub amount: i128,
    pub timestamp: u64,
}

// Mapping cause_id to Cause struct
#[contracttype]
pub enum CauseBook {
    Cause(u64)
}

// Counter for creating unique cause IDs
const CAUSE_COUNT: Symbol = symbol_short!("C_COUNT");

#[contract]
pub struct MicroDonationContract;

#[contractimpl]
impl MicroDonationContract {

    /// Create a new donation cause
    pub fn create_cause(env: Env, name: String, description: String) -> u64 {
        let mut cause_count: u64 = env.storage().instance().get(&CAUSE_COUNT).unwrap_or(0);
        cause_count += 1;

        let new_cause = Cause {
            cause_id: cause_count,
            name,
            description,
            total_donated: 0,
            donor_count: 0,
            is_active: true,
        };

        env.storage().instance().set(&CauseBook::Cause(cause_count), &new_cause);
        env.storage().instance().set(&CAUSE_COUNT, &cause_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Cause created with ID: {}", cause_count);
        cause_count
    }

    /// Donate to a specific cause
    pub fn donate(env: Env, donor: Address, cause_id: u64, amount: i128) {
        donor.require_auth();

        if amount <= 0 {
            panic!("Donation amount must be positive");
        }

        let mut cause = Self::view_cause(env.clone(), cause_id);
        
        if !cause.is_active {
            panic!("Cause is not active");
        }

        if cause.cause_id == 0 {
            panic!("Cause does not exist");
        }

        // Update cause statistics
        cause.total_donated += amount;
        cause.donor_count += 1;

        env.storage().instance().set(&CauseBook::Cause(cause_id), &cause);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Donated {} to cause ID: {}", amount, cause_id);
    }

    /// View details of a specific cause
    pub fn view_cause(env: Env, cause_id: u64) -> Cause {
        let key = CauseBook::Cause(cause_id);
        
        env.storage().instance().get(&key).unwrap_or(Cause {
            cause_id: 0,
            name: String::from_str(&env, "Not Found"),
            description: String::from_str(&env, "Not Found"),
            total_donated: 0,
            donor_count: 0,
            is_active: false,
        })
    }

    /// Deactivate a cause (only the cause creator should call this in production)
    pub fn deactivate_cause(env: Env, cause_id: u64) {
        let mut cause = Self::view_cause(env.clone(), cause_id);
        
        if cause.cause_id == 0 {
            panic!("Cause does not exist");
        }

        cause.is_active = false;
        env.storage().instance().set(&CauseBook::Cause(cause_id), &cause);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Cause ID: {} has been deactivated", cause_id);
    }
}