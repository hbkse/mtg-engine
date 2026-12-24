use crate::helpers::*;
use crate::ids::PENNON_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Pennon Blade: Equipped creature gets +1/+1 for each creature you control.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PENNON_BLADE, "Pennon Blade", "{3}", "{4}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        }),
    )
}
