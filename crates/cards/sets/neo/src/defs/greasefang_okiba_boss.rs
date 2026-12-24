use crate::helpers::*;
use crate::ids::GREASEFANG_OKIBA_BOSS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Greasefang, Okiba Boss: At the beginning of combat on your turn, return target Vehicle card from your graveyard to the battlefield. It gains haste. Return it to its owner's hand at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREASEFANG_OKIBA_BOSS,
        "Greasefang, Okiba Boss",
        "{1}{W}{B}",
        &["Rat", "Pilot"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().subtype("Vehicle").you_control(),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }.named("entered"),
                // No duration: it has haste for as long as it stays (611.2a).
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                // Rule 603.7c: the returned card is fixed when the delayed
                // ability is created ("entered").
                Effect::Delayed {
                    at: DelayedAt::NextEndStepOf(PlayerRef::Controller),
                    effect: Box::new(Effect::ReturnToHand(Objects::named("entered"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, return target Vehicle card from your graveyard to the battlefield. It gains haste. Return it to its owner's hand at the beginning of your next end step."),
    )
}
