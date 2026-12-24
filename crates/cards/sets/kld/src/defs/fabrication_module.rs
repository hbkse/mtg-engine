use crate::helpers::*;
use crate::ids::FABRICATION_MODULE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Fabrication Module: Whenever you get one or more {E} (energy counters), put a +1/+1 counter on target creature you control.
// {4}, {T}: You get {E}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FABRICATION_MODULE, "Fabrication Module", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::gets_counters(Who::You, CounterKind::energy()),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Whenever you get one or more {E} (energy counters), put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("{4}, {T}: You get {E}."),
        )
}
