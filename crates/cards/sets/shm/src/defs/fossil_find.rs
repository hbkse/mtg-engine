use crate::ids::FOSSIL_FIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fossil Find: Return a card at random from your graveyard to your hand, then reorder your graveyard as you choose.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::sorcery(FOSSIL_FIND, "Fossil Find", "{R/G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(yours()),
                filter: yours(),
                count: 1,
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
            // Rule 404.2.
            Effect::ArrangeGraveyard(PlayerRef::Controller),
        ]),
    )
}
