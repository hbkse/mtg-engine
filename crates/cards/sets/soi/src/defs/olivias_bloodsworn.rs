use crate::helpers::*;
use crate::ids::OLIVIAS_BLOODSWORN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Olivia's Bloodsworn: Flying
// This creature can't block.
// {R}: Target Vampire gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLIVIAS_BLOODSWORN,
        "Olivia's Bloodsworn",
        "{1}{B}",
        &["Vampire", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vampire"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{R}: Target Vampire gains haste until end of turn."),
    )
}
