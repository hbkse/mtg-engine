use crate::ids::LATCHKEY_FAERIE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Latchkey Faerie: Flying
// Prowl {2}{U} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Faerie or Rogue.)
// When this creature enters, if its prowl cost was paid, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATCHKEY_FAERIE,
        "Latchkey Faerie",
        "{3}{U}",
        &["Faerie", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::prowl("{2}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::prowl_cost_paid(),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if its prowl cost was paid, draw a card."),
    )
}
