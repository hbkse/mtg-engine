use crate::helpers::*;
use crate::ids::SIEGE_GANG_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Siege-Gang Commander: When this creature enters, create three 1/1 red Goblin creature tokens.
// {1}{R}, Sacrifice a Goblin: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_GANG_COMMANDER,
        "Siege-Gang Commander",
        "{3}{R}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("10e", token_ids::GOBLIN_1_1_RED),
            3,
        ))
        .with_text("When this creature enters, create three 1/1 red Goblin creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin")),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}{R}, Sacrifice a Goblin: This creature deals 2 damage to any target."),
    )
}
