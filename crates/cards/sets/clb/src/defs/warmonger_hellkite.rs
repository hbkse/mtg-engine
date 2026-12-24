use crate::helpers::*;
use crate::ids::WARMONGER_HELLKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warmonger Hellkite: Flying
// All creatures attack each combat if able.
// {1}{R}: Attacking creatures get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARMONGER_HELLKITE,
        "Warmonger Hellkite",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().attacking()),
                1,
                0,
            ),
        )
        .with_text("{1}{R}: Attacking creatures get +1/+0 until end of turn."),
    )
}
