use crate::helpers::*;
use crate::ids::BEARER_OF_MEMORY;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bearer of Memory: {5}{G}: Put a +1/+1 counter on target enchantment creature. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEARER_OF_MEMORY,
        "Bearer of Memory",
        "{2}{G}",
        &["Human", "Monk"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(mtg_engine_core::target::Predicate::Type(vec![
                    CardType::Enchantment,
                ])),
            )],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Trample),
            ]),
        )
        .with_text("{5}{G}: Put a +1/+1 counter on target enchantment creature. It gains trample until end of turn."),
    )
}
