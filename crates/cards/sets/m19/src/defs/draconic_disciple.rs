use crate::helpers::*;
use crate::ids::DRACONIC_DISCIPLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Draconic Disciple: {T}: Add one mana of any color.
// {7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRACONIC_DISCIPLE,
        "Draconic Disciple",
        "{1}{R}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(
        Ability::activated(
            vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("m19", token_ids::DRAGON_5_5_RED), 1),
        )
        .with_text("{7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature token with flying."),
    )
}
