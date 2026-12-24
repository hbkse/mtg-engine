use crate::helpers::*;
use crate::ids::PUPPET_MASTER_STRING_PULLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Puppet Master, String Puller: Whenever you attack, goad target creature an opponent controls. It can't block this turn. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
// Whenever one or more goaded creatures deal combat damage to one of your opponents, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUPPET_MASTER_STRING_PULLER,
        "Puppet Master, String Puller",
        "{2}{R}",
        &["Human", "Artificer", "Villain"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::goad(Objects::Target(0)),
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            ]),
        )
        .with_text("Whenever you attack, goad target creature an opponent controls. It can't block this turn."),
    )
    .with_ability(
        Ability::triggered(
            // Goaded by anyone, whoever controls them.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::creature().goaded(true))
                    .by(Who::Opponent)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more goaded creatures deal combat damage to one of your opponents, create a Treasure token."),
    )
}
