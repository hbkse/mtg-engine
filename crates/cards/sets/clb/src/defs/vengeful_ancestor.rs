use crate::ids::VENGEFUL_ANCESTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeful Ancestor: Flying
// Whenever this creature enters or attacks, goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
// Whenever a goaded creature attacks, it deals 1 damage to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_ANCESTOR,
        "Vengeful Ancestor",
        "{2}{R}{R}",
        &["Spirit", "Dragon"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature()],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("Whenever this creature enters or attacks, goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().goaded(true)),
            vec![],
            // The attacking creature is the source of the damage.
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::ItsController,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a goaded creature attacks, it deals 1 damage to its controller."),
    )
}
