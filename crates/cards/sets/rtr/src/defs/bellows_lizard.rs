use crate::helpers::*;
use crate::ids::BELLOWS_LIZARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bellows Lizard: {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BELLOWS_LIZARD, "Bellows Lizard", "{R}", &["Lizard"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
        )
}
