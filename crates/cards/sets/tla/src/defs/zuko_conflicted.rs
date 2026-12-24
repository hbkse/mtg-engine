use crate::helpers::*;
use crate::ids::ZUKO_CONFLICTED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Zuko, Conflicted: At the beginning of your first main phase, choose one that hasn't been chosen and you lose 2 life —
// • Draw a card.
// • Put a +1/+1 counter on Zuko.
// • Add {R}.
// • Exile Zuko, then return him to the battlefield under an opponent's control.
pub fn card() -> CardDefinition {
    let mode = |effect: Effect| {
        (
            vec![],
            Effect::seq(vec![effect, lose(2, PlayerRef::Controller)]),
        )
    };
    CardDefinition::creature(
        ZUKO_CONFLICTED,
        "Zuko, Conflicted",
        "{B}{R}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one; rule
        // 700.2: a mode once chosen for this object can't be chosen again.
        Ability::triggered_modal(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            None,
            vec![
                mode(Effect::draw(1)),
                mode(Effect::plus_one_counters_on_self(1)),
                mode(Effect::add_mana(ManaType::Red)),
                mode(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::EachOpponent),
                        attached_to: None,
                    },
                ])),
            ],
            true,
        )
        .with_text("At the beginning of your first main phase, choose one that hasn't been chosen and you lose 2 life —\n• Draw a card.\n• Put a +1/+1 counter on Zuko.\n• Add {R}.\n• Exile Zuko, then return him to the battlefield under an opponent's control."),
    )
}
