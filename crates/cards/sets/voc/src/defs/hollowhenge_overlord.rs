use crate::helpers::*;
use crate::ids::HOLLOWHENGE_OVERLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hollowhenge Overlord: Flash
// At the beginning of your upkeep, for each creature you control that's a Wolf or a Werewolf, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWHENGE_OVERLORD,
        "Hollowhenge Overlord",
        "{4}{G}{G}",
        &["Wolf"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("voc", token_ids::WOLF_2_2_GREEN),
                // The ruling: a creature that's both counts once.
                count(creatures_you_control().any_of(vec![
                    ObjectFilter::creature().subtype("Wolf"),
                    ObjectFilter::creature().subtype("Werewolf"),
                ])),
            ),
        )
        .with_text("At the beginning of your upkeep, for each creature you control that's a Wolf or a Werewolf, create a 2/2 green Wolf creature token."),
    )
}
