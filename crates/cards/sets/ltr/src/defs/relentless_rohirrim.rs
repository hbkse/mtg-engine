use crate::ids::RELENTLESS_ROHIRRIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Relentless Rohirrim: When this creature enters, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_ROHIRRIM,
        "Relentless Rohirrim",
        "{3}{R}",
        &["Human", "Knight"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ring_tempts_you())
            .with_text("When this creature enters, the Ring tempts you."),
    )
}
