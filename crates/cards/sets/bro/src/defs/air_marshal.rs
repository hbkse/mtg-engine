use crate::helpers::*;
use crate::ids::AIR_MARSHAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Air Marshal: {3}: Target Soldier gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AIR_MARSHAL,
        "Air Marshal",
        "{1}{U}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Soldier"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{3}: Target Soldier gains flying until end of turn."),
    )
}
