use crate::ids::BLACKMAIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blackmail: Target player reveals three cards from their hand and you choose one of them. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLACKMAIL, "Blackmail", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // The target player picks the three (all of them with fewer).
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::card_in_hand().controlled_by_target(0),
                count: Amount::Fixed(3),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            // You choose one of the revealed cards; only those.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand()
                    .controlled_by_target(0)
                    .among(Objects::named("revealed")),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("picked"),
            Effect::DiscardObjects(Objects::named("picked")),
        ]),
    )
}
