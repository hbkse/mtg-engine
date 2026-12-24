use crate::helpers::*;
use crate::ids::PULSE_OF_THE_DROSS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Pulse of the Dross: Target player reveals three cards from their hand and you choose one of them. That player discards that card. Then if that player has more cards in hand than you, return Pulse of the Dross to its owner's hand.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(PULSE_OF_THE_DROSS, "Pulse of the Dross", "{1}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // The target player picks the three (all of them with fewer).
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: hand(),
                count: Amount::Fixed(3),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("shown"),
            Effect::Reveal(Objects::named("shown")).named("revealed"),
            Effect::choose_objects(
                PlayerRef::Controller,
                hand().among(Objects::named("revealed")),
                1,
            )
            .named("picked"),
            Effect::DiscardObjects(Objects::named("picked")),
            pulse(count(hand()), cards_in_your_hand()),
        ]),
    )
}
