use crate::helpers::*;
use crate::ids::DREAMDRINKER_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Dreamdrinker Vampire: Lifelink
// {1}{B}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever one or more +1/+1 counters are put on this creature, it gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAMDRINKER_VAMPIRE, "Dreamdrinker Vampire", "{1}{B}", &["Vampire"], 2, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::adapt(1))
                .with_text("{1}{B}: Adapt 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, it gains menace until end of turn."),
        )
}
