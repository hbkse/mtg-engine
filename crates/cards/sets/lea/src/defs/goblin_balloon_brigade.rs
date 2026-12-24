use crate::helpers::*;
use crate::ids::GOBLIN_BALLOON_BRIGADE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Goblin Balloon Brigade: {R}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BALLOON_BRIGADE,
        "Goblin Balloon Brigade",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("{R}: This creature gains flying until end of turn."),
    )
}
