use crate::ids::BURNING_RUNE_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, Together};

// Burning-Rune Demon: Flying
// When this creature enters, you may search your library for exactly two cards not named Burning-Rune Demon that have different names. If you do, reveal those cards. An opponent chooses one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_RUNE_DEMON,
        "Burning-Rune Demon",
        "{4}{B}{B}",
        &["Demon", "Berserker"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::Search {
                    filter: ObjectFilter::card_in_library().with(Predicate::Not(Box::new(
                        Predicate::Name("Burning-Rune Demon".to_string()),
                    ))),
                    max: Amount::Fixed(2),
                    together: vec![
                        Together::DifferentNames,
                        Together::AtLeast(Amount::Fixed(2)),
                    ],
                    destination: CardDestination::Stay,
                    shuffle: false,
                }.named("found"),
                Effect::choose_objects(
                    PlayerRef::EachOpponent,
                    ObjectFilter::card_in_library().among(Objects::named("found")),
                    1,
                ).named("chosen"),
                Effect::PutIntoGraveyard(Objects::Matching(
                    ObjectFilter::card_in_library()
                        .among(Objects::named("found"))
                        .other_than(Objects::named("chosen")),
                )),
                Effect::ReturnToHand(Objects::named("chosen")),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ])),
        })
        .with_text("When this creature enters, you may search your library for exactly two cards not named Burning-Rune Demon that have different names. If you do, reveal those cards. An opponent chooses one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle."),
    )
}
