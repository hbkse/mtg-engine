use crate::ids::LAST_RITES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Last Rites: Discard any number of cards. Target player reveals their hand, then you choose a nonland card from it for each card discarded this way. That player discards those cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(LAST_RITES, "Last Rites", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            Effect::Reveal(Objects::Matching(hand())),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: hand().not_type(CardType::Land),
                count: Amount::named("discarded"),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::DiscardObjects(Objects::named("chosen")),
        ]),
    )
}
