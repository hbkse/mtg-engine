use crate::helpers::*;
use crate::ids::HARBINGER_OF_THE_HUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harbinger of the Hunt: Flying
// {2}{R}: This creature deals 1 damage to each creature without flying.
// {2}{G}: This creature deals 1 damage to each other creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBINGER_OF_THE_HUNT,
        "Harbinger of the Hunt",
        "{3}{R}{G}",
        &["Dragon"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}{R}: This creature deals 1 damage to each creature without flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .other(),
                ),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}{G}: This creature deals 1 damage to each other creature with flying."),
    )
}
