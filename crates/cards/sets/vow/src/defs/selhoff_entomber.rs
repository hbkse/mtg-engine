use crate::ids::SELHOFF_ENTOMBER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Selhoff Entomber: {T}, Discard a creature card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELHOFF_ENTOMBER,
        "Selhoff Entomber",
        "{1}{U}",
        &["Zombie"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Discard a creature card: Draw a card."),
    )
}
