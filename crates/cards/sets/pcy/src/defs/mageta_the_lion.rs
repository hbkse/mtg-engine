use crate::helpers::*;
use crate::ids::MAGETA_THE_LION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mageta the Lion: {2}{W}{W}, {T}, Discard two cards: Destroy all creatures except for Mageta. Those creatures can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGETA_THE_LION, "Mageta the Lion", "{3}{W}{W}", &["Human", "Spellshaper"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{W}{W}"),
                    Cost::Tap,
                    Cost::discard_cards(ObjectFilter::card_in_hand().you_own(), 2, vec![]),
                ],
                vec![],
                // Rule 201.5: "Mageta" is this creature.
                Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature().other())),
            )
            .with_text("{2}{W}{W}, {T}, Discard two cards: Destroy all creatures except for Mageta. Those creatures can't be regenerated."),
        )
}
