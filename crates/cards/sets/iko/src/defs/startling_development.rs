use crate::ids::STARTLING_DEVELOPMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Startling Development: Until end of turn, target creature becomes a blue Serpent with base power and toughness 4/4.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::instant(STARTLING_DEVELOPMENT, "Startling Development", "{1}{U}")
        .with_ability(Ability::cycling("{1}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue]),
                    set_subtypes: Some(vec!["Serpent".into()]),
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
}
