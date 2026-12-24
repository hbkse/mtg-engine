use crate::helpers::*;
use crate::ids::OMEN_OF_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Omen of Fire: Return all Islands to their owners' hands. Each player sacrifices a Plains or a white permanent of their choice for each white permanent they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OMEN_OF_FIRE, "Omen of Fire", "{3}{R}{R}").spell(
        // Rule 101.4: chosen in turn order, sacrificed at once.
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().subtype("Island"),
            )),
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().subtype("Plains"),
                    ObjectFilter::permanent().color(Color::White),
                ]),
                count: count(
                    ObjectFilter::permanent()
                        .color(Color::White)
                        .controlled_by_that_player(),
                ),
            },
        ]),
    )
}
