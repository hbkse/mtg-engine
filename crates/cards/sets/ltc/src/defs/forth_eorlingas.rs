use crate::helpers::*;
use crate::ids::FORTH_EORLINGAS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Forth Eorlingas!: Create X 2/2 red Human Knight creature tokens with trample and haste.
// Whenever one or more creatures you control deal combat damage to one or more players this turn, you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORTH_EORLINGAS, "Forth Eorlingas!", "{X}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltc", token_ids::HUMAN_KNIGHT_2_2_RED),
                Amount::X,
            ),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control()),
                ))),
                Effect::become_monarch(PlayerRef::Controller),
            ),
        ]),
    )
}
