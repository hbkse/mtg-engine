use crate::helpers::*;
use crate::ids::ARMOR_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Armor Sliver: All Sliver creatures have "{2}: This creature gets +0/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMOR_SLIVER, "Armor Sliver", "{2}{W}", &["Sliver"], 2, 2)
        .with_ability(sliver_creatures_have(
            Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(0, 1))
                .with_text("{2}: This creature gets +0/+1 until end of turn."),
        ))
}
