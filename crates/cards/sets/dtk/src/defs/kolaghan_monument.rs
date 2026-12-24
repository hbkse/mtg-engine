use crate::helpers::*;
use crate::ids::KOLAGHAN_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Kolaghan Monument: {T}: Add {B} or {R}.
// {4}{B}{R}: This artifact becomes a 4/4 black and red Dragon artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KOLAGHAN_MONUMENT, "Kolaghan Monument", "{3}")
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
        options: vec![ManaType::Black, ManaType::Red],
        count: 1,
    })))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}{R}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    // Rule 205.1b: any other creature types are replaced.
                    set_subtypes: Some(vec!["Dragon".into()]),
                    set_colors: Some(vec![Color::Black, Color::Red]),
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{4}{B}{R}: This artifact becomes a 4/4 black and red Dragon artifact creature with flying until end of turn."),
    )
}
