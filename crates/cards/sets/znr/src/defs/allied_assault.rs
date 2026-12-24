use crate::helpers::*;
use crate::ids::ALLIED_ASSAULT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Allied Assault: Up to two target creatures each get +X/+X until end of turn, where X is the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALLIED_ASSAULT, "Allied Assault", "{2}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::Pump {
            what: Objects::EachTarget,
            power: party_size(),
            toughness: party_size(),
        },
    )
}
