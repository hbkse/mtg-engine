use crate::ids::STITCHED_ASSISTANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stitched Assistant: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, scry 1, then draw a card. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHED_ASSISTANT,
        "Stitched Assistant",
        "{2}{U}",
        &["Zombie"],
        3,
        2,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::seq(vec![Effect::scry(1), Effect::draw(1)]),
        )
        .with_text("When this creature exploits a creature, scry 1, then draw a card."),
    )
}
