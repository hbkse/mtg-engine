use crate::ids::SHRIVEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shrivel: All creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHRIVEL, "Shrivel", "{1}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
}
