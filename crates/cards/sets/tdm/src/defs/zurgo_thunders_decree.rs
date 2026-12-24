use crate::ids::ZURGO_THUNDERS_DECREE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Zurgo, Thunder's Decree: Mobilize 2 (Whenever this creature attacks, create two tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
// During your end step, Warrior tokens you control have "This token can't be sacrificed."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZURGO_THUNDERS_DECREE,
        "Zurgo, Thunder's Decree",
        "{R}{W}{B}",
        &["Orc", "Warrior"],
        2,
        4,
    )
    .with_supertype(Supertype::Legendary)
    .with_ability(Ability::mobilize(2))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::All(vec![Condition::YourTurn, Condition::DuringStep(Step::End)]),
        ability: Box::new(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .subtype("Warrior")
                .token(true)
                .you_control(),
            // Rules 701.21a / 101.2.
            ability: Box::new(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeSacrificed,
            })),
        }),
    }))
}
