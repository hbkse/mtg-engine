use crate::helpers::*;
use crate::ids::SHIAR_SOLDIER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shi'ar Soldier: Flying
// {U}, {T}: Return another target permanent you control to its owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIAR_SOLDIER, "Shi'ar Soldier", "{1}{U}", &["Shi'ar", "Soldier"], 1, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Activated(ActivatedAbility {
    condition: Some(Condition::YourTurn),
    ..ActivatedAbility::new(
        vec![mana("{U}"), Cost::Tap],
        vec![TargetSpec::permanent().you_control().other()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}).with_text("{U}, {T}: Return another target permanent you control to its owner's hand. Activate only during your turn."))
}
