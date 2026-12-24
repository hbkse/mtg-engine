use crate::ids::GUARDIAN_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Guardian of the Ages: Defender (This creature can't attack.)
// When a creature attacks you or a planeswalker you control, if this creature has defender, it loses defender and gains trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_THE_AGES,
        "Guardian of the Ages",
        "{7}",
        &["Golem"],
        7,
        7,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        // Rule 603.4: an intervening "if" clause, checked as it triggers
        // and as it resolves.
        Ability::triggered_if(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_keyword(Defender),
            },
            vec![],
            // Rule 611.2: no duration stated, so it lasts indefinitely.
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Defender],
                    add_abilities: vec![Ability::Keyword(Trample)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When a creature attacks you or a planeswalker you control, if this creature has defender, it loses defender and gains trample."),
    )
}
