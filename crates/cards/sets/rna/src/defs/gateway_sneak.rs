use crate::ids::GATEWAY_SNEAK;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gateway Sneak: Whenever a Gate you control enters, this creature can't be blocked this turn. Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATEWAY_SNEAK,
        "Gateway Sneak",
        "{2}{U}",
        &["Vedalken", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(Land)
                    .subtype("Gate")
                    .you_control(),
            ),
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Whenever a Gate you control enters, this creature can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
