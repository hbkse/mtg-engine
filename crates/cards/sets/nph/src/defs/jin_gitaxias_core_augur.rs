use crate::ids::JIN_GITAXIAS_CORE_AUGUR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ControllerFilter;

// Jin-Gitaxias, Core Augur: Flash
// At the beginning of your end step, draw seven cards.
// Each opponent's maximum hand size is reduced by seven.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JIN_GITAXIAS_CORE_AUGUR,
        "Jin-Gitaxias, Core Augur",
        "{8}{U}{U}",
        &["Phyrexian", "Praetor"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(Trigger::your_end_step(), vec![], Effect::draw(7))
            .with_text("At the beginning of your end step, draw seven cards."),
    )
    // Rule 402.2.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::MaximumHandSizeChange(Amount::Fixed(-7))),
    }))
}
