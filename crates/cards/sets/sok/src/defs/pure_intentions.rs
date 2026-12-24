use crate::helpers::*;
use crate::ids::PURE_INTENTIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Pure Intentions: Whenever a spell or ability an opponent controls causes you to discard cards this turn, return those cards from your graveyard to your hand.
// When a spell or ability an opponent controls causes you to discard this card, return this card from your graveyard to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PURE_INTENTIONS, "Pure Intentions", "{W}")
.with_subtypes(&["Arcane"])
.spell(vec![], Effect::delayed(DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)).with(EventPredicate::CauseControlledBy(Who::Opponent))))), Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_graveyard().you_own().among(Objects::named("them"))))))
.with_ability(Ability::triggered(Trigger::DiscardThisCausedBy(Who::Opponent), vec![], at_next_end_step(Effect::ReturnToHand(Objects::This))).with_text("When a spell or ability an opponent controls causes you to discard this card, return this card from your graveyard to your hand at the beginning of the next end step."))
}
