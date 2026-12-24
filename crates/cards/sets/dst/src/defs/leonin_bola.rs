use crate::helpers::*;
use crate::ids::LEONIN_BOLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Leonin Bola: Equipped creature has "{T}, Unattach Leonin Bola: Tap target creature."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEONIN_BOLA, "Leonin Bola", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::activated(
                tap_and_unattach(),
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{T}, Unattach Leonin Bola: Tap target creature."),
        ))
}
