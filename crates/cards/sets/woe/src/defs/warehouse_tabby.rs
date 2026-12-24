use crate::helpers::*;
use crate::ids::WAREHOUSE_TABBY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Warehouse Tabby: Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1 black Rat creature token with "This token can't block."
// {1}{B}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAREHOUSE_TABBY, "Warehouse Tabby", "{B}", &["Cat"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::create_tokens(
                    token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                    1,
                ),
            )
            .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1 black Rat creature token with \"This token can't block.\""),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::gain_keyword(Objects::This, Deathtouch),
            )
            .with_text("{1}{B}: This creature gains deathtouch until end of turn."),
        )
}
