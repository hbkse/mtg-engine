use crate::helpers::*;
use crate::ids::VOROSH_THE_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Vorosh, the Hunter: Flying
// Whenever Vorosh deals combat damage to a player, you may pay {2}{G}. If you do, put six +1/+1 counters on Vorosh.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOROSH_THE_HUNTER,
        "Vorosh, the Hunter",
        "{3}{B}{G}{U}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(6),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Vorosh deals combat damage to a player, you may pay {2}{G}. If you do, put six +1/+1 counters on Vorosh."),
    )
}
