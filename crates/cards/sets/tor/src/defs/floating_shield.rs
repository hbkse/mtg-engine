use crate::helpers::*;
use crate::ids::FLOATING_SHIELD;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Floating Shield: Enchant creature
// As this Aura enters, choose a color.
// Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
// Sacrifice this Aura: Target creature gains protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    let chosen = || ObjectFilter::in_zone(FilterZone::Any).chosen_color();
    CardDefinition::aura(FLOATING_SHIELD, "Floating Shield", "{2}{W}", ObjectFilter::creature())
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rule 702.16n: only this Aura stays attached despite it.
    .with_ability(attached_has(Ability::ProtectionKeepingAuras { from: chosen(), keeps: ObjectFilter::attached_self() }))
    .with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::creature()], Effect::gain_ability(Objects::Target(0), Ability::ProtectionFrom(chosen()))).with_text("Sacrifice this Aura: Target creature gains protection from the chosen color until end of turn."))
}
