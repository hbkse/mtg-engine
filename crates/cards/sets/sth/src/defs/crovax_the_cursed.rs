use crate::helpers::*;
use crate::ids::CROVAX_THE_CURSED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Crovax the Cursed: Crovax enters with four +1/+1 counters on it.
// At the beginning of your upkeep, you may sacrifice a creature. If you do, put a +1/+1 counter on Crovax. If you don't, remove a +1/+1 counter from Crovax.
// {B}: Crovax gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROVAX_THE_CURSED,
        "Crovax the Cursed",
        "{2}{B}{B}",
        &["Vampire", "Noble"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature(),
                },
                then: Some(Box::new(Effect::plus_one_counters_on_self(1))),
                otherwise: Some(Box::new(Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                })),
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice a creature. If you do, put a +1/+1 counter on Crovax. If you don't, remove a +1/+1 counter from Crovax."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{B}: Crovax gains flying until end of turn."),
    )
}
