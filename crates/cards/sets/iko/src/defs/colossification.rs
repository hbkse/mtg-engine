use crate::ids::COLOSSIFICATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Colossification: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature gets +20/+20.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COLOSSIFICATION,
        "Colossification",
        "{5}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(20),
        toughness: Amount::Fixed(20),
    }))
}
