use crate::helpers::*;
use crate::ids::TEMPORAL_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};

// Temporal Anomaly: {T}: Add {C}.
// {3}{G}, {T}, Sacrifice this land: Mill four cards. You may put a permanent card from among them into your hand. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    trk_anomaly(
        TEMPORAL_ANOMALY,
        "Temporal Anomaly",
        "{3}{G}",
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }
            .named("milled"),
            // "From among them": the cards just milled.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: permanent_card(mtg_engine_core::target::FilterZone::Any),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
        "{3}{G}, {T}, Sacrifice this land: Mill four cards. You may put a permanent card from among them into your hand. Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\"",
    )
}
