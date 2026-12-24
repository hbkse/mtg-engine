use crate::ids::PRIMEVAL_TITAN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Primeval Titan: Trample
// Whenever this creature enters or attacks, you may search your library for up to two land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMEVAL_TITAN,
        "Primeval Titan",
        "{4}{G}{G}",
        &["Giant"],
        6,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    max: Amount::Fixed(2),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                }),
            },
        )
        .with_text("Whenever this creature enters or attacks, you may search your library for up to two land cards, put them onto the battlefield tapped, then shuffle."),
    )
}
