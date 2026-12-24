use crate::ids::GHOULRAISER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghoulraiser: When this creature enters, return a Zombie card at random from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOULRAISER, "Ghoulraiser", "{1}{B}{B}", &["Zombie"], 2, 2).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                filter: ObjectFilter::card_in_graveyard().you_own().subtype("Zombie"),
                count: 1,
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return a Zombie card at random from your graveyard to your hand."),
    )
}
