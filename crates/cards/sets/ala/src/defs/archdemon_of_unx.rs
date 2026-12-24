use crate::helpers::*;
use crate::ids::ARCHDEMON_OF_UNX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Archdemon of Unx: Flying, trample
// At the beginning of your upkeep, sacrifice a non-Zombie creature, then create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHDEMON_OF_UNX,
        "Archdemon of Unx",
        "{5}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    filter: ObjectFilter::creature().not_subtype("Zombie"),
                    count: Amount::Fixed(1),
                },
                Effect::create_tokens(token("ala", token_ids::ZOMBIE_2_2_BLACK), 1),
            ]),
        )
        .with_text("At the beginning of your upkeep, sacrifice a non-Zombie creature, then create a 2/2 black Zombie creature token."),
    )
}
