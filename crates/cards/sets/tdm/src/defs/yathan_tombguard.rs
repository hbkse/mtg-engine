use crate::helpers::*;
use crate::ids::YATHAN_TOMBGUARD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Yathan Tombguard: Menace
// Whenever a creature you control with a counter on it deals combat damage to a player, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YATHAN_TOMBGUARD,
        "Yathan Tombguard",
        "{2}{B}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_any_counter(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever a creature you control with a counter on it deals combat damage to a player, you draw a card and you lose 1 life."),
    )
}
