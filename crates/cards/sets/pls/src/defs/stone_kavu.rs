use crate::helpers::*;
use crate::ids::STONE_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stone Kavu: {R}: This creature gets +1/+0 until end of turn.
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_KAVU, "Stone Kavu", "{4}{G}", &["Kavu"], 3, 3)
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
}
