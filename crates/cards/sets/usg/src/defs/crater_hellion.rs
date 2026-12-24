use crate::ids::CRATER_HELLION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crater Hellion: Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, it deals 4 damage to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRATER_HELLION,
        "Crater Hellion",
        "{4}{R}{R}",
        &["Hellion", "Beast"],
        6,
        6,
    )
    .with_ability(Ability::echo("{4}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().other()),
                amount: Amount::Fixed(4),
            },
        )
        .with_text("When this creature enters, it deals 4 damage to each other creature."),
    )
}
