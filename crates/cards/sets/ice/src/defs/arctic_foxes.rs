use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::ARCTIC_FOXES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Arctic Foxes: This creature can't be blocked by creatures with power 2 or greater as long as defending player controls a snow land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCTIC_FOXES, "Arctic Foxes", "{1}{W}", &["Fox"], 1, 1).with_ability(
        // Rule 509.1b: judged as blockers are declared.
        Ability::as_long_as(
            one_exists(snow_land().controlled_by(ControllerFilter::DefendingPlayer)),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(2)),
            },
        ),
    )
}
