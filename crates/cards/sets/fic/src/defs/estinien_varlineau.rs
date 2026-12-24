use crate::helpers::*;
use crate::ids::ESTINIEN_VARLINEAU;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Estinien Varlineau: Whenever you cast a noncreature spell, put a +1/+1 counter on Estinien Varlineau. It gains flying until end of turn.
// At the beginning of your second main phase, you draw X cards and lose X life, where X is the number of your opponents who were dealt combat damage by Estinien Varlineau or a Dragon this turn.
pub fn card() -> CardDefinition {
    // "The number of your opponents who were dealt combat damage by
    // [this] or a Dragon this turn".
    let struck = || Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::Happened {
            event: EventFilter::player_dealt_damage(Who::Any, Some(true))
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                .source(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().subtype("Dragon"),
                ])),
            window: Window::ThisTurn,
        }),
    };
    CardDefinition::creature(ESTINIEN_VARLINEAU, "Estinien Varlineau", "{2}{W}{B}", &["Elf", "Warrior"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on Estinien Varlineau. It gains flying until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 505.1a: the first postcombat main phase is the second
                // main phase, a later one isn't.
                Trigger::On(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::PostcombatMain))
                        .by(Who::You)
                        .with(EventPredicate::Nth(1)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: struck(),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: struck(),
                    },
                ]),
            )
            .with_text("At the beginning of your second main phase, you draw X cards and lose X life, where X is the number of your opponents who were dealt combat damage by Estinien Varlineau or a Dragon this turn."),
        )
}
