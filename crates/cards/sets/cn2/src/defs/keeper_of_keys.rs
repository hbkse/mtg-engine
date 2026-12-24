use crate::helpers::*;
use crate::ids::KEEPER_OF_KEYS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Keeper of Keys: When this creature enters, you become the monarch.
// At the beginning of your upkeep, if you're the monarch, creatures you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_KEYS,
        "Keeper of Keys",
        "{3}{U}{U}",
        &["Human", "Rogue", "Mutant"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::you_are_the_monarch(),
            vec![], // Rule 611.2c: not a characteristic, so it also covers creatures you
            // control later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: creatures_you_control(),
                restriction: Restriction::CantBeBlocked,
            })]),
        )
        .with_text("At the beginning of your upkeep, if you're the monarch, creatures you control can't be blocked this turn."),
    )
}
