use crate::helpers::*;
use crate::ids::FIREBLADE_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fireblade Charger: As long as this creature is equipped, it has haste.
// When this creature dies, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBLADE_CHARGER,
        "Fireblade Charger",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().equipped(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    .with_ability(
        // Its power as it last existed (rule 608.2h).
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: mtg_engine_core::effect::Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, it deals damage equal to its power to any target."),
    )
}
