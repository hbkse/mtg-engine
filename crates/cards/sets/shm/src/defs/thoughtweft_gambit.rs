use crate::helpers::*;
use crate::ids::THOUGHTWEFT_GAMBIT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thoughtweft Gambit: Tap all creatures your opponents control and untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHTWEFT_GAMBIT, "Thoughtweft Gambit", "{4}{W/U}{W/U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().opponent_controls(),
            )),
            Effect::Untap(Objects::Matching(creatures_you_control())),
        ]),
    )
}
