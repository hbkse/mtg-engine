use crate::helpers::*;
use crate::ids::ANGUISHED_UNMAKING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anguished Unmaking: Exile target nonland permanent. You lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGUISHED_UNMAKING, "Anguished Unmaking", "{1}{W}{B}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            lose(3, PlayerRef::Controller),
        ]),
    )
}
