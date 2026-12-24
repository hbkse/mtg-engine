use crate::helpers::*;
use crate::ids::SHADES_BREATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::state::*;

// Shade's Breath: Until end of turn, each creature you control becomes a black Shade and gains "{B}: This creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADES_BREATH, "Shade's Breath", "{1}{B}").spell(
        vec![],
        Effect::until_end_of_turn(
            Objects::Matching(creatures_you_control()),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                set_subtypes: Some(strings(&["Shade"])),
                add_abilities: vec![
                    Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
                        .with_text("{B}: This creature gets +1/+1 until end of turn."),
                ],
                ..Default::default()
            }),
        ),
    )
}
