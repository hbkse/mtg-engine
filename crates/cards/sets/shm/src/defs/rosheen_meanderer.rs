use crate::ids::ROSHEEN_MEANDERER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

// Rosheen Meanderer: {T}: Add {C}{C}{C}{C}. Spend this mana only on costs that contain {X}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSHEEN_MEANDERER,
        "Rosheen Meanderer",
        "{3}{R/G}",
        &["Giant", "Shaman"],
        4,
        4,
    )
    .legendary()
    // Rules 605.1a / 106.6 / 107.3.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless; 4]),
                restriction: Some(ManaRestriction::only_costs_with_x()),
                rider: None,
                persistent: false,
            },
        )
    }))
}
