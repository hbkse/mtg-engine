use crate::ids::OVINIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Ovinize: Until end of turn, target creature loses all abilities and has base power and toughness 0/1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVINIZE, "Ovinize", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(0),
                Amount::Fixed(1),
                true,
            ),
        ]),
    )
}
