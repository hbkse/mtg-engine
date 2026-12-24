use crate::ids::FLOWSTONE_INFUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flowstone Infusion: Target creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLOWSTONE_INFUSION, "Flowstone Infusion", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, -2))
}
