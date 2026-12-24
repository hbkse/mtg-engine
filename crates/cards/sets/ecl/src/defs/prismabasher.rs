use crate::helpers::*;
use crate::ids::PRISMABASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Prismabasher: Trample
// Vivid — When this creature enters, up to X target creatures you control get +X/+X until end of turn, where X is the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRISMABASHER,
        "Prismabasher",
        "{4}{G}{G}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control()).up_to(vivid())],
            Effect::Pump {
                what: Objects::EachTarget,
                power: vivid(),
                toughness: vivid(),
            },
        )
        .with_text("Vivid — When this creature enters, up to X target creatures you control get +X/+X until end of turn, where X is the number of colors among permanents you control."),
    )
}
