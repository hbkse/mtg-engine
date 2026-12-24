use crate::helpers::*;
use crate::ids::PURSUE_GLORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pursue Glory: Attacking creatures get +2/+0 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PURSUE_GLORY, "Pursue Glory", "{3}{R}")
        .spell(
            vec![],
            pump_all(ObjectFilter::creature().attacking(), Amount::Fixed(2)),
        )
        .with_ability(Ability::cycling("{2}"))
}
