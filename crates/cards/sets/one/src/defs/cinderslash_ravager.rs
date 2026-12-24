use crate::helpers::*;
use crate::ids::CINDERSLASH_RAVAGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cinderslash Ravager: This spell costs {1} less to cast for each permanent you control with oil counters on it.
// Vigilance
// When this creature enters, it deals 1 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDERSLASH_RAVAGER,
        "Cinderslash Ravager",
        "{4}{R}{G}",
        &["Phyrexian", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(ObjectFilter::permanent().you_control().with_counter(oil())),
        condition: None,
    })
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(opponents_creature()),
            amount: Amount::Fixed(1),
        })
        .with_text(
            "When this creature enters, it deals 1 damage to each creature your opponents control.",
        ),
    )
}
