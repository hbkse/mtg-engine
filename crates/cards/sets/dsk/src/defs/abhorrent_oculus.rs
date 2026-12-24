use crate::ids::ABHORRENT_OCULUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Abhorrent Oculus: As an additional cost to cast this spell, exile six cards from your graveyard.
// Flying
// At the beginning of each opponent's upkeep, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABHORRENT_OCULUS,
        "Abhorrent Oculus",
        "{2}{U}",
        &["Eye"],
        5,
        5,
    )
    // Rules 118.3 / 601.2b: exactly six cards.
    .with_ability(Ability::AdditionalCost(Cost::exile_cards(
        ObjectFilter::card_in_graveyard().you_own(),
        6,
    )))
    .with_ability(Ability::Keyword(Keyword::Flying))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::manifest_dread(),
        )
        .with_text("At the beginning of each opponent's upkeep, manifest dread."),
    )
}
