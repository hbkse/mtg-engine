use crate::ids::JADED_ANALYST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Jaded Analyst: Defender
// Whenever you draw your second card each turn, this creature loses defender and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JADED_ANALYST, "Jaded Analyst", "{1}{U}", &["Human", "Detective"], 3, 2)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Defender],
                        add_abilities: vec![Ability::Keyword(Keyword::Vigilance)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("Whenever you draw your second card each turn, this creature loses defender and gains vigilance until end of turn."),
        )
}
