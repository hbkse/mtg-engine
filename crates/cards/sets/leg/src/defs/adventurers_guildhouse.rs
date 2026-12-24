use crate::helpers::*;
use crate::ids::ADVENTURERS_GUILDHOUSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Adventurers' Guildhouse: Green legendary creatures you control have "bands with other legendary creatures." (Any legendary creatures can attack in a band as long as at least one has "bands with other legendary creatures." Bands are blocked as a group. If at least two legendary creatures you control, one of which has "bands with other legendary creatures," are blocking or being blocked by the same creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ADVENTURERS_GUILDHOUSE, "Adventurers' Guildhouse").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control()
                .supertype(Supertype::Legendary)
                .color(Color::Green),
            ability: Box::new(Ability::bands_with_other(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            )),
        }),
    )
}
