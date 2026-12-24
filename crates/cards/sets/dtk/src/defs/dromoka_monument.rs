use crate::helpers::*;
use crate::ids::DROMOKA_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Dromoka Monument: {T}: Add {G} or {W}.
// {4}{G}{W}: This artifact becomes a 4/4 green and white Dragon artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DROMOKA_MONUMENT, "Dromoka Monument", "{3}")
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
        options: vec![ManaType::Green, ManaType::White],
        count: 1,
    })))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{W}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    // Rule 205.1b: any other creature types are replaced.
                    set_subtypes: Some(vec!["Dragon".into()]),
                    set_colors: Some(vec![Color::Green, Color::White]),
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{4}{G}{W}: This artifact becomes a 4/4 green and white Dragon artifact creature with flying until end of turn."),
    )
}
