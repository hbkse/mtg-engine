use crate::helpers::*;
use crate::ids::OLIVIA_VOLDAREN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Olivia Voldaren: Flying
// {1}{R}: Olivia Voldaren deals 1 damage to another target creature. That creature becomes a Vampire in addition to its other types. Put a +1/+1 counter on Olivia Voldaren.
// {3}{B}{B}: Gain control of target Vampire for as long as you control Olivia Voldaren.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLIVIA_VOLDAREN, "Olivia Voldaren", "{2}{B}{R}", &["Vampire"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::seq(vec![
                    Effect::damage(1, 0),
                    // Rule 205.1b: a Vampire in addition to its other types;
                    // no duration.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Vampire".to_string()],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    plus_one(Objects::This, 1),
                ]),
            )
            .with_text("{1}{R}: Olivia Voldaren deals 1 damage to another target creature. That creature becomes a Vampire in addition to its other types. Put a +1/+1 counter on Olivia Voldaren."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}{B}")],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Vampire"))],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("{3}{B}{B}: Gain control of target Vampire for as long as you control Olivia Voldaren."),
        )
}
