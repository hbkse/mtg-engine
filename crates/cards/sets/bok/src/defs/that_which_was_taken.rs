use crate::helpers::*;
use crate::ids::THAT_WHICH_WAS_TAKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// That Which Was Taken: {4}, {T}: Put a divinity counter on target permanent other than That Which Was Taken.
// Each permanent with a divinity counter on it has indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THAT_WHICH_WAS_TAKEN, "That Which Was Taken", "{5}")
.legendary()
.with_ability(Ability::activated(vec![mana("{4}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().other())], put_counters(Objects::Target(0), named("divinity"), 1)).with_text("{4}, {T}: Put a divinity counter on target permanent other than That Which Was Taken."))
.with_ability(Ability::grant(ObjectFilter::permanent().with(Predicate::Counter(named("divinity"))), Keyword::Indestructible))
}
