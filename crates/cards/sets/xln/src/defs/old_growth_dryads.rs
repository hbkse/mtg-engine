use crate::ids::OLD_GROWTH_DRYADS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Old-Growth Dryads: When this creature enters, each opponent may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLD_GROWTH_DRYADS,
        "Old-Growth Dryads",
        "{G}",
        &["Dryad"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                }),
            }),
        })
        .with_text("When this creature enters, each opponent may search their library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
