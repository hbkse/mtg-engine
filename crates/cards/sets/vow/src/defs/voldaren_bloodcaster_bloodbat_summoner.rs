use crate::helpers::*;
use crate::ids::VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Voldaren Bloodcaster: Flying
// Whenever this creature or another nontoken creature you control dies, create a Blood token.
// Whenever you create a Blood token, if you control five or more Blood tokens, transform this creature.
// // Bloodbat Summoner: Flying
// At the beginning of combat on your turn, up to one target Blood token you control becomes a 2/2 black Bat creature with flying and haste in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER,
        "Voldaren Bloodcaster",
        "{1}{B}",
        &["Vampire", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                // "Nontoken" qualifies only the others.
                ObjectFilter::attached_self(),
                creatures_you_control().token(false).other(),
            ])),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("Whenever this creature or another nontoken creature you control dies, create a Blood token."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(
                ObjectFilter::permanent()
                    .token(true)
                    .subtype("Blood")
                    .you_own(),
            ),
            control_at_least(
                ObjectFilter::permanent().token(true).subtype("Blood"),
                5,
            ),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Whenever you create a Blood token, if you control five or more Blood tokens, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            VOLDAREN_BLOODCASTER_BLOODBAT_SUMMONER,
            "Bloodbat Summoner",
            "",
            &["Vampire", "Wizard"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(blood_tokens_you_control()).optional()],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(
                        mtg_engine_core::effect::CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: strings(&["Bat"]),
                            set_colors: Some(vec![Color::Black]),
                            set_base_pt: Some((2, 2)),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Flying),
                                Ability::Keyword(Keyword::Haste),
                            ],
                            ..Default::default()
                        },
                    ),
                    until_end_of_turn: false,
                },
            )
            .with_text("At the beginning of combat on your turn, up to one target Blood token you control becomes a 2/2 black Bat creature with flying and haste in addition to its other types."),
        ),
    )
}
