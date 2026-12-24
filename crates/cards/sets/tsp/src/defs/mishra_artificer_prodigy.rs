use crate::ids::MISHRA_ARTIFICER_PRODIGY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mishra, Artificer Prodigy: Whenever you cast an artifact spell, you may search your graveyard, hand, and/or library for a card with the same name as that spell and put it onto the battlefield. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRA_ARTIFICER_PRODIGY,
        "Mishra, Artificer Prodigy",
        "{1}{U}{B}{R}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            Effect::Optional {
                // Rules 608.2d, 701.23a: any combination of the three zones;
                // only a library searched is shuffled.
                effect: Box::new(Effect::search_and_or(
                    vec![
                        CardSource::Graveyard,
                        CardSource::HandOf(PlayerRef::Controller),
                        CardSource::Library,
                    ],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as(Objects::Triggering),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        )
        .with_text("Whenever you cast an artifact spell, you may search your graveyard, hand, and/or library for a card with the same name as that spell and put it onto the battlefield. If you search your library this way, shuffle."),
    )
}
