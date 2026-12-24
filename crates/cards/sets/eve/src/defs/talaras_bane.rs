use crate::ids::TALARAS_BANE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Talara's Bane: Target opponent reveals their hand. You choose a green or white creature card from it. You gain life equal to that creature card's toughness, then that player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TALARAS_BANE, "Talara's Bane", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand()
                    .owned_by(ControllerFilter::TargetPlayer(0))
                    .with_type(CardType::Creature)
                    .color(Color::Green)
                    .color(Color::White),
                1,
            )
            .named("chosen"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("chosen"),
                    what: Quantity::Toughness,
                },
            },
            Effect::DiscardObjects(Objects::named("chosen")),
        ]),
    )
}
