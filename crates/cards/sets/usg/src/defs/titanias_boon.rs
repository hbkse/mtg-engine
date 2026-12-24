use crate::helpers::*;
use crate::ids::TITANIAS_BOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Titania's Boon: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TITANIAS_BOON, "Titania's Boon", "{3}{G}").spell(
        vec![],
        plus_one_counter(Objects::Matching(creatures_you_control())),
    )
}
