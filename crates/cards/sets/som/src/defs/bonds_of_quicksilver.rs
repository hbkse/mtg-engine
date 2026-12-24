use crate::ids::BONDS_OF_QUICKSILVER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonds of Quicksilver: Flash
// Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BONDS_OF_QUICKSILVER,
        "Bonds of Quicksilver",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
