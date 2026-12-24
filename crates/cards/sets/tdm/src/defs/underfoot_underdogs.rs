use crate::helpers::*;
use crate::ids::UNDERFOOT_UNDERDOGS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Underfoot Underdogs: When this creature enters, create a 1/1 red Goblin creature token.
// {1}, {T}: Target creature you control with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERFOOT_UNDERDOGS,
        "Underfoot Underdogs",
        "{2}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("tdm", token_ids::GOBLIN_1_1_RED),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 red Goblin creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().max_power(2),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}, {T}: Target creature you control with power 2 or less can't be blocked this turn."),
    )
}
