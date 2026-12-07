#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, String};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Goal {
    pub name: String,
    pub target: i128,
    pub balance: i128,
    pub closed: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Goal(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum GoalError {
    InvalidAmount = 1,
    InvalidName = 2,
    AlreadyExists = 3,
    NotFound = 4,
    Closed = 5,
    InsufficientBalance = 6,
    TargetNotReached = 7,
    ArithmeticOverflow = 8,
}

#[contract]
pub struct SavingGoal;

fn load_goal(env: &Env, owner: &Address) -> Result<Goal, GoalError> {
    env.storage()
        .persistent()
        .get(&DataKey::Goal(owner.clone()))
        .ok_or(GoalError::NotFound)
}

fn save_goal(env: &Env, owner: &Address, goal: &Goal) {
    env.storage()
        .persistent()
        .set(&DataKey::Goal(owner.clone()), goal);
}

#[contractimpl]
impl SavingGoal {
    /// Create one savings goal for the signing owner. Amounts are accounting units.
    pub fn create_goal(
        env: Env,
        owner: Address,
        name: String,
        target: i128,
    ) -> Result<Goal, GoalError> {
        owner.require_auth();
        if target <= 0 {
            return Err(GoalError::InvalidAmount);
        }
        if name.is_empty() || name.len() > 64 {
            return Err(GoalError::InvalidName);
        }
        if env
            .storage()
            .persistent()
            .has(&DataKey::Goal(owner.clone()))
        {
            return Err(GoalError::AlreadyExists);
        }
        let goal = Goal {
            name,
            target,
            balance: 0,
            closed: false,
        };
        save_goal(&env, &owner, &goal);
        Ok(goal)
    }

    /// Record additional savings; this does not transfer XLM or tokens.
    pub fn add_savings(env: Env, owner: Address, amount: i128) -> Result<Goal, GoalError> {
        owner.require_auth();
        if amount <= 0 {
            return Err(GoalError::InvalidAmount);
        }
        let mut goal = load_goal(&env, &owner)?;
        if goal.closed {
            return Err(GoalError::Closed);
        }
        goal.balance = goal
            .balance
            .checked_add(amount)
            .ok_or(GoalError::ArithmeticOverflow)?;
        save_goal(&env, &owner, &goal);
        Ok(goal)
    }

    /// Record a withdrawal that cannot exceed the recorded balance.
    pub fn withdraw_savings(env: Env, owner: Address, amount: i128) -> Result<Goal, GoalError> {
        owner.require_auth();
        if amount <= 0 {
            return Err(GoalError::InvalidAmount);
        }
        let mut goal = load_goal(&env, &owner)?;
        if goal.closed {
            return Err(GoalError::Closed);
        }
        if amount > goal.balance {
            return Err(GoalError::InsufficientBalance);
        }
        goal.balance -= amount;
        save_goal(&env, &owner, &goal);
        Ok(goal)
    }

    /// Close a completed goal. Closed goals retain their history and cannot change.
    pub fn close_goal(env: Env, owner: Address) -> Result<Goal, GoalError> {
        owner.require_auth();
        let mut goal = load_goal(&env, &owner)?;
        if goal.closed {
            return Err(GoalError::Closed);
        }
        if goal.balance < goal.target {
            return Err(GoalError::TargetNotReached);
        }
        goal.closed = true;
        save_goal(&env, &owner, &goal);
        Ok(goal)
    }

    /// Read a goal without authorization.
    pub fn get_goal(env: Env, owner: Address) -> Result<Goal, GoalError> {
        load_goal(&env, &owner)
    }
}
