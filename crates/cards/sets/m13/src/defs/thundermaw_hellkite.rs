use crate::ids::THUNDERMAW_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thundermaw Hellkite: Flying. Haste.
// When this creature enters, it deals 1 damage to each creature with flying your opponents control. Tap those creatures.
pub fn card() -> CardDefinition {
    let fliers = || {
        ObjectFilter::creature()
            .with_keyword(Flying)
            .opponent_controls()
    };
    CardDefinition::creature(
        THUNDERMAW_HELLKITE,
        "Thundermaw Hellkite",
        "{3}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(fliers()),
                amount: Amount::Fixed(1),
            },
            // "Those creatures": the same set, whether or not the damage was
            // prevented (nothing between the two instructions changes it).
            Effect::Tap(Objects::Matching(fliers())),
        ]))
        .with_text("When this creature enters, it deals 1 damage to each creature with flying your opponents control. Tap those creatures."),
    )
}
