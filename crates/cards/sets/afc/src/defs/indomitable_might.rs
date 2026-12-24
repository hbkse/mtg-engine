use crate::ids::INDOMITABLE_MIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Indomitable Might: Flash
// Enchant creature
// Enchanted creature gets +3/+3.
// Enchanted creature's controller may have it assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INDOMITABLE_MIGHT,
        "Indomitable Might",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    // Rule 510.1c: an exception, chosen by the creature's controller.
    .with_ability(Ability::Static(StaticAbility::as_though_unblocked(
        ObjectFilter::attached(),
    )))
}
