use crate::helpers::*;
use crate::ids::RUNE_CERVIN_RIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rune-Cervin Rider: Flying
// {G/W}{G/W}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNE_CERVIN_RIDER,
        "Rune-Cervin Rider",
        "{3}{W}",
        &["Elf", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{G/W}{G/W}")], vec![], Effect::pump_self(1, 1))
            .with_text("{G/W}{G/W}: This creature gets +1/+1 until end of turn."),
    )
}
