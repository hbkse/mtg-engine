use crate::helpers::*;
use crate::ids::CATALYST_ELEMENTAL;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Red;

// Catalyst Elemental: Sacrifice this creature: Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATALYST_ELEMENTAL,
        "Catalyst Elemental",
        "{2}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeThis],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red, Red]),
            restriction: None,
            rider: None,
            persistent: false,
        },
    ))
}
