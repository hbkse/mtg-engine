use crate::ids::HEALING_LEAVES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Healing Leaves: Choose one —
// • Target player gains 3 life.
// • Prevent the next 3 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEALING_LEAVES, "Healing Leaves", "{G}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(3),
            },
        ),
        (
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
        ),
    ])
}
