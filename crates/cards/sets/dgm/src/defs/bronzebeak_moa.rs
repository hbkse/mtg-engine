use crate::helpers::*;
use crate::ids::BRONZEBEAK_MOA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bronzebeak Moa: Whenever another creature you control enters, this creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRONZEBEAK_MOA, "Bronzebeak Moa", "{2}{G}{W}", &["Bird"], 2, 2).with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(3, 3))
            .with_text("Whenever another creature you control enters, this creature gets +3/+3 until end of turn."),
    )
}
