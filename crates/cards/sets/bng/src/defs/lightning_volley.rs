use crate::helpers::*;
use crate::ids::LIGHTNING_VOLLEY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lightning Volley: Until end of turn, creatures you control gain "{T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_VOLLEY, "Lightning Volley", "{3}{R}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(creatures_you_control()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        ),
    )
}
