use crate::helpers::*;
use crate::ids::KOTIS_SIBSIG_CHAMPION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Kotis, Sibsig Champion: Once during each of your turns, you may cast a creature spell from your graveyard by exiling three other cards from your graveyard in addition to paying its other costs.
// Whenever one or more creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put two +1/+1 counters on Kotis.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOTIS_SIBSIG_CHAMPION, "Kotis, Sibsig Champion", "{B}{G}{U}", &["Zombie", "Warrior"], 3, 3)
        .legendary()
        // Rules 601.3, 601.2b, 118.8: once during each of your turns, with an
        // additional cost. The card being cast has left the graveyard as the
        // cost is paid (601.2a, 601.2h).
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: creature_card_in_your_graveyard(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![Cost::ExileAnyNumber {
                filter: ObjectFilter::card_in_graveyard().you_own(),
                together: vec![
                    Together::AtLeast(Amount::Fixed(3)),
                    Together::AtMost(Amount::Fixed(3)),
                ],
            }],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::OneOrMore(
                        EventFilter::enters(creatures_you_control())
                            .with(EventPredicate::From(FilterZone::Graveyard)),
                    ),
                    Trigger::OneOrMore(EventFilter::enters(
                        creatures_you_control().cast_from(FilterZone::Graveyard),
                    )),
                ]),
                vec![],
                plus_one(Objects::This, 2),
            )
            .with_text("Whenever one or more creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put two +1/+1 counters on Kotis."),
        )
}
