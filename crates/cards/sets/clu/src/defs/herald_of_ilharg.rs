use crate::helpers::*;
use crate::ids::HERALD_OF_ILHARG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Herald of Ilharg: Trample
// Whenever you cast a creature spell, put two +1/+1 counters on this creature. If that spell has mana value 5 or greater, this creature deals damage equal to the number of counters on it to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERALD_OF_ILHARG, "Herald of Ilharg", "{2}{R}{G}", &["Boar", "Beast"], 3, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::seq(vec![
                    plus_one(Objects::This, 2),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::in_zone(FilterZone::Any).min_mana_value(5),
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            // Rule 608.2h: as it last existed, if it's gone.
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::TotalCounters,
                            },
                        },
                    ),
                ]),
            )
            .with_text("Whenever you cast a creature spell, put two +1/+1 counters on this creature. If that spell has mana value 5 or greater, this creature deals damage equal to the number of counters on it to each opponent."),
        )
}
