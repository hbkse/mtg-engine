use crate::ids::NINJA_OF_THE_DEEP_HOURS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ninja of the Deep Hours: Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINJA_OF_THE_DEEP_HOURS,
        "Ninja of the Deep Hours",
        "{3}{U}",
        &["Human", "Ninja"],
        2,
        2,
    )
    .with_ability(Ability::ninjutsu("{1}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card."),
    )
}
