use crate::helpers::*;
use crate::ids::ESCAPE_ROUTES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Escape Routes: {2}{U}: Return target white or black creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ESCAPE_ROUTES, "Escape Routes", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Black)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{2}{U}: Return target white or black creature you control to its owner's hand.",
        ),
    )
}
