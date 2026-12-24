use crate::helpers::*;
use crate::ids::ILL_GOTTEN_GAINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Ill-Gotten Gains: Exile Ill-Gotten Gains. Each player discards their hand, then returns up to three cards from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ILL_GOTTEN_GAINS, "Ill-Gotten Gains", "{2}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(3),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
