use crate::helpers::*;
use crate::ids::VIGEAN_GRAFTMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vigean Graftmage: Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {1}{U}: Untap target creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGEAN_GRAFTMAGE,
        "Vigean Graftmage",
        "{2}{U}",
        &["Vedalken", "Wizard", "Mutant"],
        0,
        0,
    )
    .graft(2)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{1}{U}: Untap target creature with a +1/+1 counter on it."),
    )
}
