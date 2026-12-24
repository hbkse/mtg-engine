use crate::ids::MAKE_A_WISH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Make a Wish: Return two cards at random from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAKE_A_WISH, "Make a Wish", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                filter: ObjectFilter::card_in_graveyard().you_own(),
                count: 2,
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
