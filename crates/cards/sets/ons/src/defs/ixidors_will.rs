use crate::helpers::*;
use crate::ids::IXIDORS_WILL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ixidor's Will: Counter target spell unless its controller pays {2} for each Wizard on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IXIDORS_WILL, "Ixidor's Will", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        counter_unless_pays(ResolutionCost::ManaAmount {
            amount: Amount::Scaled(Box::new(number_of("Wizard")), 2),
        }),
    )
}
