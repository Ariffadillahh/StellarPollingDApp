#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, Symbol, Vec, String
};

#[contracttype]
#[derive(Clone)]
pub struct Poll {
    pub id: u64,
    pub title: String,
    pub vote_a: u32,
    pub vote_b: u32,
}

const POLL_DATA: Symbol = symbol_short!("POLLS");

#[contract]
pub struct PollingContract;

#[contractimpl]
impl PollingContract {

    pub fn get_polls(env: Env) -> Vec<Poll> {
        env.storage().instance().get(&POLL_DATA).unwrap_or(Vec::new(&env))
    }

    pub fn create_vote(env: Env, title: String) -> String {
        let mut polls: Vec<Poll> =
            env.storage().instance().get(&POLL_DATA).unwrap_or(Vec::new(&env));

        let poll = Poll {
            id: env.prng().gen::<u64>(),
            title,
            vote_a: 0,
            vote_b: 0,
        };

        polls.push_back(poll);

        env.storage().instance().set(&POLL_DATA, &polls);

        String::from_str(&env, "Polling berhasil dibuat")
    }

    pub fn vote(env: Env, id: u64, option: u32) -> String {
        let mut polls: Vec<Poll> =
            env.storage().instance().get(&POLL_DATA).unwrap_or(Vec::new(&env));

        for i in 0..polls.len() {
            let mut poll = polls.get(i).unwrap();

            if poll.id == id {
                if option == 1 {
                    poll.vote_a += 1;
                } else if option == 2 {
                    poll.vote_b += 1;
                }

                polls.set(i, poll);
                env.storage().instance().set(&POLL_DATA, &polls);

                return String::from_str(&env, "Vote berhasil");
            }
        }

        String::from_str(&env, "Polling tidak ditemukan")
    }

    pub fn delete_vote(env: Env, id: u64) -> String {
        let mut polls: Vec<Poll> =
            env.storage().instance().get(&POLL_DATA).unwrap_or(Vec::new(&env));

        for i in 0..polls.len() {
            if polls.get(i).unwrap().id == id {
                polls.remove(i);

                env.storage().instance().set(&POLL_DATA, &polls);

                return String::from_str(&env, "Polling berhasil dihapus");
            }
        }

        String::from_str(&env, "Polling tidak ditemukan")
    }
}