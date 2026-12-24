use crate::ids::EYE_OF_MALCATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Eye of Malcator: When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// Whenever another artifact you control enters, this artifact becomes a 4/4 Phyrexian Eye artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EYE_OF_MALCATOR, "Eye of Malcator", "{2}{U}")
        .with_ability(
            Ability::when_enters(Effect::scry(2))
                .with_text("When this artifact enters, scry 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        // Rule 205.1b: keeps its other types and subtypes;
                        // only its creature types are replaced (205.1a).
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        set_subtypes: Some(vec!["Phyrexian".into(), "Eye".into()]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever another artifact you control enters, this artifact becomes a 4/4 Phyrexian Eye artifact creature until end of turn."),
        )
}
