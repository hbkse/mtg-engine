use crate::ids::EVERBARK_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Everbark Shaman: {T}, Exile a Treefolk card from your graveyard: Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERBARK_SHAMAN,
        "Everbark Shaman",
        "{4}{G}",
        &["Treefolk", "Shaman"],
        3,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                // Rule 109.2: a Treefolk card, Kindred ones too.
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_control().subtype("Treefolk")),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Forest"),
                2,
                CardDestination::BattlefieldTapped,
            ),
        )
        .with_text("{T}, Exile a Treefolk card from your graveyard: Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle."),
    )
}
