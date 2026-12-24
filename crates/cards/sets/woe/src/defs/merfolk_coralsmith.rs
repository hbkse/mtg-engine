use crate::helpers::*;
use crate::ids::MERFOLK_CORALSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Merfolk Coralsmith: {1}: This creature gets +1/-1 until end of turn.
// When this creature dies, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_CORALSMITH,
        "Merfolk Coralsmith",
        "{2}{U}",
        &["Merfolk"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
            .with_text("{1}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(Ability::when_dies(Effect::scry(2)).with_text("When this creature dies, scry 2."))
}
