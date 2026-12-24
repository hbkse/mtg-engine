use crate::helpers::*;
use crate::ids::BEASTBOND_OUTCASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beastbond Outcaster: When this creature enters, if you control a creature with power 4 or greater, draw a card.
// Plot {1}{G} (You may pay {1}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEASTBOND_OUTCASTER,
        "Beastbond Outcaster",
        "{2}{G}",
        &["Human", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(creatures_you_control().min_power(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control a creature with power 4 or greater, draw a card."),
    )
    .with_ability(Ability::plot("{1}{G}"))
}
