use crate::helpers::*;
use crate::ids::DIVINER_OF_MIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Diviner of Mist: Flying
// Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from your graveyard with mana value 4 or less without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIVINER_OF_MIST, "Diviner of Mist", "{4}{U}", &["Dragon"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
                // Rule 608.2g: cast while this resolves, any such card there.
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    free: true,
                    play_lands: false,
                    spells: Some(instant_or_sorcery_spell().max_mana_value(4)),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: true,
                    max: Some(1),
                },
            ]))
            .with_text("Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from your graveyard with mana value 4 or less without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
        )
}
