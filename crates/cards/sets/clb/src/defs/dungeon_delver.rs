use crate::helpers::*;
use crate::ids::DUNGEON_DELVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dungeon Delver: Commander creatures you own have "Room abilities of dungeons you own trigger an additional time."
pub fn card() -> CardDefinition {
    // Rules 603.2d / 309.4c: a dungeon's triggered abilities are its room
    // abilities.
    background(DUNGEON_DELVER, "Dungeon Delver", "{1}{U}").with_ability(commander_creatures_have(
        Ability::Static(StaticAbility::triggers_additional_time(
            ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Dungeon)
                .you_own(),
        )),
    ))
}
