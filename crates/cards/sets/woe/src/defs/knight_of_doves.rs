use crate::helpers::*;
use crate::ids::KNIGHT_OF_DOVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knight of Doves: Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_DOVES,
        "Knight of Doves",
        "{2}{W}",
        &["Human", "Knight"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::create_tokens(token("woe", token_ids::BIRD_1_1_WHITE), 1),
        )
        .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1 white Bird creature token with flying."),
    )
}
