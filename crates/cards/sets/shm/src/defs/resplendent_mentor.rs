use crate::helpers::*;
use crate::ids::RESPLENDENT_MENTOR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Resplendent Mentor: White creatures you control have "{T}: You gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESPLENDENT_MENTOR,
        "Resplendent Mentor",
        "{4}{W}",
        &["Kithkin", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().color(Color::White),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        ),
    }))
}
