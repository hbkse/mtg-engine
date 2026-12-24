use crate::ids::VEXING_SPHINX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vexing Sphinx: Flying
// Cumulative upkeep—Discard a card. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this creature dies, draw a card for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEXING_SPHINX,
        "Vexing Sphinx",
        "{1}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Discard { count: 1 },
        "Cumulative upkeep—Discard a card.",
    ))
    // Rule 608.2h: the age counters it had as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::age_counters(),
            },
        )
        .with_text("When this creature dies, draw a card for each age counter on it."),
    )
}
