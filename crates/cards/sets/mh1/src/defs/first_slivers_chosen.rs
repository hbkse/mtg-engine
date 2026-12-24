use crate::helpers::*;
use crate::ids::FIRST_SLIVERS_CHOSEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// First Sliver's Chosen: Sliver creatures you control have exalted. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRST_SLIVERS_CHOSEN,
        "First Sliver's Chosen",
        "{4}{W}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver"),
        ability: Box::new(Ability::exalted()),
    }))
}
