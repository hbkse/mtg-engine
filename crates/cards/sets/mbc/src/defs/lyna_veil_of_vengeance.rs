use crate::helpers::*;
use crate::ids::LYNA_VEIL_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lyna, Veil of Vengeance: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever a creature you control with shadow deals combat damage to a player, draw a card.
// {3}: Put a shadow counter on another target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYNA_VEIL_OF_VENGEANCE,
        "Lyna, Veil of Vengeance",
        "{W}{U}{B}",
        &["Soltari", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_keyword(Keyword::Shadow),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with shadow deals combat damage to a player, draw a card."),
    )
    .with_ability(
        // Rule 122.1b: a shadow counter gives it shadow.
        Ability::activated_sorcery(
            vec![mana("{3}")],
            vec![TargetSpec::creature().other()],
            put_counters(Objects::Target(0), named("shadow"), 1),
        )
        .with_text("{3}: Put a shadow counter on another target creature. Activate only as a sorcery."),
    )
}
