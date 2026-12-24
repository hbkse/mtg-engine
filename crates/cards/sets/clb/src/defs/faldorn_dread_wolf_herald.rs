use crate::helpers::*;
use crate::ids::FALDORN_DREAD_WOLF_HERALD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Faldorn, Dread Wolf Herald: Whenever you cast a spell from exile or a land you control enters from exile, create a 2/2 green Wolf creature token.
// {1}, {T}, Discard a card: Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALDORN_DREAD_WOLF_HERALD, "Faldorn, Dread Wolf Herald", "{1}{R}{G}", &["Human", "Druid"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(
                        EventFilter::cast(Who::You, ObjectFilter::spell()).from(FilterZone::Exile),
                    ),
                    Trigger::On(
                        EventFilter::new(EventKind::Entered)
                            .object(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Land)
                                    .you_control(),
                            )
                            .from(FilterZone::Exile),
                    ),
                ]),
                vec![],
                Effect::create_tokens(token("clb", token_ids::WOLF_2_2_GREEN), 1),
            )
            .with_text("Whenever you cast a spell from exile or a land you control enters from exile, create a 2/2 green Wolf creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("{1}, {T}, Discard a card: Exile the top card of your library. You may play it this turn."),
        )
}
