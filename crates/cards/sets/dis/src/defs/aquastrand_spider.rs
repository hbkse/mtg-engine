use crate::helpers::*;
use crate::ids::AQUASTRAND_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aquastrand Spider: Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {G}: Target creature with a +1/+1 counter on it gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AQUASTRAND_SPIDER,
        "Aquastrand Spider",
        "{1}{G}",
        &["Spider", "Mutant"],
        0,
        0,
    )
    .graft(2)
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        )
        .with_text("{G}: Target creature with a +1/+1 counter on it gains reach until end of turn. (It can block creatures with flying.)"),
    )
}
