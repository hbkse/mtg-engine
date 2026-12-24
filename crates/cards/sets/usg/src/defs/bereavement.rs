use crate::helpers::*;
use crate::ids::BEREAVEMENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color::Green;
use mtg_engine_core::target::ObjectFilter;

// Bereavement: Whenever a green creature dies, its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BEREAVEMENT, "Bereavement", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().color(Green)),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever a green creature dies, its controller discards a card."),
    )
}
