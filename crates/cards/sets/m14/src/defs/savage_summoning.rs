use crate::ids::SAVAGE_SUMMONING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Savage Summoning: This spell can't be countered. The next creature spell
// you cast this turn can be cast as though it had flash. That spell can't be
// countered. That creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let creature = || ObjectFilter::spell().with_type(CardType::Creature);
    // Rule 611.2f: each effect applies to the next creature spell.
    let next = |ability: StaticAbility| Effect::NextSpellThisTurn {
        spells: creature(),
        ability: Box::new(Ability::Static(ability)),
    };
    CardDefinition::instant(SAVAGE_SUMMONING, "Savage Summoning", "{G}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                next(StaticAbility::CastAsThoughFlash { spells: creature() }),
                next(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().this(),
                )),
                next(StaticAbility::EntersWithCounters {
                    filter: ObjectFilter::attached_self(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    condition: None,
                }),
            ]),
        )
}
