use crate::helpers::*;
use crate::ids::SACRED_WHITE_DEER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sacred White Deer: {3}{G}, {T}: You gain 4 life. Activate only if you control a Yanggu planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACRED_WHITE_DEER,
        "Sacred White Deer",
        "{1}{G}",
        &["Elk"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(control_at_least(planeswalker().subtype("Yanggu"), 1)),
            ..ActivatedAbility::new(
                vec![mana("{3}{G}"), Cost::Tap],
                vec![],
                Effect::gain_life(4),
            )
        })
        .with_text(
            "{3}{G}, {T}: You gain 4 life. Activate only if you control a Yanggu planeswalker.",
        ),
    )
}
