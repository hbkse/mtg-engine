use crate::helpers::*;
use crate::ids::ALL_HALLOWS_EVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// All Hallow's Eve: Exile All Hallow's Eve with two scream counters on it.
// At the beginning of your upkeep, if this card is exiled with a scream counter on it, remove a scream counter from it. If there are no more scream counters on it, put it into your graveyard and each player returns all creature cards from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let scream = || named("scream");
    CardDefinition::sorcery(ALL_HALLOWS_EVE, "All Hallow's Eve", "{2}{B}{B}")
        .spell(
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::This,
                counters: vec![(scream(), 2)],
                plotted: false,
                optional: false,
                if_you_do: None,
            },
        )
        .with_ability(
            Ability::triggered_in_exile(
                Trigger::your_upkeep(),
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(scream()),
                }),
                vec![],
                Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: scream(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::Not(Box::new(Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(scream()),
                        })),
                        Effect::seq(vec![
                            Effect::PutIntoGraveyard(Objects::This),
                            Effect::PutOntoBattlefield {
                                what: Objects::Matching(
                                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                                ),
                                owner_controls: true,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, if this card is exiled with a scream counter on it, remove a scream counter from it. If there are no more scream counters on it, put it into your graveyard and each player returns all creature cards from their graveyard to the battlefield."),
        )
}
