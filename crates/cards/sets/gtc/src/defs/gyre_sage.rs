use crate::helpers::*;
use crate::ids::GYRE_SAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Gyre Sage: Evolve
// {T}: Add {G} for each +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GYRE_SAGE, "Gyre Sage", "{1}{G}", &["Elf", "Druid"], 1, 2)
        .with_ability(Ability::evolve())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Green],
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            }),
        ))
}
