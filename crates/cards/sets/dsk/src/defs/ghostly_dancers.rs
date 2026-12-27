use crate::helpers::*;
use crate::ids::GHOSTLY_DANCERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Ghostly Dancers: Flying
// When this creature enters, return an enchantment card from your graveyard to your hand or unlock a locked door of a Room you control.
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create a 3/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTLY_DANCERS,
        "Ghostly Dancers",
        "{3}{W}{W}",
        &["Spirit"],
        2,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 608.2d: your choice of the two, made as it resolves.
        Ability::when_enters(Effect::ChoiceOf(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(Enchantment)
                    .you_control(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            }.worded("Return an enchantment card from your graveyard to your hand"),
            // Rule 709.5f: a locked door of any Room you control.
            Effect::unlock_door(Objects::Matching(
                ObjectFilter::permanent().subtype("Room").you_control(),
            )).worded("Unlock a locked door of a Room you control"),
        ]))
        .with_text("When this creature enters, return an enchantment card from your graveyard to your hand or unlock a locked door of a Room you control."),
    )
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::create_tokens(token("dsk", token_ids::SPIRIT_3_1_WHITE), 1),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, create a 3/1 white Spirit creature token with flying."),
    )
}
