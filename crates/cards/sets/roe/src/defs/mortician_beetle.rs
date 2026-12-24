use crate::helpers::*;
use crate::ids::MORTICIAN_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Mortician Beetle: Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORTICIAN_BEETLE, "Mortician Beetle", "{B}", &["Insect"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::creature()),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
            },
        )
        .with_text("Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature."),
    )
}
