use crate::helpers::*;
use crate::ids::VERDANT_KRAKEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Verdant Kraken: At the beginning of each player's upkeep, you create a 3/3 green Forest Tentacle land creature token. (It has "{T}: Add {G}." It's affected by summoning sickness until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_KRAKEN,
        "Verdant Kraken",
        "{4}{G}{G}{G}",
        &["Plant", "Kraken"],
        6,
        6,
    )
    .with_ability(
        // Rule 305.6: a Forest has "{T}: Add {G}."
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(
                token("fra", token_ids::FOREST_TENTACLE),
                1,
            ),
        )
        .with_text("At the beginning of each player's upkeep, you create a 3/3 green Forest Tentacle land creature token."),
    )
}
