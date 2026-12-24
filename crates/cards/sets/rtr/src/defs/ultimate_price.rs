use crate::ids::ULTIMATE_PRICE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ultimate Price: Destroy target monocolored creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ULTIMATE_PRICE, "Ultimate Price", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().monocolored())],
        Effect::Destroy(Objects::Target(0)),
    )
}
