use crate::helpers::*;
use crate::ids::RISE_OF_THE_DREAD_MARN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Rise of the Dread Marn: Create X 2/2 black Zombie Berserker creature tokens, where X is the number of nontoken creatures that died this turn.
// Foretell {B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RISE_OF_THE_DREAD_MARN, "Rise of the Dread Marn", "{2}{B}")
        .with_ability(Ability::foretell("{B}"))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("khm", token_ids::ZOMBIE_BERSERKER),
                Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature().token(false))),
            ),
        )
}
