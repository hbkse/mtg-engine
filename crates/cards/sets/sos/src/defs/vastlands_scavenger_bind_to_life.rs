use crate::ids::VASTLANDS_SCAVENGER_BIND_TO_LIFE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Vastlands Scavenger: Deathtouch
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Bind to Life: Mill seven cards. Then put a creature card from among them onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VASTLANDS_SCAVENGER_BIND_TO_LIFE,
        "Vastlands Scavenger",
        "{1}{G}{G}",
        &["Bear", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::instant(VASTLANDS_SCAVENGER_BIND_TO_LIFE, "Bind to Life", "{4}{G}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(7),
                }
                .named("milled"),
                // Rule 701.17c: the milled cards are found in the
                // graveyard they went to.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        ),
    )
}
