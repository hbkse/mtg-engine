use crate::helpers::*;
use crate::ids::NEXOS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Nexos: Strategic Coordinator — Basic lands you control have "{T}: Add {C}{C}. Spend this mana only on costs that contain {X}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEXOS,
        "Nexos",
        "{1}{G}",
        &["Human", "Tyranid", "Advisor"],
        2,
        2,
    )
    .with_ability(have(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
            .you_control(),
        // Rules 106.6 / 107.3.
        mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]),
                restriction: Some(ManaRestriction::only_costs_with_x()),
                rider: None,
                persistent: false,
            },
        ),
    ))
}
