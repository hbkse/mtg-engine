use crate::helpers::*;
use crate::ids::NOCTURNAL_RAID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nocturnal Raid: Black creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOCTURNAL_RAID, "Nocturnal Raid", "{2}{B}{B}").spell(
        vec![],
        pump_all(
            ObjectFilter::creature().color(Color::Black),
            Amount::Fixed(2),
        ),
    )
}
