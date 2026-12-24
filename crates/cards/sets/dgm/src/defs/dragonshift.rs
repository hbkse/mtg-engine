use crate::ids::DRAGONSHIFT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dragonshift: Until end of turn, target creature you control becomes a blue and red Dragon with base power and toughness 4/4, loses all abilities, and gains flying.
// Overload {3}{U}{U}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONSHIFT, "Dragonshift", "{1}{U}{R}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                // Rules 205.1b / 613.1d-f / 613.4b: a blue and red Dragon
                // (its other creature types gone), base 4/4, with flying as
                // its only ability.
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue, Color::Red]),
                    lose_all_creature_types: true,
                    add_subtypes: vec!["Dragon".to_string()],
                    set_base_pt: Some((4, 4)),
                    lose_all_abilities: true,
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_overload(
            "{3}{U}{U}{R}{R}",
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature().you_control()),
                // Rules 205.1b / 613.1d-f / 613.4b: a blue and red Dragon
                // (its other creature types gone), base 4/4, with flying as
                // its only ability.
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue, Color::Red]),
                    lose_all_creature_types: true,
                    add_subtypes: vec!["Dragon".to_string()],
                    set_base_pt: Some((4, 4)),
                    lose_all_abilities: true,
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
}
