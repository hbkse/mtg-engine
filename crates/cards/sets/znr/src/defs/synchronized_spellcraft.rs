use crate::helpers::*;
use crate::ids::SYNCHRONIZED_SPELLCRAFT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Synchronized Spellcraft: Synchronized Spellcraft deals 4 damage to target creature and X damage to that creature's controller, where X is the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYNCHRONIZED_SPELLCRAFT, "Synchronized Spellcraft", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        // Rules 120.3 / 608.2h: both at once, the controller read before
        // the damage.
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    party_size(),
                ),
            ],
        ),
    )
}
