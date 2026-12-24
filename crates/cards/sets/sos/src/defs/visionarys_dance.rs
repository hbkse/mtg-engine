use crate::helpers::*;
use crate::ids::VISIONARYS_DANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Visionary's Dance: Create two 3/3 blue and red Elemental creature tokens with flying.
// {2}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONARYS_DANCE, "Visionary's Dance", "{5}{U}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::DiscardThis],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            )
            .with_text("{2}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
        )
        .spell(vec![], Effect::create_tokens(token("sos", token_ids::ELEMENTAL_3_3_BLUE_RED), 2))
}
