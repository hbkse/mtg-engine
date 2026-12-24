use crate::helpers::*;
use crate::ids::TELLER_OF_TALES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Teller of Tales: Flying
// Whenever you cast a Spirit or Arcane spell, you may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TELLER_OF_TALES,
        "Teller of Tales",
        "{3}{U}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text(
            "Whenever you cast a Spirit or Arcane spell, you may tap or untap target creature.",
        ),
    )
}
