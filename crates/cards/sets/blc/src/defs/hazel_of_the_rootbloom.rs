use crate::helpers::*;
use crate::ids::HAZEL_OF_THE_ROOTBLOOM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hazel of the Rootbloom: {T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors.
// At the beginning of your end step, create a token that's a copy of target token you control. If that token is a Squirrel, instead create two tokens that are copies of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZEL_OF_THE_ROOTBLOOM,
        "Hazel of the Rootbloom",
        "{2}{B}{G}",
        &["Squirrel", "Druid"],
        3,
        5,
    )
    .legendary()
    // Rules 107.3a / 605.3b / 106.1a: X is announced as the mana ability is
    // activated, then the color of each mana is chosen.
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::PayLife(2),
            Cost::TapXMatching(
                ObjectFilter::permanent()
                    .token(true)
                    .you_control()
                    .tapped(false),
            ),
        ],
        Effect::produce(ManaProduce::any_combination(Amount::X)),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().token(true).you_control(),
            )],
            Effect::CreateTokenCopies {
                of: Objects::Target(0),
                count: Amount::IfElse {
                    condition: Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().subtype("Squirrel"),
                    }),
                    then: Box::new(Amount::Fixed(2)),
                    otherwise: Box::new(Amount::Fixed(1)),
                },
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
 attached_to: None,
},
        )
        .with_text("At the beginning of your end step, create a token that's a copy of target token you control. If that token is a Squirrel, instead create two tokens that are copies of it."),
    )
}
