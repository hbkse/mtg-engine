use crate::ids::AGENCY_OUTFITTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Agency Outfitter: Flying
// When this creature enters, you may search your graveyard, hand and/or library for a card named Magnifying Glass and/or a card named Thinking Cap and put them onto the battlefield. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    let card_named = |name: &str| ObjectFilter::in_zone(FilterZone::Any).named(name);
    CardDefinition::creature(AGENCY_OUTFITTER, "Agency Outfitter", "{4}{U}{U}", &["Sphinx", "Detective"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                // Rules 608.2d, 701.23a: any of the three zones; only a
                // library searched is shuffled.
                effect: Box::new(Effect::search_and_or(
                    vec![
                        CardSource::Graveyard,
                        CardSource::HandOf(PlayerRef::Controller),
                        CardSource::Library,
                    ],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            card_named("Magnifying Glass"),
                            card_named("Thinking Cap"),
                        ]),
                        min: 0,
                        max: 2,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![Together::EachMatchesADifferent(vec![
                            card_named("Magnifying Glass"),
                            card_named("Thinking Cap"),
                        ])],
                    },
                )),
            })
            .with_text("When this creature enters, you may search your graveyard, hand and/or library for a card named Magnifying Glass and/or a card named Thinking Cap and put them onto the battlefield. If you search your library this way, shuffle."),
        )
}
