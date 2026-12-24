use crate::ids::DREAMBORN_MUSE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dreamborn Muse: At the beginning of each player's upkeep, that player mills X cards, where X is the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMBORN_MUSE,
        "Dreamborn Muse",
        "{2}{U}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().triggering_player_controls()),
                    what: Aggregate::Count,
                },
            },
        )
        .with_text("At the beginning of each player's upkeep, that player mills X cards, where X is the number of cards in their hand."),
    )
}
