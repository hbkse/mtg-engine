use crate::helpers::*;
use crate::ids::BOUNDLESS_REALMS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Boundless Realms: Search your library for up to X basic land cards, where X is the number of lands you control, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOUNDLESS_REALMS, "Boundless Realms", "{6}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::basic_land_card_in_library(),
            max: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
        },
    )
}
