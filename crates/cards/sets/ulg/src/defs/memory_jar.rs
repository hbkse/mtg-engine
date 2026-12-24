use crate::helpers::*;
use crate::ids::MEMORY_JAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Memory Jar: {T}, Sacrifice this artifact: Each player exiles all cards from their hand face down and draws seven cards. At the beginning of the next end step, each player discards their hand and returns to their hand each card they exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEMORY_JAR, "Memory Jar", "{5}")
// Rules 101.4 / 603.7c: each player exiles, then draws; the cards exiled now come back.
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![], Effect::seq(vec![Effect::ExileFaceDown(Objects::Matching(ObjectFilter::card_in_hand())).named("exiled"), Effect::DrawCards { player: PlayerRef::EachPlayer, count: Amount::Fixed(7) }, at_next_end_step(Effect::seq(vec![Effect::Discard { player: PlayerRef::EachPlayer, count: None }, Effect::ReturnToHand(Objects::named("exiled"))]))])).with_text("{T}, Sacrifice this artifact: Each player exiles all cards from their hand face down and draws seven cards. At the beginning of the next end step, each player discards their hand and returns to their hand each card they exiled this way."))
}
