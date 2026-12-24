use crate::helpers::*;
use crate::ids::BLACK_WIDOW_DEADLY_HUNTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Black Widow, Deadly Hunter: Deathtouch
// Whenever a creature you control with deathtouch deals combat damage to a player, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_DEADLY_HUNTER,
        "Black Widow, Deadly Hunter",
        "{2}{B}",
        &["Human", "Assassin", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_keyword(Keyword::Deathtouch),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever a creature you control with deathtouch deals combat damage to a player, you draw a card and lose 1 life."),
    )
}
