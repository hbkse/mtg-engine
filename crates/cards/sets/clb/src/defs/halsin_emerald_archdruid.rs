use crate::helpers::*;
use crate::ids::HALSIN_EMERALD_ARCHDRUID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Halsin, Emerald Archdruid: {1}: Until end of turn, target token you control becomes a green Bear creature with base power and toughness 4/4 in addition to its other colors and types.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALSIN_EMERALD_ARCHDRUID, "Halsin, Emerald Archdruid", "{3}{G}", &["Elf", "Druid"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::ChooseABackground])
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().token(true).you_control(),
                )],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Bear"]),
                        add_colors: vec![Color::Green],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Until end of turn, target token you control becomes a green Bear creature with base power and toughness 4/4 in addition to its other colors and types."),
        )
}
