use crate::ids::WATCHFUL_NAGA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. When you do, draw a card. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHFUL_NAGA,
        "Watchful Naga",
        "{2}{G}",
        &["Snake", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(Trigger::exerted_as_it_attacks(), vec![], Effect::draw(1))
            .with_text("When you do, draw a card."),
    )
}
