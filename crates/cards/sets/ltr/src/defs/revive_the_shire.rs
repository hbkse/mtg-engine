use crate::helpers::*;
use crate::ids::REVIVE_THE_SHIRE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Revive the Shire: Return target permanent card from your graveyard to your hand. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVIVE_THE_SHIRE, "Revive the Shire", "{1}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_control(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        ]),
    )
}
