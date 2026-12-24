use crate::ids::ORIMS_TOUCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Orim's Touch: Kicker {1}
// Prevent the next 2 damage that would be dealt to any target this turn. If this spell was kicked, prevent the next 4 damage that would be dealt to that permanent or player this turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORIMS_TOUCH, "Orim's Touch", "{W}")
        .with_ability(Ability::kicker("{1}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::if_else(
                Condition::Kicked,
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)),
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
            ),
        )
}
