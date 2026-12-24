use crate::ids::MORTUS_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mortus Strider: When this creature dies, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORTUS_STRIDER,
        "Mortus Strider",
        "{1}{U}{B}",
        &["Skeleton"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::ReturnToHand(Objects::This))
            .with_text("When this creature dies, return it to its owner's hand."),
    )
}
