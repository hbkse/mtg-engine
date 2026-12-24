use crate::helpers::ice_age::{doesnt_untap, snow_land};
use crate::helpers::*;
use crate::ids::BLIZZARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blizzard: Cast this spell only if you control a snow land.
// Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Creatures with flying don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLIZZARD, "Blizzard", "{G}{G}")
        .with_ability(Ability::CastOnly(you_control_one(snow_land())))
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(doesnt_untap(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ))
}
