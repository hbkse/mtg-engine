use crate::helpers::*;
use crate::ids::CINDERHEART_GIANT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cinderheart Giant: Trample
// When this creature dies, it deals 7 damage to a creature an opponent controls chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDERHEART_GIANT,
        "Cinderheart Giant",
        "{5}{R}{R}",
        &["Giant", "Berserker"],
        7,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(opponents_creature()),
                filter: opponents_creature(),
                count: 1,
            }.named("chosen"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().among(Objects::named("chosen"))),
                amount: Amount::Fixed(7),
            },
        ]))
        .with_text("When this creature dies, it deals 7 damage to a creature an opponent controls chosen at random."),
    )
}
