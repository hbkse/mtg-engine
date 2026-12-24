use crate::helpers::*;
use crate::ids::RED_GHOST_INTANGIBLE_GENIUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Red Ghost, Intangible Genius: Ward {2}
// Red Ghost can't be blocked.
// Whenever you draw your second card each turn, create a 3/3 red Ape Villain creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RED_GHOST_INTANGIBLE_GENIUS,
        "Red Ghost, Intangible Genius",
        "{2}{U}{R}",
        &["Human", "Scientist", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("msc", token_ids::APE_VILLAIN), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 3/3 red Ape Villain creature token with haste."),
    )
}
