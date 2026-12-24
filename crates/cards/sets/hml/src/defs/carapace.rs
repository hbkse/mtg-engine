use crate::ids::CARAPACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Carapace: Enchant creature
// Enchanted creature gets +0/+2.
// Sacrifice this Aura: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CARAPACE, "Carapace", "{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(
            // The sacrificed Aura's last known attachment (rule 608.2h).
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::regenerate(Objects::Attached),
            )
            .with_text("Sacrifice this Aura: Regenerate enchanted creature."),
        )
}
