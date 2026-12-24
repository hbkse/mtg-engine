use crate::helpers::*;
use crate::ids::GOBLIN_BIRD_GRABBER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Bird-Grabber: {R}: This creature gains flying until end of turn. Activate only if you control a creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BIRD_GRABBER,
        "Goblin Bird-Grabber",
        "{1}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(
        activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
            false,
            false,
            Some(you_control_one(
                ObjectFilter::creature().you_control().with_keyword(Flying),
            )),
        )
        .with_text("{R}: This creature gains flying until end of turn. Activate only if you control a creature with flying."),
    )
}
