use crate::ids::MINAMOS_MEDDLING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Minamo's Meddling: Counter target spell. That spell's controller reveals their hand, then discards each card with the same name as a card spliced onto that spell.
pub fn card() -> CardDefinition {
    // The spell's controller as it last existed on the stack.
    let hand = || ObjectFilter::card_in_hand().controlled_by_target_or_its_controller(0);
    CardDefinition::instant(MINAMOS_MEDDLING, "Minamo's Meddling", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DiscardObjects(Objects::Matching(
                hand().with(Predicate::SameNameAsSplicedOnto(0)),
            )),
        ]),
    )
}
