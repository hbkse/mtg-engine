use crate::ids::FESTERGLOOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Festergloom: Nonblack creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FESTERGLOOM, "Festergloom", "{2}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_color(Color::Black)),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
}
