use crate::helpers::*;
use crate::ids::HERALD_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Herald of the Sun: Flying
// {3}{W}: Put a +1/+1 counter on another target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_THE_SUN,
        "Herald of the Sun",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying).other(),
            )],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("{3}{W}: Put a +1/+1 counter on another target creature with flying."),
    )
}
