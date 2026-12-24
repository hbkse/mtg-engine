use crate::helpers::*;
use crate::ids::HEARTSEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Heartseeker: Equipped creature gets +2/+1 and has "{T}, Unattach Heartseeker: Destroy target creature."
// Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEARTSEEKER, "Heartseeker", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{5}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::activated(
                tap_and_unattach(),
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}, Unattach Heartseeker: Destroy target creature."),
        ))
}
