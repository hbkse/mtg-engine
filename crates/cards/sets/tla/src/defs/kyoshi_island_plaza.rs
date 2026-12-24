use crate::helpers::*;
use crate::ids::KYOSHI_ISLAND_PLAZA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kyoshi Island Plaza: When Kyoshi Island Plaza enters, search your library for up to X basic land cards, where X is the number of Shrines you control. Put those cards onto the battlefield tapped, then shuffle.
// Whenever another Shrine you control enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KYOSHI_ISLAND_PLAZA, "Kyoshi Island Plaza", "{3}{G}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::when_enters(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: shrines_you_control(),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            })
            .with_text("When Kyoshi Island Plaza enters, search your library for up to X basic land cards, where X is the number of Shrines you control. Put those cards onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                another_shrine_enters(),
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("Whenever another Shrine you control enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
