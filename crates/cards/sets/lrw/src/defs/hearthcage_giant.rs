use crate::helpers::*;
use crate::ids::HEARTHCAGE_GIANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hearthcage Giant: When this creature enters, create two 3/1 red Elemental Shaman creature tokens.
// Sacrifice an Elemental: Target Giant creature gets +3/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTHCAGE_GIANT,
        "Hearthcage Giant",
        "{6}{R}{R}",
        &["Giant", "Warrior"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("lrw", token_ids::ELEMENTAL_SHAMAN),
            2,
        ))
        .with_text(
            "When this creature enters, create two 3/1 red Elemental Shaman creature tokens.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Elemental"),
            )],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Giant"),
            )],
            Effect::pump(0, 3, 1),
        )
        .with_text("Sacrifice an Elemental: Target Giant creature gets +3/+1 until end of turn."),
    )
}
