use crate::ids::GLISTENING_DELUGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Glistening Deluge: All creatures get -1/-1 until end of turn. Creatures that are green and/or white get an additional -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLISTENING_DELUGE, "Glistening Deluge", "{1}{B}{B}").spell(
        vec![],
        // Rule 611.2c: the creatures are fixed as it resolves.
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .color(Color::Green)
                        .color(Color::White),
                ),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ]),
    )
}
