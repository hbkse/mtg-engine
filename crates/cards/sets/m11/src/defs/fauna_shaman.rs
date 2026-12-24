use crate::helpers::*;
use crate::ids::FAUNA_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fauna Shaman: {G}, {T}, Discard a creature card: Search your library for a creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAUNA_SHAMAN,
        "Fauna Shaman",
        "{1}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(Creature)),
            ],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(Creature),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{G}, {T}, Discard a creature card: Search your library for a creature card, reveal it, put it into your hand, then shuffle."),
    )
}
