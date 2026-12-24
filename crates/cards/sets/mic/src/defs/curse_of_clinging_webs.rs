use crate::helpers::*;
use crate::ids::CURSE_OF_CLINGING_WEBS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Clinging Webs: Enchant player
// Whenever a nontoken creature enchanted player controls dies, exile it and you create a 1/2 green Spider creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_CLINGING_WEBS,
        "Curse of Clinging Webs",
        "{2}{G}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .token(false)
                    .controlled_by_enchanted_player(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering),
                Effect::create_tokens(token("mic", token_ids::SPIDER_1_2_GREEN), 1),
            ]),
        )
        .with_text("Whenever a nontoken creature enchanted player controls dies, exile it and you create a 1/2 green Spider creature token with reach."),
    )
}
