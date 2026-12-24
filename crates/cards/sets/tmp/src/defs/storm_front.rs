use crate::helpers::*;
use crate::ids::STORM_FRONT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Storm Front: {G}{G}: Tap target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORM_FRONT, "Storm Front", "{G}").with_ability(
        Ability::activated(
            vec![mana("{G}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{G}{G}: Tap target creature with flying."),
    )
}
