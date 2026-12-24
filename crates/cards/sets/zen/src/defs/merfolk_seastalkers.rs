use crate::helpers::*;
use crate::ids::MERFOLK_SEASTALKERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merfolk Seastalkers: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// {2}{U}: Tap target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SEASTALKERS,
        "Merfolk Seastalkers",
        "{3}{U}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}{U}: Tap target creature without flying."),
    )
}
