use crate::ids::SINSTRIKERS_WILL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sinstriker's Will: Enchant creature
// Enchanted creature has "{T}: This creature deals damage equal to its power to target attacking or blocking creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SINSTRIKERS_WILL,
        "Sinstriker's Will",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().attacking(),
                    ObjectFilter::creature().is_blocking(),
                ]))],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{T}: This creature deals damage equal to its power to target attacking or blocking creature."),
        ),
    }))
}
