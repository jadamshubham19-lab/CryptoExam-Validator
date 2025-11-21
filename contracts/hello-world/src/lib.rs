#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const EXAM_RECORD: Symbol = symbol_short!("EXAMREC");

#[contracttype]
#[derive(Clone)]
pub struct ExamSubmission {
    pub user: Symbol,
    pub exam_id: u64,
    pub score: u64,
    pub passed: bool,
}

#[contract]
pub struct CryptoExamValidator;

#[contractimpl]
impl CryptoExamValidator {
    // Record a user's exam submission with score and pass status
    pub fn submit_exam(env: Env, user: Symbol, exam_id: u64, score: u64, passing_score: u64) {
        let passed = score >= passing_score;
        let record = ExamSubmission {
            user: user.clone(),
            exam_id,
            score,
            passed,
        };
        env.storage().instance().set(&(user.clone(), exam_id), &record);
    }

    // Check if the user has passed a given exam
    pub fn has_passed(env: Env, user: Symbol, exam_id: u64) -> bool {
        let record: Option<ExamSubmission> = env.storage().instance().get(&(user.clone(), exam_id));
        match record {
            Some(r) => r.passed,
            None => false,
        }
    }

    // Retrieve exam score of a user
    pub fn get_score(env: Env, user: Symbol, exam_id: u64) -> u64 {
        let record: Option<ExamSubmission> = env.storage().instance().get(&(user.clone(), exam_id));
        match record {
            Some(r) => r.score,
            None => 0,
        }
    }
}
