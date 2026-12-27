use crate::ids::URBORG;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Urborg: {T}: Add {B}.
// {T}: Target creature loses first strike or swampwalk until end of turn.
pub fn card() -> CardDefinition {
    let loses = |keyword| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_keywords: vec![keyword],
                ..Default::default()
            }),
        )
    };
    CardDefinition::land(URBORG, "Urborg")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::ChoiceOf(vec![
                    loses(Keyword::FirstStrike).worded("First strike"),
                    loses(Keyword::Swampwalk).worded("Swampwalk"),
                ]),
            )
            .with_text("{T}: Target creature loses first strike or swampwalk until end of turn."),
        )
}
