use crate::ids::HOPE_ESTHEIM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Hope Estheim: Lifelink
// At the beginning of your end step, each opponent mills X cards, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOPE_ESTHEIM,
        "Hope Estheim",
        "{W}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::life_gained_this_turn(),
            },
        )
        .with_text("At the beginning of your end step, each opponent mills X cards, where X is the amount of life you gained this turn."),
    )
}
