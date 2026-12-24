use crate::ids::CORONATION_OF_CHAOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Coronation of Chaos: Up to three target creatures can't block this turn. Goad them. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORONATION_OF_CHAOS, "Coronation of Chaos", "{2}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            Effect::goad(Objects::EachTarget),
        ]),
    )
}
