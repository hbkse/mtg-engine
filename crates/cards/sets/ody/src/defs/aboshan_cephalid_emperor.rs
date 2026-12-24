use crate::helpers::*;
use crate::ids::ABOSHAN_CEPHALID_EMPEROR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aboshan, Cephalid Emperor: Tap an untapped Octopus you control: Tap target permanent.
// {U}{U}{U}: Tap all creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABOSHAN_CEPHALID_EMPEROR,
        "Aboshan, Cephalid Emperor",
        "{4}{U}{U}",
        &["Octopus", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent().subtype("Octopus").you_control(),
                1,
            )],
            vec![TargetSpec::permanent()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Tap an untapped Octopus you control: Tap target permanent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}{U}")],
            vec![],
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            )),
        )
        .with_text("{U}{U}{U}: Tap all creatures without flying."),
    )
}
