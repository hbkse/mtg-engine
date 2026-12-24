use crate::helpers::*;
use crate::ids::RIPTIDE_CHRONOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riptide Chronologist: {U}, Sacrifice this creature: Untap all creatures of the creature type of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_CHRONOLOGIST,
        "Riptide Chronologist",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::Untap(Objects::Matching(ObjectFilter::creature().chosen_type())),
            ]),
        )
        .with_text("{U}, Sacrifice this creature: Untap all creatures of the creature type of your choice."),
    )
}
