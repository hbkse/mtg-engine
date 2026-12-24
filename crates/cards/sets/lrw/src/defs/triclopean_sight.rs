use crate::ids::TRICLOPEAN_SIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Triclopean Sight: Flash
// Enchant creature
// When this Aura enters, untap enchanted creature.
// Enchanted creature gets +1/+1 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TRICLOPEAN_SIGHT,
        "Triclopean Sight",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Untap(Objects::Attached))
            .with_text("When this Aura enters, untap enchanted creature."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
