use crate::ids::RYUSEI_THE_FALLING_STAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Ryusei, the Falling Star: Flying
// When Ryusei dies, it deals 5 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RYUSEI_THE_FALLING_STAR,
        "Ryusei, the Falling Star",
        "{5}{R}",
        &["Dragon", "Spirit"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
                amount: Amount::Fixed(5),
            },
        )
        .with_text("When Ryusei dies, it deals 5 damage to each creature without flying."),
    )
}
