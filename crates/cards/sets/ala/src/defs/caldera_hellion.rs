use crate::ids::CALDERA_HELLION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Caldera Hellion: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// When this creature enters, it deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALDERA_HELLION,
        "Caldera Hellion",
        "{3}{R}{R}",
        &["Hellion"],
        3,
        3,
    )
    .with_ability(Ability::devour(1))
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        })
        .with_text("When this creature enters, it deals 3 damage to each creature."),
    )
}
