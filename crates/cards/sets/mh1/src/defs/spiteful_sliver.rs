use crate::helpers::*;
use crate::ids::SPITEFUL_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiteful Sliver: Sliver creatures you control have "Whenever this creature is dealt damage, it deals that much damage to target player or planeswalker."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEFUL_SLIVER,
        "Spiteful Sliver",
        "{2}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature is dealt damage, it deals that much damage to target player or planeswalker."),
        ),
    }))
}
