use crate::ids::LUNAR_REJECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lunar Rejection: Cleave {3}{U} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Return target [Wolf or Werewolf] creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUNAR_REJECTION, "Lunar Rejection", "{1}{U}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().subtype("Wolf"),
                ObjectFilter::creature().subtype("Werewolf"),
            ]))],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
        .with_cleave(
            "{3}{U}",
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
