use crate::helpers::*;
use crate::ids::BILL_FERNY_BREE_SWINDLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bill Ferny, Bree Swindler: Whenever Bill Ferny becomes blocked, choose one —
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// • Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILL_FERNY_BREE_SWINDLER,
        "Bill Ferny, Bree Swindler",
        "{1}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
                ),
                (
                    vec![
                        TargetSpec::opponent(),
                        TargetSpec::object(
                            ObjectFilter::permanent().subtype("Horse").you_control(),
                        ),
                    ],
                    Effect::seq(vec![
                        Effect::GainControl {
                            what: Objects::Target(1),
                            player: PlayerRef::Target(0),
                            until_end_of_turn: false,
                        },
                        // "If they do": control actually changed (613.1b).
                        Effect::when(
                            Condition::Happened {
                                event: EventFilter::gains_control(Who::Opponent, Who::You),
                                window: Window::ThisResolution,
                            },
                            Effect::seq(vec![
                                Effect::RemoveFromCombat(Objects::This),
                                Effect::create_tokens(token("ltr", token_ids::TREASURE), 3),
                            ]),
                        ),
                    ]),
                ),
            ],
            false,
        )
        .with_text("Whenever Bill Ferny becomes blocked, choose one —\n• Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")\n• Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure tokens."),
    )
}
