use crate::ids::GRACEFUL_CAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Graceful Cat: Whenever this creature attacks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRACEFUL_CAT, "Graceful Cat", "{2}{W}", &["Cat"], 2, 2).with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(1, 1))
            .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn."),
    )
}
