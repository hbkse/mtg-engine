use crate::ids::LICIA_SANGUINE_TRIBUNE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Licia, Sanguine Tribune: This spell costs {1} less to cast for each 1 life you gained this turn.
// First strike, lifelink
// Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your turn and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LICIA_SANGUINE_TRIBUNE,
        "Licia, Sanguine Tribune",
        "{5}{R}{W}{B}",
        &["Vampire", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::life_gained_this_turn()))
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![Cost::PayLife(5)],
                vec![],
                Effect::plus_one_counters_on_self(3),
            )
        })
        .with_text("Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your turn and only once each turn."),
    )
}
