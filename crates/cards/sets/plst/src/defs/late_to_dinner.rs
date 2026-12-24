use crate::helpers::*;
use crate::ids::LATE_TO_DINNER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Late to Dinner: Return target creature card from your graveyard to the battlefield. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LATE_TO_DINNER, "Late to Dinner", "{3}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)),
            Effect::create_tokens(token("mh2", token_ids::FOOD), 1),
        ]),
    )
}
