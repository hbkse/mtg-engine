use crate::ids::PHANTASMAL_FORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Phantasmal Form: Until end of turn, up to two target creatures each have base power and toughness 3/3, gain flying, and become blue Illusions in addition to their other colors and types.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PHANTASMAL_FORM, "Phantasmal Form", "{2}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            // Rule 205.1b: in addition to their other colors and types.
            Effect::until_end_of_turn(
                Objects::EachTarget,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((3, 3)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    add_colors: vec![Color::Blue],
                    add_subtypes: vec!["Illusion".to_string()],
                    ..Default::default()
                }),
            ),
            Effect::draw(1),
        ]),
    )
}
