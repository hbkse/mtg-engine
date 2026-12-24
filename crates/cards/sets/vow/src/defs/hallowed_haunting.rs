use crate::helpers::*;
use crate::ids::HALLOWED_HAUNTING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hallowed Haunting: As long as you control seven or more enchantments, creatures you control have flying and vigilance.
// Whenever you cast an enchantment spell, create a white Spirit Cleric creature token with "This token's power and toughness are each equal to the number of Spirits you control."
pub fn card() -> CardDefinition {
    let seven = || {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
            7,
        )
    };
    CardDefinition::enchantment(HALLOWED_HAUNTING, "Hallowed Haunting", "{2}{W}{W}")
        .with_ability(Ability::as_long_as(
            seven(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
        .with_ability(Ability::as_long_as(
            seven(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Enchantment)),
                vec![],
                Effect::create_tokens(token("vow", token_ids::SPIRIT_CLERIC), 1),
            )
            .with_text("Whenever you cast an enchantment spell, create a white Spirit Cleric creature token with \"This token's power and toughness are each equal to the number of Spirits you control.\""),
        )
}
