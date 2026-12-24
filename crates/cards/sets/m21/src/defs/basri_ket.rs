use crate::helpers::*;
use crate::ids::BASRI_KET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Basri Ket: +1: Put a +1/+1 counter on up to one target creature. It gains indestructible until end of turn.
// −2: Whenever one or more nontoken creatures attack this turn, create that many 1/1 white Soldier creature tokens that are tapped and attacking.
// −6: You get an emblem with "At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control."
pub fn card() -> CardDefinition {
    let nontoken_creature = || ObjectFilter::creature().token(false);
    CardDefinition::planeswalker(BASRI_KET, "Basri Ket", "{1}{W}{W}", "Basri", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            )
            .with_text("+1: Put a +1/+1 counter on up to one target creature. It gains indestructible until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                // Rule 603.7b: a delayed trigger for the rest of the turn;
                // "that many" is the nontoken attackers just declared.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attack_with(
                        Who::Any,
                        nontoken_creature(),
                        1,
                    ))),
                    Effect::seq(vec![
                        Effect::CreateTokens {
                            player: PlayerRef::Controller,
                            token: Box::new(token("m21", token_ids::SOLDIER_1_1_WHITE)),
                            count: Amount::CountEvents {
                                event: EventFilter::new(EventKind::Attacked)
                                    .object(nontoken_creature()),
                                window: Window::ThisStep,
                            },
                            tapped: true,
                            counters: vec![],
                            attached_to: None,
                        }.named("created"),
                        // Rule 508.4: attacking, never declared as attackers.
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]),
                ),
            )
            .with_text("−2: Whenever one or more nontoken creatures attack this turn, create that many 1/1 white Soldier creature tokens that are tapped and attacking."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                        vec![],
                        Effect::seq(vec![
                            Effect::create_tokens(token("m21", token_ids::SOLDIER_1_1_WHITE), 1),
                            plus_one_counter_on(Objects::Matching(creatures_you_control())),
                        ]),
                    )
                    .with_text("At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control.")],
                },
            )
            .with_text("−6: You get an emblem with \"At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control.\""),
        )
}
