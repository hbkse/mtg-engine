use crate::ids::EZIO_BLADE_OF_VENGEANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezio, Blade of Vengeance: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever an Assassin you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZIO_BLADE_OF_VENGEANCE,
        "Ezio, Blade of Vengeance",
        "{3}{U}{B}",
        &["Human", "Assassin"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Assassin").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever an Assassin you control deals combat damage to a player, draw a card.",
        ),
    )
}
