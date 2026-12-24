use crate::helpers::*;
use crate::ids::BROADSIDE_BOMBARDIERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Broadside Bombardiers: Menace, haste
// Boast — Sacrifice another creature or artifact: This creature deals damage equal to 2 plus the sacrificed permanent's mana value to any target. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROADSIDE_BOMBARDIERS,
        "Broadside Bombardiers",
        "{2}{R}",
        &["Goblin", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Haste])
    .with_ability(
        Ability::boast(
            vec![Cost::SacrificeMatching(
                artifact_or_creature().you_control().other(),
            )],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Plus(
                    Box::new(Amount::Quantity {
                        // Rule 608.2h: as it last existed on the battlefield.
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::ManaValue,
                    }),
                    2,
                ),
            },
        )
        .with_text("Boast — Sacrifice another creature or artifact: This creature deals damage equal to 2 plus the sacrificed permanent's mana value to any target."),
    )
}
