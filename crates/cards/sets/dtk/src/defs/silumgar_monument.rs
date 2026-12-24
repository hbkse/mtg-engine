use crate::helpers::*;
use crate::ids::SILUMGAR_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Silumgar Monument: {T}: Add {U} or {B}.
// {4}{U}{B}: This artifact becomes a 4/4 blue and black Dragon artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILUMGAR_MONUMENT, "Silumgar Monument", "{3}")
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
        options: vec![ManaType::Blue, ManaType::Black],
        count: 1,
    })))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{U}{B}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    // Rule 205.1b: any other creature types are replaced.
                    set_subtypes: Some(vec!["Dragon".into()]),
                    set_colors: Some(vec![Color::Blue, Color::Black]),
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{4}{U}{B}: This artifact becomes a 4/4 blue and black Dragon artifact creature with flying until end of turn."),
    )
}
