use crate::helpers::*;
use crate::ids::TECHNODROME;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Technodrome: Reach, trample
// This creature can't attack or block unless its power is 6 or greater.
// {T}, Sacrifice another artifact: Draw a card. Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TECHNODROME, "Technodrome", "{2}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Reach, Trample])
        .with_ability(self_static(
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().min_power(6),
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other(),
                    ),
                ],
                vec![],
                Effect::seq(vec![Effect::draw(1), plus_one_counter(Objects::This)]),
            )
            .with_text("{T}, Sacrifice another artifact: Draw a card. Put a +1/+1 counter on this creature."),
        )
}
