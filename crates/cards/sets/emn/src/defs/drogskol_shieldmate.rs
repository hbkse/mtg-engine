use crate::helpers::*;
use crate::ids::DROGSKOL_SHIELDMATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Drogskol Shieldmate: Flash
// When this creature enters, other creatures you control get +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROGSKOL_SHIELDMATE,
        "Drogskol Shieldmate",
        "{2}{W}",
        &["Spirit", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(creatures_you_control().other()),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "When this creature enters, other creatures you control get +0/+1 until end of turn.",
        ),
    )
}
