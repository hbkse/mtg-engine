use crate::ids::NOVABLAST_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Novablast Wurm: Whenever this creature attacks, destroy all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVABLAST_WURM,
        "Novablast Wurm",
        "{3}{G}{G}{W}{W}",
        &["Wurm"],
        7,
        7,
    )
    .with_ability(
        Ability::when_attacks(Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().other(),
        )))
        .with_text("Whenever this creature attacks, destroy all other creatures."),
    )
}
