use crate::helpers::*;
use crate::ids::MYOJIN_OF_ROARING_BLADES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Myojin of Roaring Blades: Myojin of Roaring Blades enters with an indestructible counter on it if you cast it from your hand.
// Remove an indestructible counter from Myojin of Roaring Blades: It deals 7 damage to each of up to three targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_ROARING_BLADES,
        "Myojin of Roaring Blades",
        "{5}{R}{R}{R}",
        &["Spirit"],
        7,
        4,
    )
    .legendary()
    // Rule 614.1c; an indestructible counter gives the keyword (122.1b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("indestructible"),
                count: 1,
            }],
            vec![TargetSpec::any_target().up_to(Amount::Fixed(3))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(7),
            },
        )
        .with_text("Remove an indestructible counter from Myojin of Roaring Blades: It deals 7 damage to each of up to three targets."),
    )
}
