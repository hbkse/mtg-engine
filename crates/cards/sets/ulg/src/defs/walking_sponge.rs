use crate::ids::WALKING_SPONGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Walking Sponge: {T}: Target creature loses your choice of flying, first strike, or trample until end of turn.
pub fn card() -> CardDefinition {
    let loses = |keyword: Keyword| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_keywords: vec![keyword],
                ..Default::default()
            }),
        )
    };
    CardDefinition::creature(WALKING_SPONGE, "Walking Sponge", "{1}{U}", &["Sponge"], 1, 1)
// Rule 608.2d: chosen as it resolves.
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::ChoiceOf(vec![loses(Keyword::Flying).worded("Flying"), loses(Keyword::FirstStrike).worded("First strike"), loses(Keyword::Trample).worded("Trample")])).with_text("{T}: Target creature loses your choice of flying, first strike, or trample until end of turn."))
}
