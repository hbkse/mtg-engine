use crate::ids::BATTLEWISE_VALOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Battlewise Valor: Target creature gets +2/+2 until end of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLEWISE_VALOR, "Battlewise Valor", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::scry(1)]),
    )
}
