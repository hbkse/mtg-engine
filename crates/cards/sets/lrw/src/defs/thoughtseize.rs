use crate::ids::THOUGHTSEIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Thoughtseize: Target player reveals their hand. You choose a nonland card from it. That player discards that card. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THOUGHTSEIZE, "Thoughtseize", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand()
                    .owned_by(ControllerFilter::TargetPlayer(0))
                    .not_type(Land),
                1,
            )
            .named("chosen"),
            Effect::DiscardObjects(Objects::named("chosen")),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
