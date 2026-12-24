use crate::helpers::*;
use crate::ids::ALI_BABA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ali Baba: {R}: Tap target Wall.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALI_BABA, "Ali Baba", "{R}", &["Human", "Rogue"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{R}: Tap target Wall."),
    )
}
