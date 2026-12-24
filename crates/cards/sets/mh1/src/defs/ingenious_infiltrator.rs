use crate::helpers::*;
use crate::ids::INGENIOUS_INFILTRATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ingenious Infiltrator: Ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever a Ninja you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGENIOUS_INFILTRATOR,
        "Ingenious Infiltrator",
        "{2}{U}{B}",
        &["Vedalken", "Ninja"],
        2,
        3,
    )
    .with_ability(Ability::ninjutsu("{U}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                of_type("Ninja").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Ninja you control deals combat damage to a player, draw a card."),
    )
}
