use crate::ids::DEATHBELLOW_WAR_CRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Deathbellow War Cry: Search your library for up to four Minotaur creature cards with different names, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATHBELLOW_WAR_CRY, "Deathbellow War Cry", "{5}{R}{R}{R}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .subtype("Minotaur"),
            max: Amount::Fixed(4),
            together: vec![Together::DifferentNames],
            destination: CardDestination::Battlefield,
        },
    )
}
