use crate::helpers::*;
use crate::ids::INFERNAL_PHANTOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Infernal Phantom: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +2/+0 until end of turn.
// When this creature dies, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFERNAL_PHANTOM, "Infernal Phantom", "{3}{R}", &["Spirit"], 2, 3)
        .with_ability(
            Ability::triggered(eerie(), vec![], Effect::pump_self(2, 0))
                .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +2/+0 until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::any_target()],
                // Rule 608.2h: its power as it last existed.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("When this creature dies, it deals damage equal to its power to any target."),
        )
}
