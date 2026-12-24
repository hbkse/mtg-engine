use crate::ids::URZAS_RAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urza's Rage: Kicker {8}{R}
// This spell can't be countered.
// Urza's Rage deals 3 damage to any target. If this spell was kicked, instead it deals 10 damage to that permanent or player and the damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URZAS_RAGE, "Urza's Rage", "{2}{R}")
        .with_ability(Ability::kicker("{8}{R}"))
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::if_else(
                Condition::Kicked,
                Effect::seq(vec![
                    // Rule 615.12.
                    Effect::damage_by_cant_be_prevented(Objects::This),
                    Effect::damage(10, 0),
                ]),
                Effect::damage(3, 0),
            ),
        )
}
