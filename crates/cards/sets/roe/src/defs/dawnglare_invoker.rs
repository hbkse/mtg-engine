use crate::helpers::*;
use crate::ids::DAWNGLARE_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dawnglare Invoker: Flying
// {8}: Tap all creatures target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNGLARE_INVOKER,
        "Dawnglare Invoker",
        "{2}{W}",
        &["Kor", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![TargetSpec::player()],
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        )
        .with_text("{8}: Tap all creatures target player controls."),
    )
}
