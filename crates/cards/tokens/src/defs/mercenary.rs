use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 1/1 red Mercenary creature token with "{T}: Target creature you control
/// gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn token() -> CardDefinition {
    creature("Mercenary", &[Color::Red], &["Mercenary"], 1, 1).with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::pump(0, 1, 0),
            )
        })
        .with_text(
            "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.",
        ),
    )
}
