use hello_world::{GoalError, SavingGoal, SavingGoalClient};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn full_lifecycle_and_closed_goal_are_consistent() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SavingGoal, ());
    let client = SavingGoalClient::new(&env, &id);
    let owner = Address::generate(&env);
    let goal = client.create_goal(&owner, &String::from_str(&env, "Laptop"), &1000);
    assert_eq!(goal.balance, 0);
    assert_eq!(client.add_savings(&owner, &700).balance, 700);
    assert_eq!(client.withdraw_savings(&owner, &200).balance, 500);
    assert_eq!(
        client.try_close_goal(&owner),
        Err(Ok(GoalError::TargetNotReached))
    );
    assert_eq!(client.add_savings(&owner, &500).balance, 1000);
    assert!(client.close_goal(&owner).closed);
    assert_eq!(client.get_goal(&owner).balance, 1000);
    assert_eq!(
        client.try_add_savings(&owner, &1),
        Err(Ok(GoalError::Closed))
    );
    assert_eq!(
        client.try_withdraw_savings(&owner, &1),
        Err(Ok(GoalError::Closed))
    );
    assert_eq!(client.try_close_goal(&owner), Err(Ok(GoalError::Closed)));
}

#[test]
fn rejects_missing_duplicate_invalid_and_overdrawn_goals() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SavingGoal, ());
    let client = SavingGoalClient::new(&env, &id);
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Laptop");
    assert_eq!(client.try_get_goal(&owner), Err(Ok(GoalError::NotFound)));
    assert_eq!(
        client.try_create_goal(&owner, &name, &0),
        Err(Ok(GoalError::InvalidAmount))
    );
    assert_eq!(
        client.try_create_goal(&owner, &String::from_str(&env, ""), &1),
        Err(Ok(GoalError::InvalidName))
    );
    client.create_goal(&owner, &name, &1000);
    assert_eq!(
        client.try_create_goal(&owner, &name, &1000),
        Err(Ok(GoalError::AlreadyExists))
    );
    assert_eq!(
        client.try_add_savings(&owner, &0),
        Err(Ok(GoalError::InvalidAmount))
    );
    assert_eq!(
        client.try_withdraw_savings(&owner, &-1),
        Err(Ok(GoalError::InvalidAmount))
    );
    client.add_savings(&owner, &10);
    assert_eq!(
        client.try_withdraw_savings(&owner, &11),
        Err(Ok(GoalError::InsufficientBalance))
    );
    assert_eq!(client.get_goal(&owner).balance, 10);
}

#[test]
fn rejects_overflow_without_changing_balance() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SavingGoal, ());
    let client = SavingGoalClient::new(&env, &id);
    let owner = Address::generate(&env);
    client.create_goal(&owner, &String::from_str(&env, "Max"), &i128::MAX);
    client.add_savings(&owner, &i128::MAX);
    assert_eq!(
        client.try_add_savings(&owner, &1),
        Err(Ok(GoalError::ArithmeticOverflow))
    );
    assert_eq!(client.get_goal(&owner).balance, i128::MAX);
}

#[test]
fn owner_signature_is_required_for_writes() {
    let env = Env::default();
    let id = env.register(SavingGoal, ());
    let client = SavingGoalClient::new(&env, &id);
    let owner = Address::generate(&env);
    assert!(matches!(
        client.try_create_goal(&owner, &String::from_str(&env, "Laptop"), &1000),
        Err(Err(_))
    ));
}

#[test]
fn different_owners_have_separate_goals() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SavingGoal, ());
    let client = SavingGoalClient::new(&env, &id);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    client.create_goal(&alice, &String::from_str(&env, "A"), &100);
    client.create_goal(&bob, &String::from_str(&env, "B"), &200);
    client.add_savings(&alice, &50);
    assert_eq!(client.get_goal(&alice).balance, 50);
    assert_eq!(client.get_goal(&bob).balance, 0);
}
