use crate::helpers::*;
use crate::ids::ARMED_RESPONSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Armed Response: Armed Response deals damage to target attacking creature equal to the number of Equipment you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARMED_RESPONSE, "Armed Response", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(equipment().you_control()),
        },
    )
}
