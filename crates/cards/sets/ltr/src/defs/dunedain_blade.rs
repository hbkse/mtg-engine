use crate::helpers::*;
use crate::ids::DUNEDAIN_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dúnedain Blade: Equipped creature gets +2/+1.
// Equip Human {1}
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DUNEDAIN_BLADE, "Dúnedain Blade", "{1}{W}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Human"),
        })
}
