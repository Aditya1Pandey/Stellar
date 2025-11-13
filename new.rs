#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, log, String, Symbol, symbol_short};

// ---- Data types ----

#[contracttype]
#[derive(Clone)]
pub struct Donation {
    pub donor: String,
    pub amount: i128,
    pub cause: String,
}

#[contracttype]
#[derive(Clone)]
pub struct DonationStats {
    pub total_donations: i128,
    pub total_donors: u64,
}

#[contracttype]
pub enum DonationBook {
    Donation(u64),
}

// ---- Storage keys ----
const DONATION_STATS: Symbol = symbol_short!("D_STATS");
const DONATION_COUNT: Symbol = symbol_short!("D_COUNT");

// ---- Contract ----
#[contract]
pub struct MicroDonationContract;

#[contractimpl]
impl MicroDonationContract {
    /// Make a micro-donation.
    /// - returns: donation id (u64)
    pub fn donate(env: Env, donor: String, cause: String, amount: i128) -> u64 {
        if amount <= 0 {
            panic!("Donation amount must be positive");
        }

        // read and increment donation counter
        let mut count: u64 = env.storage().instance().get(&DONATION_COUNT).unwrap_or(0u64);
        count = count.checked_add(1).expect("counter overflow");

        // create donation record
        let donation = Donation {
            donor: donor.clone(),
            amount,
            cause: cause.clone(),
        };

        // store donation by id
        env.storage()
            .instance()
            .set(&DonationBook::Donation(count), &donation);

        // update global stats
        let mut stats: DonationStats = env
            .storage()
            .instance()
            .get(&DONATION_STATS)
            .unwrap_or(DonationStats {
                total_donations: 0i128,
                total_donors: 0u64,
            });

        stats.total_donations = stats
            .total_donations
            .checked_add(amount)
            .expect("amount overflow");
        stats.total_donors = stats
            .total_donors
            .checked_add(1)
            .expect("donors overflow");

        env.storage().instance().set(&DONATION_STATS, &stats);
        env.storage().instance().set(&DONATION_COUNT, &count);

        log!(&env, "Donation recorded: id={}, donor={}, cause={}, amount={}", count, donor, cause, amount);

        count
    }

    /// View global donation statistics
    pub fn view_stats(env: Env) -> DonationStats {
        env.storage()
            .instance()
            .get(&DONATION_STATS)
            .unwrap_or(DonationStats {
                total_donations: 0i128,
                total_donors: 0u64,
            })
    }

    /// View a donation record by its ID
    pub fn view_donation_by_id(env: Env, id: u64) -> Donation {
        env.storage()
            .instance()
            .get(&DonationBook::Donation(id))
            .unwrap_or(Donation {
                donor: String::from_str(&env, "Not_Found"),
                amount: 0,
                cause: String::from_str(&env, "Not_Found"),
            })
    }
}
