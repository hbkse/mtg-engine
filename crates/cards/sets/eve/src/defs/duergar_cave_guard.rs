use crate::helpers::*;
use crate::ids::DUERGAR_CAVE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Duergar Cave-Guard: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// {R/W}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUERGAR_CAVE_GUARD,
        "Duergar Cave-Guard",
        "{3}{R}",
        &["Dwarf", "Warrior"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::activated(vec![mana("{R/W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R/W}: This creature gets +1/+0 until end of turn."),
    )
}
