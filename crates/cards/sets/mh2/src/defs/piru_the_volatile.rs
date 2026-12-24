use crate::helpers::cost;
use crate::ids::PIRU_THE_VOLATILE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Piru, the Volatile: Flying, lifelink
// At the beginning of your upkeep, sacrifice Piru unless you pay {R}{W}{B}.
// When Piru dies, it deals 7 damage to each nonlegendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIRU_THE_VOLATILE,
        "Piru, the Volatile",
        "{2}{R}{R}{W}{W}{B}{B}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}{W}{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice Piru unless you pay {R}{W}{B}."),
    )
    .with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().not_supertype(Supertype::Legendary)),
            amount: Amount::Fixed(7),
        })
        .with_text("When Piru dies, it deals 7 damage to each nonlegendary creature."),
    )
}
