use crate::ids::STAMINA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stamina: Enchant creature
// Enchanted creature has vigilance.
// Sacrifice this Aura: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(STAMINA, "Stamina", "{2}{G}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::regenerate(Objects::Attached),
            )
            .with_text("Sacrifice this Aura: Regenerate enchanted creature."),
        )
}
