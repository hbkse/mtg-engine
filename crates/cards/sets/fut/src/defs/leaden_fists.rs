use crate::ids::LEADEN_FISTS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leaden Fists: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +3/+3 and doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LEADEN_FISTS,
        "Leaden Fists",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
