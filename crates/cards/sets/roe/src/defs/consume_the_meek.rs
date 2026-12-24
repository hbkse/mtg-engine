use crate::ids::CONSUME_THE_MEEK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Consume the Meek: Destroy each creature with mana value 3 or less. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUME_THE_MEEK, "Consume the Meek", "{3}{B}{B}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::creature().max_mana_value(3),
        )),
    )
}
