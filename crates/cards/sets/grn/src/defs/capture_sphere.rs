use crate::ids::CAPTURE_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Capture Sphere: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPTURE_SPHERE,
        "Capture Sphere",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
