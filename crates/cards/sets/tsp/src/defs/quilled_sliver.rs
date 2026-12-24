use crate::ids::QUILLED_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quilled Sliver: All Slivers have "{T}: This permanent deals 1 damage to target attacking or blocking creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILLED_SLIVER,
        "Quilled Sliver",
        "{1}{W}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "{T}: This permanent deals 1 damage to target attacking or blocking creature.",
            ),
        ),
    }))
}
