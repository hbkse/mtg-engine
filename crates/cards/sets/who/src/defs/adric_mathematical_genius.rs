use crate::helpers::mana;
use crate::ids::ADRIC_MATHEMATICAL_GENIUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Adric, Mathematical Genius: {2}{U}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy.
// Ultimate Sacrifice — {1}{U}, Sacrifice Adric: Counter target activated or triggered ability.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADRIC_MATHEMATICAL_GENIUS, "Adric, Mathematical Genius", "{1}{U}", &["Human", "Artificer"], 1, 1)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::Tap],
                vec![TargetSpec::own_stack_ability(false)],
                Effect::CopyAbility { target: Objects::Target(0) },
            )
            .with_text("{2}{U}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::SacrificeThis],
                vec![TargetSpec::stack_ability()],
                Effect::counter(0),
            )
            .with_text("Ultimate Sacrifice — {1}{U}, Sacrifice Adric: Counter target activated or triggered ability."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
