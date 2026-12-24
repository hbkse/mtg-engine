use crate::helpers::*;
use crate::ids::STREFAN_MAURER_PROGENITOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::FilterZone;

// Strefan, Maurer Progenitor: Flying
// At the beginning of your end step, create a Blood token for each player who lost life this turn.
// Whenever Strefan attacks, you may sacrifice two Blood tokens. If you do, you may put a Vampire card from your hand onto the battlefield tapped and attacking. It gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREFAN_MAURER_PROGENITOR,
        "Strefan, Maurer Progenitor",
        "{2}{B}{R}",
        &["Vampire", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            create_blood(Amount::CountPlayers {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::LifeLost)
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisTurn,
                }),
            }),
        )
        .with_text("At the beginning of your end step, create a Blood token for each player who lost life this turn."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::SacrificeSeveral {
                filter: blood_tokens_you_control(),
                count: 2,
            },
            then: Some(Box::new(Effect::seq(vec![
                // "You may": choosing none puts nothing onto the battlefield.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: permanent_card(FilterZone::Hand)
                        .you_own()
                        .subtype("Vampire"),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                // Rule 508.4: it enters attacking, never declared as an attacker.
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                Effect::gain_keyword(Objects::named("entered"), Keyword::Indestructible),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever Strefan attacks, you may sacrifice two Blood tokens. If you do, you may put a Vampire card from your hand onto the battlefield tapped and attacking. It gains indestructible until end of turn."),
    )
}
