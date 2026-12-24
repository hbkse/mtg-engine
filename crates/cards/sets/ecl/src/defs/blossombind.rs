use crate::ids::BLOSSOMBIND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blossombind: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature can't become untapped and can't have counters put on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLOSSOMBIND,
        "Blossombind",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBecomeUntapped,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_have_counters(
        ObjectFilter::attached(),
        None,
    )))
}
