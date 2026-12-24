use crate::helpers::*;
use crate::ids::IT_OF_THE_HORRID_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// It of the Horrid Swarm: Emerge {6}{G} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, create two 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IT_OF_THE_HORRID_SWARM,
        "It of the Horrid Swarm",
        "{8}",
        &["Eldrazi", "Insect"],
        4,
        4,
    )
    .with_ability(Ability::emerge("{6}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::create_tokens(token("emn", token_ids::INSECT_1_1_GREEN), 2),
        )
        .with_text("When you cast this spell, create two 1/1 green Insect creature tokens."),
    )
}
