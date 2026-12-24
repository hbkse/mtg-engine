use crate::helpers::*;
use crate::ids::LIZARD_CONNORSS_CURSE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Lizard, Connors's Curse: Trample
// Lizard Formula — When Lizard, Connors's Curse enters, up to one other target creature loses all abilities and becomes a green Lizard creature with base power and toughness 4/4.
// (Lizard Formula is an ability word, rule 207.2c. "Becomes a green Lizard
// creature" replaces its colors, card types and creature types but keeps
// its supertypes, rule 205.1a; no duration, so it lasts, rule 611.2a.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIZARD_CONNORSS_CURSE,
        "Lizard, Connors's Curse",
        "{2}{G}{G}",
        &["Lizard", "Villain"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_colors: Some(vec![Color::Green]),
                    set_types: Some(vec![CardType::Creature]),
                    set_subtypes: Some(strings(&["Lizard"])),
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("Lizard Formula — When Lizard, Connors's Curse enters, up to one other target creature loses all abilities and becomes a green Lizard creature with base power and toughness 4/4."),
    )
}
