use crate::helpers::*;
use crate::ids::QUARK_HUMBLE_PROPRIETOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Quark, Humble Proprietor: You can't sacrifice Treasure tokens.
// At the beginning of each upkeep, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUARK_HUMBLE_PROPRIETOR,
        "Quark, Humble Proprietor",
        "{2}{R}",
        &["Ferengi", "Rogue"],
        1,
        2,
    )
    .legendary()
    // Rule 701.21a, 101.2: the Treasure tokens you control can't be sacrificed.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::permanent()
            .subtype("Treasure")
            .token(true)
            .you_control(),
        restriction: Restriction::CantBeSacrificed,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("trk", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of each upkeep, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    )
}
