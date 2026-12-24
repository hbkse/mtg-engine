use crate::helpers::*;
use crate::ids::SCUTTLING_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Scuttling Sentinel: Flash
// Vigilance
// When this creature enters, put a +1/+1 counter on another target creature you control. Until end of turn, that creature becomes a blue Crab in addition to its other types and gains hexproof. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCUTTLING_SENTINEL, "Scuttling Sentinel", "{1}{G/U}{G/U}", &["Crab", "Elf"], 3, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    plus_one(Objects::Target(0), 1),
                    // Rule 105.3: blue replaces its colors; 205.1b: the type
                    // is added.
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_colors: Some(vec![Color::Blue]),
                            add_subtypes: vec!["Crab".into()],
                            add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("When this creature enters, put a +1/+1 counter on another target creature you control. Until end of turn, that creature becomes a blue Crab in addition to its other types and gains hexproof. (It can't be the target of spells or abilities your opponents control.)"),
        )
}
