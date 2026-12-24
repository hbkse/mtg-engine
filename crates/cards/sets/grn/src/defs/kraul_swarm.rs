use crate::helpers::*;
use crate::ids::KRAUL_SWARM;
use mtg_engine_core::ability::{Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kraul Swarm: Flying
// {2}{B}, Discard a creature card: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_SWARM,
        "Kraul Swarm",
        "{4}{B}",
        &["Insect", "Warrior"],
        4,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(graveyard_ability(
        vec![
            mana("{2}{B}"),
            Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}, Discard a creature card: Return this card from your graveyard to your hand.",
    ))
}
