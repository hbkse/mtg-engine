use crate::ids::FISTS_OF_THE_ANVIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fists of the Anvil: Target creature gets +4/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FISTS_OF_THE_ANVIL, "Fists of the Anvil", "{1}{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 0))
}
