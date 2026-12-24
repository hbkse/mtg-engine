use crate::ids::TWILIGHT_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Twilight Shepherd: Flying, vigilance
// When this creature enters, return to your hand all cards in your graveyard that were put there from the battlefield this turn.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWILIGHT_SHEPHERD,
        "Twilight Shepherd",
        "{3}{W}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .put_into_graveyard_from_battlefield_this_turn(),
        )))
        .with_text("When this creature enters, return to your hand all cards in your graveyard that were put there from the battlefield this turn."),
    )
    .with_ability(Ability::persist())
}
