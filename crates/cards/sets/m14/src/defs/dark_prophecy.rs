use crate::helpers::*;
use crate::ids::DARK_PROPHECY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Dark Prophecy: Whenever a creature you control dies, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DARK_PROPHECY, "Dark Prophecy", "{B}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever a creature you control dies, you draw a card and you lose 1 life."),
    )
}
