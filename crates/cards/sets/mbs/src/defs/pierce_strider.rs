use crate::helpers::*;
use crate::ids::PIERCE_STRIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Pierce Strider: When this creature enters, target opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIERCE_STRIDER,
        "Pierce Strider",
        "{4}",
        &["Phyrexian", "Construct"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            lose(3, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target opponent loses 3 life."),
    )
}
