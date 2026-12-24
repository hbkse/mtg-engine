use crate::helpers::*;
use crate::ids::CARNIVAL_OF_SOULS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Carnival of Souls: Whenever a creature enters, you lose 1 life and add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CARNIVAL_OF_SOULS, "Carnival of Souls", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::add_mana(ManaType::Black),
            ]),
        )
        .with_text("Whenever a creature enters, you lose 1 life and add {B}."),
    )
}
