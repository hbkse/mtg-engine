use crate::helpers::*;
use crate::ids::ON_WINGS_OF_GOLD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// On Wings of Gold: Creatures you control that are Zombies and/or tokens get +1/+1 and have flying.
// Whenever one or more cards leave your graveyard, create a 1/1 white Zombie creature token.
pub fn card() -> CardDefinition {
    let affected = || {
        ObjectFilter::creature().you_control().any_of(vec![
            ObjectFilter::permanent().subtype("Zombie"),
            ObjectFilter::permanent().token(true),
        ])
    };
    CardDefinition::enchantment(ON_WINGS_OF_GOLD, "On Wings of Gold", "{3}{W}")
        .with_ability(Ability::anthem(affected(), 1, 1))
        .with_ability(Ability::grant(affected(), Keyword::Flying))
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::create_tokens(token("drc", token_ids::ZOMBIE_1_1_WHITE), 1),
            )
            .with_text("Whenever one or more cards leave your graveyard, create a 1/1 white Zombie creature token."),
        )
}
