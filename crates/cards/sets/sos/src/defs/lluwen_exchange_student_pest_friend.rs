use crate::helpers::*;
use crate::ids::LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lluwen, Exchange Student: Lluwen enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// Exile a creature card from your graveyard: Lluwen becomes prepared. Activate only as a sorcery.
// // Pest Friend: Create a 1/1 black and green Pest creature token with "Whenever this token attacks, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND, "Lluwen, Exchange Student", "{2}{B}{G}", &["Elf", "Druid"], 3, 4)
        .legendary()
        .with_ability(Ability::enters_prepared())
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::ExileMatching(ObjectFilter::card_in_graveyard().with_type(Creature).you_control())],
                vec![],
                Effect::BecomePrepared(Objects::This),
            )
            .with_text("Exile a creature card from your graveyard: Lluwen becomes prepared. Activate only as a sorcery."),
        )
        .with_prepare_spell(
            CardDefinition::sorcery(LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND, "Pest Friend", "{B/G}")
                .spell(vec![], Effect::create_tokens(token("sos", token_ids::PEST_1_1_BLACK_GREEN_WHENEVER_THIS_TOKEN_ATTACKS), 1)),
        )
}
