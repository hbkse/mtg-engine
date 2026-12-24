use crate::helpers::*;
use crate::ids::IGNEOUS_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Igneous Elemental: This spell costs {2} less to cast if there is a land card in your graveyard.
// When this creature enters, you may have it deal 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNEOUS_ELEMENTAL,
        "Igneous Elemental",
        "{4}{R}{R}",
        &["Elemental"],
        4,
        3,
    )
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            n: 1,
        }),
    })
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::damage(2, 0)),
            },
        )
        .with_text("When this creature enters, you may have it deal 2 damage to target creature."),
    )
}
