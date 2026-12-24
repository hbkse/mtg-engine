use crate::ids::COERCIVE_RECRUITER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coercive Recruiter: Whenever this creature or another Pirate you control enters, gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and becomes a Pirate in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COERCIVE_RECRUITER,
        "Coercive Recruiter",
        "{4}{R}",
        &["Orc", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Pirate").you_control(),
            ])),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Pirate".to_string()],
                        add_abilities: vec![Ability::Keyword(Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("Whenever this creature or another Pirate you control enters, gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and becomes a Pirate in addition to its other types."),
    )
}
