use crate::helpers::*;
use crate::ids::KAMBER_THE_PLUNDERER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kamber, the Plunderer: Partner with Laurine, the Diversion (When this creature enters, target player may put Laurine into their hand from their library, then shuffle.)
// Lifelink
// Whenever a creature an opponent controls dies, you gain 1 life and create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMBER_THE_PLUNDERER,
        "Kamber, the Plunderer",
        "{3}{B}",
        &["Vampire", "Rogue"],
        3,
        4,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Laurine, the Diversion")
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), create_blood(Amount::Fixed(1))]),
        )
        .with_text("Whenever a creature an opponent controls dies, you gain 1 life and create a Blood token. (It's an artifact with \"{1}, {T}, Discard a card, Sacrifice this token: Draw a card.\")"),
    )
}
