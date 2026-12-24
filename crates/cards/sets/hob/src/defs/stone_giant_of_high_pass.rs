use crate::helpers::*;
use crate::ids::STONE_GIANT_OF_HIGH_PASS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone-Giant of High Pass: Whenever this creature enters or attacks, create a 3/1 colorless Wall artifact creature token with defender named Stone Boulder.
// {2}{R}, Sacrifice an artifact: This creature deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_GIANT_OF_HIGH_PASS,
        "Stone-Giant of High Pass",
        "{5}{R}{R}",
        &["Giant"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("hob", token_ids::STONE_BOULDER), 1),
        )
        .with_text("Whenever this creature enters or attacks, create a 3/1 colorless Wall artifact creature token with defender named Stone Boulder."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("{2}{R}, Sacrifice an artifact: This creature deals 4 damage to any target."),
    )
}
