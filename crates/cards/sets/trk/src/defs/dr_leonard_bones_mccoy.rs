use crate::helpers::*;
use crate::ids::DR_LEONARD_BONES_MCCOY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dr. Leonard "Bones" McCoy: Flash
// When Dr. McCoy enters, choose one —
// • Return target non-Doctor permanent card from your graveyard to your hand.
// • Choose up to one other target creature. When it dies this turn, return that card to the battlefield under its owner's control with a +1/+1 counter on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DR_LEONARD_BONES_MCCOY,
        "Dr. Leonard \"Bones\" McCoy",
        "{1}{G}{G}",
        &["Human", "Doctor"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        permanent_card(FilterZone::Graveyard)
                            .you_own()
                            .not_subtype("Doctor"),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
                    // Rule 603.7b: a delayed trigger this turn; its Target(0) is the
                    // card the creature became. It returns it at the next end step.
                    Effect::delayed(
                        DelayedAt::LeavesBattlefield {
                            target: Objects::Target(0),
                            to_graveyard: true,
                            to_exile: false,
                            elsewhere: false,
                        },
                        at_next_end_step(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                            under: None,
                            attached_to: None,
                        }),
                    )
                    .this_turn(),
                ),
            ],
            false,
        )
        .with_text("When Dr. McCoy enters, choose one —\n• Return target non-Doctor permanent card from your graveyard to your hand.\n• Choose up to one other target creature. When it dies this turn, return that card to the battlefield under its owner's control with a +1/+1 counter on it at the beginning of the next end step."),
    )
}
