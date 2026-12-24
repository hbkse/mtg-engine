use crate::helpers::*;
use crate::ids::TETSUO_IMPERIAL_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tetsuo, Imperial Champion: Whenever Tetsuo attacks, if it's equipped, choose one —
// • Tetsuo deals damage equal to the greatest mana value among Equipment attached to it to any target.
// • You may cast an instant or sorcery spell from your hand with mana value less than or equal to the greatest mana value among Equipment attached to Tetsuo without paying its mana cost.
pub fn card() -> CardDefinition {
    // As it is, or as it last existed once it has left (608.2h).
    let greatest = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().subtype("Equipment").any_of(vec![
            ObjectFilter::permanent().attached_to_this(),
            ObjectFilter::permanent().was_attached_to_this(),
        ])),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::creature(
        TETSUO_IMPERIAL_CHAMPION,
        "Tetsuo, Imperial Champion",
        "{U}{B}{R}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_attacks(),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent()
                    .has_attached(ObjectFilter::permanent().subtype("Equipment")),
            }),
            vec![
                (
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: greatest(),
                    },
                ),
                (
                    vec![],
                    Effect::may_cast(
                        Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        true,
                    )
                    .casting_spells(
                        instant_or_sorcery_spell().max_mana_value_amount(greatest()),
                    ),
                ),
            ],
            false,
        )
        .with_text("Whenever Tetsuo attacks, if it's equipped, choose one —\n• Tetsuo deals damage equal to the greatest mana value among Equipment attached to it to any target.\n• You may cast an instant or sorcery spell from your hand with mana value less than or equal to the greatest mana value among Equipment attached to Tetsuo without paying its mana cost."),
    )
}
