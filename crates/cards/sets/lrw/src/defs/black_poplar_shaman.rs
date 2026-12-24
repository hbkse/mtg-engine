use crate::helpers::*;
use crate::ids::BLACK_POPLAR_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Black Poplar Shaman: {2}{B}: Regenerate target Treefolk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_POPLAR_SHAMAN,
        "Black Poplar Shaman",
        "{2}{B}",
        &["Treefolk", "Shaman"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Treefolk"),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{2}{B}: Regenerate target Treefolk."),
    )
}
