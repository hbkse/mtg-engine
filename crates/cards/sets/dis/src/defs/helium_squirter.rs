use crate::helpers::*;
use crate::ids::HELIUM_SQUIRTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helium Squirter: Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {1}: Target creature with a +1/+1 counter on it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELIUM_SQUIRTER,
        "Helium Squirter",
        "{4}{U}",
        &["Beast", "Mutant"],
        0,
        0,
    )
    .graft(3)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text(
            "{1}: Target creature with a +1/+1 counter on it gains flying until end of turn.",
        ),
    )
}
