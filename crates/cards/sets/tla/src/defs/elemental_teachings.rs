use crate::ids::ELEMENTAL_TEACHINGS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Elemental Teachings: Search your library for up to four land cards with different names and reveal them. An opponent chooses two of those cards. Put the chosen cards into your graveyard and the rest onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("revealed"));
    CardDefinition::instant(ELEMENTAL_TEACHINGS, "Elemental Teachings", "{4}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 701.23a, 701.20b: the found cards are revealed and
                // stay in the library until the instructions below move them.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    max: Amount::Fixed(4),
                    together: vec![Together::DifferentNames],
                    destination: CardDestination::Stay,
                }
                .named("found"),
                Effect::Reveal(Objects::named("found")).named("revealed"),
                Effect::choose_objects(PlayerRef::EachOpponent, found(), 2).named("chosen"),
                // Rule 608.2c: "the rest" onto the battlefield first, while
                // the found cards are still the last moved ones.
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(found().other_than(Objects::named("chosen"))),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::PutIntoGraveyard(Objects::named("chosen")),
            ]),
        )
}
