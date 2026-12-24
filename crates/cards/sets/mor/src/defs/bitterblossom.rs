use crate::helpers::*;
use crate::ids::BITTERBLOSSOM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bitterblossom: At the beginning of your upkeep, you lose 1 life and create a 1/1 black Faerie Rogue creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BITTERBLOSSOM, "Bitterblossom", "{1}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Faerie"])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::create_tokens(token("mor", token_ids::FAERIE_ROGUE_1_1_BLACK), 1),
                ]),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life and create a 1/1 black Faerie Rogue creature token with flying."),
        )
}
