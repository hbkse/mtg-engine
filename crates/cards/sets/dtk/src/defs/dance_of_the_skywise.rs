use crate::helpers::*;
use crate::ids::DANCE_OF_THE_SKYWISE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Dance of the Skywise: Until end of turn, target creature you control becomes a blue Dragon Illusion with base power and toughness 4/4, loses all abilities, and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DANCE_OF_THE_SKYWISE, "Dance of the Skywise", "{1}{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Blue]),
                set_subtypes: Some(strings(&["Dragon", "Illusion"])),
                set_base_pt: Some((4, 4)),
                lose_all_abilities: true,
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                ..Default::default()
            }),
        ),
    )
}
