use crate::helpers::*;
use crate::ids::CURSED_COURTIER;
use crate::token_ids::CURSED;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Cursed Courtier: Lifelink
// When this creature enters, create a Cursed Role token attached to it. (Enchanted creature is 1/1.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURSED_COURTIER,
        "Cursed Courtier",
        "{2}{W}",
        &["Human", "Noble"],
        3,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            create_role(CURSED, Objects::This),
        )
        .with_text("When this creature enters, create a Cursed Role token attached to it."),
    )
}
