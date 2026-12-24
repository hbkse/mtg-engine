use crate::helpers::*;
use crate::ids::SKRELVS_HIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Skrelv's Hive: At the beginning of your upkeep, you lose 1 life and create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block."
// Corrupted — As long as an opponent has three or more poison counters, creatures you control with toxic have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SKRELVS_HIVE, "Skrelv's Hive", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 1),
                ]),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life and create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
        )
        .with_ability(self_static(
            corrupted(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control().with_toxic(),
                ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
            },
        ))
}
