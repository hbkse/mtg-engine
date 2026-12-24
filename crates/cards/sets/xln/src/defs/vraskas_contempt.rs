use crate::helpers::*;
use crate::ids::VRASKAS_CONTEMPT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vraska's Contempt: Exile target creature or planeswalker. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VRASKAS_CONTEMPT, "Vraska's Contempt", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
