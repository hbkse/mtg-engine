use crate::helpers::*;
use crate::ids::THE_HIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// The Hive: {5}, {T}: Create a 1/1 colorless Insect artifact creature token with flying named Wasp. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_HIVE, "The Hive", "{5}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("10e", token_ids::WASP), 1),
        )
        .with_text("{5}, {T}: Create a 1/1 colorless Insect artifact creature token with flying named Wasp."),
    )
}
