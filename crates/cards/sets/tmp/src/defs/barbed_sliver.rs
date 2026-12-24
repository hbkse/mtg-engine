use crate::helpers::*;
use crate::ids::BARBED_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Barbed Sliver: All Sliver creatures have "{2}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBED_SLIVER, "Barbed Sliver", "{2}{R}", &["Sliver"], 2, 2)
        .with_ability(sliver_creatures_have(
            Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0))
                .with_text("{2}: This creature gets +1/+0 until end of turn."),
        ))
}
