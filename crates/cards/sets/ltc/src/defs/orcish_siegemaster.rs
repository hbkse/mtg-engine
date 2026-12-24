use crate::helpers::*;
use crate::ids::ORCISH_SIEGEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Orcish Siegemaster: Trample
// Other Orcs and Goblins you control have trample.
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCISH_SIEGEMASTER, "Orcish Siegemaster", "{2}{R}", &["Orc", "Soldier"], 0, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .you_control()
                .with(Predicate::Subtype(strings(&["Orc", "Goblin"])))
                .other(),
            Keyword::Trample,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control."),
        )
}
