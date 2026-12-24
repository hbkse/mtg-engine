use crate::helpers::*;
use crate::ids::ARACHNOGENESIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Arachnogenesis: Create X 1/2 green Spider creature tokens with reach, where X is the number of creatures attacking you. Prevent all combat damage that would be dealt this turn by non-Spider creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARACHNOGENESIS, "Arachnogenesis", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("c15", token_ids::SPIDER_1_2_GREEN),
                count(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            ),
            // Rules 615.1a, 611.2c: whichever creatures would deal it.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature().not_subtype("Spider")),
                amount: Default::default(),
                then: None,
            })]),
        ]),
    )
}
