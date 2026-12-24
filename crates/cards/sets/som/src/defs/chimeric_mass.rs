use crate::helpers::*;
use crate::ids::CHIMERIC_MASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Chimeric Mass: This artifact enters with X charge counters on it.
// {1}: Until end of turn, this artifact becomes a Construct artifact creature with "This creature's power and toughness are each equal to the number of charge counters on it."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_MASS, "Chimeric Mass", "{X}")
        // Rule 614.1c.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![CardType::Artifact, CardType::Creature]),
                        set_subtypes: Some(vec!["Construct".to_string()]),
                        base_pt_from_counters: Some(named("charge")),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Until end of turn, this artifact becomes a Construct artifact creature with \"This creature's power and toughness are each equal to the number of charge counters on it.\""),
        )
}
