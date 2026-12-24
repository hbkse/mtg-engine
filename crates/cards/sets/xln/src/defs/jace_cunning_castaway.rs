use crate::helpers::*;
use crate::ids::JACE_CUNNING_CASTAWAY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Jace, Cunning Castaway: +1: Whenever one or more creatures you control deal combat damage to a player this turn, draw a card, then discard a card.
// −2: Create a 2/2 blue Illusion creature token with "When this token becomes the target of a spell, sacrifice it."
// −5: Create two tokens that are copies of Jace, except they're not legendary.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_CUNNING_CASTAWAY,
        "Jace, Cunning Castaway",
        "{1}{U}{U}",
        "Jace",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rules 603.7b / 603.2c: once for simultaneous combat damage.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(ObjectFilter::creature().you_control()),
                ))),
                loot(),
            )
            .this_turn(),
        )
        .with_text("+1: Whenever one or more creatures you control deal combat damage to a player this turn, draw a card, then discard a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(
                token("xln", token_ids::ILLUSION_2_2_BLUE_WHEN_THIS_CREATURE_BECOMES),
                1,
            ),
        )
        .with_text("−2: Create a 2/2 blue Illusion creature token with \"When this token becomes the target of a spell, sacrifice it.\""),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::This,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
},
        )
        .with_text("−5: Create two tokens that are copies of Jace, except they're not legendary."),
    )
}
