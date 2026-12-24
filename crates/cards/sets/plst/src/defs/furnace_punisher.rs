use crate::helpers::*;
use crate::ids::FURNACE_PUNISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Furnace Punisher: Menace
// At the beginning of each player's upkeep, this creature deals 2 damage to that player unless they control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_PUNISHER,
        "Furnace Punisher",
        "{2}{R}",
        &["Phyrexian", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic)
                            .controlled_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 2,
                })),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            ),
        )
        .with_text("At the beginning of each player's upkeep, this creature deals 2 damage to that player unless they control two or more basic lands."),
    )
}
