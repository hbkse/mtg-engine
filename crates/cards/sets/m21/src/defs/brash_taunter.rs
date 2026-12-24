use crate::helpers::*;
use crate::ids::BRASH_TAUNTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brash Taunter: Indestructible
// Whenever this creature is dealt damage, it deals that much damage to target opponent.
// {2}{R}, {T}: This creature fights another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRASH_TAUNTER, "Brash Taunter", "{4}{R}", &["Goblin"], 1, 1)
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            // "it", as it last existed if it has left.
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![TargetSpec::opponent()],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text(
                "Whenever this creature is dealt damage, it deals that much damage to target opponent.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap],
                vec![TargetSpec::creature().other()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("{2}{R}, {T}: This creature fights another target creature."),
        )
}
