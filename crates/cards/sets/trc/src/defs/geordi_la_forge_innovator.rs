use crate::helpers::*;
use crate::ids::GEORDI_LA_FORGE_INNOVATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Geordi La Forge, Innovator: Geordi La Forge can't be blocked if you control a Spacecraft.
// Whenever Geordi La Forge deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEORDI_LA_FORGE_INNOVATOR,
        "Geordi La Forge, Innovator",
        "{2}{U}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().subtype("Spacecraft")),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Geordi La Forge deals combat damage to a player, draw a card."),
    )
}
