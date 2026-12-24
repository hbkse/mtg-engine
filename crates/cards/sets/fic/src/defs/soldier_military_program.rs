use crate::helpers::*;
use crate::ids::SOLDIER_MILITARY_PROGRAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// SOLDIER Military Program: At the beginning of combat on your turn, choose one. If you control a commander, you may choose both instead.
// • Create a 1/1 white Soldier creature token.
// • Put a +1/+1 counter on each of up to two Soldiers you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SOLDIER_MILITARY_PROGRAM,
        "SOLDIER Military Program",
        "{2}{W}",
    )
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            2,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("fic", token_ids::SOLDIER_1_1_WHITE), 1),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        // Rule 608.2d: chosen as it resolves, not targeted.
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::permanent().subtype("Soldier").you_control(),
                            count: Amount::Fixed(2),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        plus_one_counter_on(Objects::named("chosen")),
                    ]),
                ),
            ],
        )
        // Rule 700.2d: one, or both with a commander (anyone's, the ruling).
        .choosing_at_least(1)
        .choosing_amount(Amount::IfElse {
            condition: Box::new(you_control_one(ObjectFilter::permanent().commander())),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(1)),
        })
        .with_text("At the beginning of combat on your turn, choose one. If you control a commander, you may choose both instead.\n• Create a 1/1 white Soldier creature token.\n• Put a +1/+1 counter on each of up to two Soldiers you control."),
    )
}
