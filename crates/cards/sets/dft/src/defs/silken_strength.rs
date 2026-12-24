use crate::helpers::*;
use crate::ids::SILKEN_STRENGTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Silken Strength: Flash
// Enchant creature or Vehicle
// When this Aura enters, untap enchanted permanent.
// Enchanted permanent gets +1/+2 and has reach.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SILKEN_STRENGTH,
        "Silken Strength",
        "{1}{G}",
        creature_or_vehicle(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Untap(Objects::Attached))
            .with_text("When this Aura enters, untap enchanted permanent."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
