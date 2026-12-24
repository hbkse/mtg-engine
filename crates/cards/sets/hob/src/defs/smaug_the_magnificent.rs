use crate::helpers::*;
use crate::ids::SMAUG_THE_MAGNIFICENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smaug the Magnificent: Flying, haste
// Whenever Smaug attacks, he deals damage equal to the number of Treasures you control to any target.
// At the beginning of your upkeep, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMAUG_THE_MAGNIFICENT,
        "Smaug the Magnificent",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Treasure").you_control()),
            },
        )
        .with_text("Whenever Smaug attacks, he deals damage equal to the number of Treasures you control to any target."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of your upkeep, create a Treasure token."),
    )
}
