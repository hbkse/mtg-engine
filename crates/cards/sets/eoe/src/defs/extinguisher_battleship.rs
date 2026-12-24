use crate::ids::EXTINGUISHER_BATTLESHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extinguisher Battleship: When this Spacecraft enters, destroy target noncreature permanent. Then this Spacecraft deals 4 damage to each creature.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 5+.)
// 5+ | Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXTINGUISHER_BATTLESHIP, "Extinguisher Battleship", "{8}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(10, 10)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().not_type(CardType::Creature),
                )],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Fixed(4),
                    },
                ]),
            )
            .with_text("When this Spacecraft enters, destroy target noncreature permanent. Then this Spacecraft deals 4 damage to each creature."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            5,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Trample),
            ],
            true,
        )
}
