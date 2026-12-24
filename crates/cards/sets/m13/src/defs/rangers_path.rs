use crate::ids::RANGERS_PATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ranger's Path: Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANGERS_PATH, "Ranger's Path", "{3}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().subtype("Forest"),
            max: Amount::Fixed(2),
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
        },
    )
}
