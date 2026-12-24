use crate::ids::HEALING_SALVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Healing Salve: Choose one —
// • Target player gains 3 life.
// • Prevent the next 3 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEALING_SALVE, "Healing Salve", "{W}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(3),
            },
        ),
        (
            vec![TargetSpec::any_target()],
            // Rule 615.7: a shield for the next 3 damage.
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
        ),
    ])
}
