use crate::helpers::*;
use crate::ids::INVESTIGATORS_JOURNAL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Investigator's Journal: This artifact enters with a number of suspect counters on it equal to the greatest number of creatures a player controls.
// {2}, {T}, Remove a suspect counter from this artifact: Draw a card.
// {2}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INVESTIGATORS_JOURNAL, "Investigator's Journal", "{2}")
        .with_subtypes(&["Book", "Clue"])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("suspect"),
            count: Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
            },
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("suspect"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Remove a suspect counter from this artifact: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice this artifact: Draw a card."),
        )
}
