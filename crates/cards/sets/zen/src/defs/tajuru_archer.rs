use crate::helpers::*;
use crate::ids::TAJURU_ARCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tajuru Archer: Whenever this creature or another Ally you control enters, you may have this creature deal damage to target creature with flying equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_ARCHER,
        "Tajuru Archer",
        "{2}{G}",
        &["Elf", "Archer", "Ally"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::permanent().you_control().subtype("Ally")),
                }),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have this creature deal damage to target creature with flying equal to the number of Allies you control."),
    )
}
