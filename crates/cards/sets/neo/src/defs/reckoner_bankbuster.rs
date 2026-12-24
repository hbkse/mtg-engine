use crate::helpers::*;
use crate::ids::RECKONER_BANKBUSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Reckoner Bankbuster: This Vehicle enters with three charge counters on it.
// {2}, {T}, Remove a charge counter from this Vehicle: Draw a card. Then if there are no charge counters on this Vehicle, create a Treasure token and a 1/1 colorless Pilot creature token with "This token crews Vehicles as though its power were 2 greater."
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RECKONER_BANKBUSTER, "Reckoner Bankbuster", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: CounterKind::Named("charge".into()),
                        count: 1,
                    },
                ],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("charge")),
                            },
                            n: 0,
                        },
                        Effect::create_together(vec![
                            Effect::create_tokens(token("neo", token_ids::TREASURE), 1),
                            Effect::create_tokens(
                                token(
                                    "neo",
                                    token_ids::PILOT_1_1_COLORLESS_THIS_CREATURE_CREWS_VEHICLES,
                                ),
                                1,
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("{2}, {T}, Remove a charge counter from this Vehicle: Draw a card. Then if there are no charge counters on this Vehicle, create a Treasure token and a 1/1 colorless Pilot creature token with \"This token crews Vehicles as though its power were 2 greater.\""),
        )
        .with_ability(Ability::crew(3))
}
