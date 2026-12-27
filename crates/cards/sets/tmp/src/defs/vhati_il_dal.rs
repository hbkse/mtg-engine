use crate::ids::VHATI_IL_DAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Vhati il-Dal: {T}: Until end of turn, target creature has base power 1 or base toughness 1.
pub fn card() -> CardDefinition {
    let base = |changes: CharacteristicChanges| Effect::Continuous {
        what: Objects::Target(0),
        kind: ContinuousEffectKind::Characteristics(changes),
        until_end_of_turn: true,
    };
    CardDefinition::creature(
        VHATI_IL_DAL,
        "Vhati il-Dal",
        "{2}{B}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            // Rule 608.2d: chosen as it resolves.
            Effect::ChoiceOf(vec![
                base(CharacteristicChanges {
                    set_base_power: Some(1),
                    ..Default::default()
                })
                .worded("Base power 1"),
                base(CharacteristicChanges {
                    set_base_toughness: Some(1),
                    ..Default::default()
                })
                .worded("Base toughness 1"),
            ]),
        )
        .with_text("{T}: Until end of turn, target creature has base power 1 or base toughness 1."),
    )
}
