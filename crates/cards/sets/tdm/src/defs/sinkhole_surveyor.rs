use crate::helpers::*;
use crate::ids::SINKHOLE_SURVEYOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Sinkhole Surveyor: Flying
// Whenever this creature attacks, you lose 1 life and this creature endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINKHOLE_SURVEYOR,
        "Sinkhole Surveyor",
        "{1}{B}",
        &["Bird", "Scout"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::endure(Objects::This, Amount::Fixed(1)),
            ]),
        )
        .with_text("Whenever this creature attacks, you lose 1 life and this creature endures 1."),
    )
}
