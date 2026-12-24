use crate::ids::BREAKTHROUGH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Breakthrough: Draw four cards, then choose X cards in your hand and discard the rest.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().you_own();
    CardDefinition::sorcery(BREAKTHROUGH, "Breakthrough", "{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: hand(),
                count: Amount::X,
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::DiscardObjects(Objects::Matching(
                hand().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
