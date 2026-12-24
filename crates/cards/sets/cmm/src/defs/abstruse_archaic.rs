use crate::helpers::*;
use crate::ids::ABSTRUSE_ARCHAIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Abstruse Archaic: Vigilance
// {1}, {T}: Copy target activated or triggered ability you control from a colorless source. You may choose new targets for the copy. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABSTRUSE_ARCHAIC, "Abstruse Archaic", "{4}", &["Avatar"], 3, 4)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                // Rule 113.7a: the source in whatever zone it is, or as it
                // last existed.
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::You)
                        .from_source(ObjectFilter::in_zone(FilterZone::Any).colorless()),
                )],
                Effect::CopyAbility {
                    target: Objects::Target(0),
                },
            )
            .with_text("{1}, {T}: Copy target activated or triggered ability you control from a colorless source. You may choose new targets for the copy."),
        )
}
