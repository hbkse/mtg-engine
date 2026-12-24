use crate::ids::SZADEK_LORD_OF_SECRETS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Szadek, Lord of Secrets: Flying
// If Szadek would deal combat damage to a player, instead put that many +1/+1 counters on Szadek and that player mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SZADEK_LORD_OF_SECRETS,
        "Szadek, Lord of Secrets",
        "{3}{U}{U}{B}{B}",
        &["Vampire"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::attached_self(),
            opponents_only: false,
            combat: Some(true),
            to: None,
            to_player: Some(Who::Any),
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::EventAmount,
            },
        ]))),
    }))
}
