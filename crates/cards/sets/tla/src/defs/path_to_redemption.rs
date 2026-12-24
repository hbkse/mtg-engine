use crate::helpers::*;
use crate::ids::PATH_TO_REDEMPTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Path to Redemption: Enchant creature
// Enchanted creature can't attack or block.
// {5}, Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally creature token. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PATH_TO_REDEMPTION,
        "Path to Redemption",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![
                    Cost::Mana(ManaCost::parse("{5}").unwrap()),
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::Sequence(vec![
                    Effect::Exile {
                        what: Objects::Attached,
                        until_source_leaves: false,
                    },
                    Effect::create_tokens(token("tla", token_ids::ALLY), 1),
                ]),
            )
        })
        .with_text("{5}, Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally creature token. Activate only during your turn."),
    )
}
