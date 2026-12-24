use crate::ids::ARACHNUS_SPINNER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Arachnus Spinner: Reach
// Tap an untapped Spider you control: Search your graveyard and/or library for a card named Arachnus Web and put it onto the battlefield attached to target creature. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARACHNUS_SPINNER,
        "Arachnus Spinner",
        "{5}{G}",
        &["Spider"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Spider")
                    .you_control()
                    .tapped(false), 1)],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // Rules 608.2d, 701.23a: the graveyard, the library or both;
                // only a library searched is shuffled.
                Effect::search_and_or(vec![CardSource::Graveyard, CardSource::Library], |from| {
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).named("Arachnus Web"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    }
                }).named("found"),
                // Rule 303.4f: the effect says what the Aura enchants.
                Effect::PutOntoBattlefield {
                    what: Objects::named("found"),
                    owner_controls: false,
                    under: None,
                    attached_to: Some(Objects::Target(0)),
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Tap an untapped Spider you control: Search your graveyard and/or library for a card named Arachnus Web and put it onto the battlefield attached to target creature. If you search your library this way, shuffle."),
    )
}
