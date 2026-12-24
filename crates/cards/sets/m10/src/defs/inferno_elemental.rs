use crate::ids::INFERNO_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, That};
use mtg_engine_core::target::ObjectFilter;

// Inferno Elemental: Whenever this creature blocks or becomes blocked by a
// creature, this creature deals 3 damage to that creature. Rules 509.3b /
// 509.3d: once for each creature it blocks or is blocked by.
pub fn card() -> CardDefinition {
    let text = "Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to that creature.";
    let burn = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::That(That::Triggering),
        amount: Amount::Fixed(3),
    };
    CardDefinition::creature(
        INFERNO_ELEMENTAL,
        "Inferno Elemental",
        "{4}{R}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            burn(),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            burn(),
        )
        .with_text(text),
    )
}
