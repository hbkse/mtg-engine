use crate::helpers::*;
use crate::ids::GLINT_HAWK_IDOL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Glint Hawk Idol: Whenever another artifact you control enters, you may have this artifact become a 2/2 Bird artifact creature with flying until end of turn.
// {W}: This artifact becomes a 2/2 Bird artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    let become_bird = || Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_types: Some(vec![CardType::Artifact, CardType::Creature]),
            set_subtypes: Some(vec!["Bird".to_string()]),
            set_base_pt: Some((2, 2)),
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        }),
        until_end_of_turn: true,
    };
    CardDefinition::artifact(GLINT_HAWK_IDOL, "Glint Hawk Idol", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(become_bird()),
                },
            )
            .with_text("Whenever another artifact you control enters, you may have this artifact become a 2/2 Bird artifact creature with flying until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], become_bird())
                .with_text("{W}: This artifact becomes a 2/2 Bird artifact creature with flying until end of turn."),
        )
}
