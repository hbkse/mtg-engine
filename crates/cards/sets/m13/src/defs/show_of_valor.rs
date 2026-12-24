use crate::ids::SHOW_OF_VALOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Show of Valor: Target creature gets +2/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOW_OF_VALOR, "Show of Valor", "{1}{W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 4))
}
