use crate::helpers::*;
use crate::ids::FEYWILD_TRICKSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Feywild Trickster: Whenever you roll one or more dice, create a 1/1 blue Faerie Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEYWILD_TRICKSTER,
        "Feywild Trickster",
        "{2}{U}",
        &["Gnome", "Warlock"],
        2,
        2,
    )
    // Rules 706, 603.2c.
    .with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            Effect::create_tokens(token("afr", token_ids::FAERIE_DRAGON), 1),
        )
        .with_text("Whenever you roll one or more dice, create a 1/1 blue Faerie Dragon creature token with flying."),
    )
}
