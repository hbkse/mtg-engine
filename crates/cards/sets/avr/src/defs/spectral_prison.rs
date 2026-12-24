use crate::ids::SPECTRAL_PRISON;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Spectral Prison: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// When enchanted creature becomes the target of a spell, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRAL_PRISON,
        "Spectral Prison",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached())
                    .source(ObjectFilter::spell()),
            ),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When enchanted creature becomes the target of a spell, sacrifice this Aura."),
    )
}
