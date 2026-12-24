use crate::helpers::*;
use crate::ids::OKOS_HOSPITALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oko's Hospitality: Creatures you control have base power and toughness 3/3 until end of turn. You may search your library and/or graveyard for a card named Oko, the Trickster, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OKOS_HOSPITALITY, "Oko's Hospitality", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the creatures there as it resolves.
            Effect::set_base_power_toughness(
                Objects::Matching(creatures_you_control()),
                Amount::Fixed(3),
                Amount::Fixed(3),
                true,
            ),
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).named("Oko, the Trickster"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        ]),
    )
}
