use crate::helpers::*;
use crate::ids::AIR_SERVANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Air Servant: Flying
// {2}{U}: Tap target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AIR_SERVANT, "Air Servant", "{4}{U}", &["Elemental"], 4, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{2}{U}"))],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Flying),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{2}{U}: Tap target creature with flying."),
        )
}
