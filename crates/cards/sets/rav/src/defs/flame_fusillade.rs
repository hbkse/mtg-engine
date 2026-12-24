use crate::ids::FLAME_FUSILLADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flame Fusillade: Until end of turn, permanents you control gain "{T}: This permanent deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_FUSILLADE, "Flame Fusillade", "{3}{R}").spell(
        vec![],
        // Rule 611.2c: the permanents you control as this resolves.
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::permanent().you_control()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This permanent deals 1 damage to any target."),
        ),
    )
}
