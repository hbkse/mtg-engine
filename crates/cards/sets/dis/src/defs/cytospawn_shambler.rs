use crate::helpers::*;
use crate::ids::CYTOSPAWN_SHAMBLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cytospawn Shambler: Graft 6 (This creature enters with six +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {G}: Target creature with a +1/+1 counter on it gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYTOSPAWN_SHAMBLER,
        "Cytospawn Shambler",
        "{6}{G}",
        &["Elemental", "Mutant"],
        0,
        0,
    )
    .graft(6)
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text(
            "{G}: Target creature with a +1/+1 counter on it gains trample until end of turn.",
        ),
    )
}
