use crate::helpers::*;
use crate::ids::MYREL_SHIELD_OF_ARGIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Myrel, Shield of Argive: During your turn, your opponents can't cast spells or activate abilities of artifacts, creatures, or enchantments.
// Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature tokens, where X is the number of Soldiers you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYREL_SHIELD_OF_ARGIVE,
        "Myrel, Shield of Argive",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        // Includes mana abilities (rule 602.5): "activate abilities".
        StaticAbility::cant_be_activated(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ])).only_by(Who::Opponent),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("bro", token_ids::SOLDIER_1_1_COLORLESS),
                count(
                    ObjectFilter::permanent()
                        .subtype("Soldier")
                        .you_control(),
                ),
            ),
        )
        .with_text("Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature tokens, where X is the number of Soldiers you control."),
    )
}
