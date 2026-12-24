use crate::helpers::*;
use crate::ids::THIEVING_VARMINT;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Thieving Varmint: Deathtouch, lifelink
// {T}, Pay 1 life: Add two mana of any one color. Spend this mana only to cast spells you don't own.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEVING_VARMINT,
        "Thieving Varmint",
        "{1}{B}",
        &["Varmint"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with(!Predicate::Owner(ControllerFilter::You))),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
