use crate::ids::EYEBLIGHT_MASSACRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eyeblight Massacre: Non-Elf creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EYEBLIGHT_MASSACRE, "Eyeblight Massacre", "{2}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_subtype("Elf")),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        },
    )
}
