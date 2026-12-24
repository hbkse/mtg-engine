use crate::helpers::*;
use crate::ids::SPECTRAL_ARCANIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spectral Arcanist: Flying
// When this creature enters, you may cast an instant or sorcery spell with mana value less than or equal to the number of Spirits you control from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_ARCANIST,
        "Spectral Arcanist",
        "{3}{U}",
        &["Spirit", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(
            // The spell as cast is judged (601.3, 709.3, 716.3), not the card.
            Effect::cast_any_number(Objects::Matching(ObjectFilter::card_in_graveyard()), true)
                .cast_up_to(1)
                .casting_spells(instant_or_sorcery_spell().max_mana_value_amount(count(
                    ObjectFilter::permanent().subtype("Spirit").you_control(),
                )))
                .exiled_instead_of_graveyard(),
        )
        .with_text("When this creature enters, you may cast an instant or sorcery spell with mana value less than or equal to the number of Spirits you control from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead."),
    )
}
