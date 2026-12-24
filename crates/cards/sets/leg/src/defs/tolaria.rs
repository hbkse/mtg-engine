use crate::ids::TOLARIA;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Tolaria: {T}: Add {U}.
// {T}: Target creature loses banding and all "bands with other" abilities until end of turn. Activate only during any upkeep step.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOLARIA, "Tolaria").legendary().with_ability(Ability::tap_for_mana(ManaType::Blue))
.with_ability(Ability::Activated(ActivatedAbility { condition: Some(Condition::DuringStep(Step::Upkeep)), ..ActivatedAbility::new(vec![Cost::Tap], vec![TargetSpec::creature()],
 // Rule 702.22b: losing banding loses "bands with other" too.
 Effect::until_end_of_turn(Objects::Target(0), ContinuousEffectKind::Characteristics(CharacteristicChanges { lose_keywords: vec![Keyword::Banding], ..Default::default() }))) })
 .with_text("{T}: Target creature loses banding and all \"bands with other\" abilities until end of turn. Activate only during any upkeep step."))
}
