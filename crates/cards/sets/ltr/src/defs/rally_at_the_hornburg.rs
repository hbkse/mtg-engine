use crate::helpers::*;
use crate::ids::RALLY_AT_THE_HORNBURG;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rally at the Hornburg: Create two 1/1 white Human Soldier creature tokens. Humans you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RALLY_AT_THE_HORNBURG, "Rally at the Hornburg", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2),
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().subtype("Human").you_control()),
                Keyword::Haste,
            ),
        ]),
    )
}
