use crate::ids::WIDESPREAD_BRUTALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Widespread Brutality: Amass Zombies 2, then the Army you amassed deals damage equal to its power to each non-Army creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WIDESPREAD_BRUTALITY, "Widespread Brutality", "{1}{B}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::amass_you("Zombie", 2).named("army"),
            // Rule 701.47c: the Army chosen is the one that was amassed.
            Effect::DealDamage {
                from: Objects::named("army"),
                to: DamageTo::Each(ObjectFilter::creature().not_subtype("Army")),
                amount: Amount::Quantity {
                    of: Objects::DamageSource,
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
