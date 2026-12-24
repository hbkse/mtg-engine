use crate::ids::HANCOCK_GHOULISH_MAYOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Hancock, Ghoulish Mayor: Each other creature you control that's a Zombie or Mutant gets +X/+X, where X is the number of counters on Hancock.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    let counters = Amount::Quantity {
        of: Objects::This,
        what: Quantity::TotalCounters,
    };
    CardDefinition::creature(
        HANCOCK_GHOULISH_MAYOR,
        "Hancock, Ghoulish Mayor",
        "{2}{B}",
        &["Zombie", "Mutant", "Advisor"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().you_control().other().any_of(vec![
            ObjectFilter::creature().subtype("Zombie"),
            ObjectFilter::creature().subtype("Mutant"),
        ]),
        power: counters.clone(),
        toughness: counters,
    }))
    .with_ability(Ability::undying())
}
