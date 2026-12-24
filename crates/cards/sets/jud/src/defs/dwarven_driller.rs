use crate::helpers::*;
use crate::ids::DWARVEN_DRILLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Dwarven Driller: {T}: Destroy target land unless its controller has this creature deal 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_DRILLER, "Dwarven Driller", "{3}{R}", &["Dwarf"], 2, 2)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![target_land()], unless_damaged(PlayerRef::ControllerOfTarget(0), 2, Effect::Destroy(Objects::Target(0)))).with_text("{T}: Destroy target land unless its controller has this creature deal 2 damage to them."))
}
