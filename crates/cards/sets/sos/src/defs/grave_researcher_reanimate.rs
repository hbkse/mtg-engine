use crate::helpers::*;
use crate::ids::GRAVE_RESEARCHER_REANIMATE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Researcher: At the beginning of your upkeep, surveil 1. Then if there are three or more creature cards in your graveyard, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Reanimate: Put target creature card from a graveyard onto the battlefield under your control. You lose life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVE_RESEARCHER_REANIMATE,
        "Grave Researcher",
        "{2}{B}",
        &["Troll", "Warlock"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creature_card_in_your_graveyard()),
                            what: Aggregate::Count,
                        },
                        n: 3,
                    },
                    Effect::BecomePrepared(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, surveil 1. Then if there are three or more creature cards in your graveyard, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(GRAVE_RESEARCHER_REANIMATE, "Reanimate", "{B}").spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(Creature),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                // The card's mana value as it was in the graveyard, not the
                // permanent it became (a Clone's copy; rule 400.7).
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::CardManaValue,
                    },
                },
            ]),
        ),
    )
}
