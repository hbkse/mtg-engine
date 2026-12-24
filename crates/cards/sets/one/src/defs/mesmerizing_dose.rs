use crate::ids::MESMERIZING_DOSE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mesmerizing Dose: Enchant creature
// When this Aura enters, tap enchanted creature, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MESMERIZING_DOSE,
        "Mesmerizing Dose",
        "{1}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::Proliferate,
        ]))
        .with_text("When this Aura enters, tap enchanted creature, then proliferate."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
