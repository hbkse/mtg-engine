use crate::ids::MEPHITIC_VAPORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mephitic Vapors: All creatures get -1/-1 until end of turn.
// Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MEPHITIC_VAPORS, "Mephitic Vapors", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
            Effect::surveil(2),
        ]),
    )
}
