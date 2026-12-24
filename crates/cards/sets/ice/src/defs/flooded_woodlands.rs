use crate::helpers::ice_age::attacking_costs_a_land;
use crate::ids::FLOODED_WOODLANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Flooded Woodlands: Green creatures can't attack unless their controller sacrifices a land of their choice for each green creature they control that's attacking. (This cost is paid as attackers are declared.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLOODED_WOODLANDS, "Flooded Woodlands", "{2}{U}{B}").with_ability(
        Ability::Static(attacking_costs_a_land(
            ObjectFilter::creature().color(Color::Green),
        )),
    )
}
