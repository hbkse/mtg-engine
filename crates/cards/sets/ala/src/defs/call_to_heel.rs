use crate::ids::CALL_TO_HEEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Call to Heel: Return target creature to its owner's hand. Its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALL_TO_HEEL, "Call to Heel", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::DrawCards {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
