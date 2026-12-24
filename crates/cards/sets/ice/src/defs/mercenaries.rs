use crate::helpers::ice_age::by_any_player;
use crate::helpers::*;
use crate::ids::MERCENARIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects, PlayerRef};

// Mercenaries: {3}: The next time this creature would deal damage to you this turn, prevent that damage. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERCENARIES,"Mercenaries","{3}{W}",&["Human","Mercenary"],3,3)
.with_ability(
// Rules 602.1b / 602.2a: "you" is the player who activates it.
by_any_player(Ability::activated(vec![mana("{3}")], vec![], DamageShield::to(DamageTo::Players(PlayerRef::Controller)).from(Objects::This).next_time().effect())).with_text("{3}: The next time this creature would deal damage to you this turn, prevent that damage. Any player may activate this ability."))
}
