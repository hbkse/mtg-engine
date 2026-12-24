use crate::helpers::*;
use crate::ids::SIMIC_BASILISK;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Simic Basilisk: Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains "Whenever this creature deals combat damage to a creature, destroy that creature at end of combat."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIC_BASILISK,
        "Simic Basilisk",
        "{4}{G}{G}",
        &["Basilisk", "Mutant"],
        0,
        0,
    )
    .graft(3)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::attached_self(),
                        Some(true),
                        DamageRecipient::Creature,
                    ),
                    vec![],
                    Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
                )
                .with_text("Whenever this creature deals combat damage to a creature, destroy that creature at end of combat."),
            ),
        )
        .with_text("{1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains \"Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.\""),
    )
}
