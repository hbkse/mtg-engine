use crate::ids::IONIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ionize: Counter target spell. Ionize deals 2 damage to that spell's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IONIZE, "Ionize", "{1}{U}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // The spell's controller as it last existed on the stack.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
