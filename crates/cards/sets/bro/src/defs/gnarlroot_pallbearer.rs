use crate::helpers::*;
use crate::ids::GNARLROOT_PALLBEARER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gnarlroot Pallbearer: Trample
// When this creature enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLROOT_PALLBEARER,
        "Gnarlroot Pallbearer",
        "{4}{G}{G}",
        &["Treefolk", "Druid"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creature_card_in_your_graveyard()),
                toughness: count(creature_card_in_your_graveyard()),
            },
        )
        .with_text("When this creature enters, target creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard."),
    )
}
