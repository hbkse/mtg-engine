use crate::helpers::*;
use crate::ids::BOOTLEGGERS_STASH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bootleggers' Stash: Lands you control have "{T}: Create a Treasure token."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOTLEGGERS_STASH, "Bootleggers' Stash", "{5}{G}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                )
                .with_text("{T}: Create a Treasure token."),
            ),
        }),
    )
}
