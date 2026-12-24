use crate::helpers::*;
use crate::ids::REDIRECT_LIGHTNING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Redirect Lightning: As an additional cost to cast this spell, pay 5 life or pay {2}.
// Change the target of target spell or ability with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDIRECT_LIGHTNING, "Redirect Lightning", "{R}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::AdditionalCost(Cost::LifeOrPay {
            life: 5,
            mana: cost("{2}"),
        }))
        .spell(
            vec![TargetSpec::spell_or_ability_with_single_target()],
            Effect::change_target(0),
        )
}
