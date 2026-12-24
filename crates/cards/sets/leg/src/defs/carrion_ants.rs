use crate::helpers::*;
use crate::ids::CARRION_ANTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Carrion Ants: {1}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_ANTS, "Carrion Ants", "{2}{B}{B}", &["Insect"], 0, 1)
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 1))
                .with_text("{1}: This creature gets +1/+1 until end of turn."),
        )
}
