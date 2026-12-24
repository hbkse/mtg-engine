use crate::ids::BURNING_ANGER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning Anger: Enchant creature
// Enchanted creature has "{T}: This creature deals damage equal to its power to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BURNING_ANGER,
        "Burning Anger",
        "{4}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{T}: This creature deals damage equal to its power to any target."),
        ),
    }))
}
