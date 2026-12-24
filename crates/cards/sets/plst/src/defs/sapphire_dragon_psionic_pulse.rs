use crate::ids::SAPPHIRE_DRAGON_PSIONIC_PULSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sapphire Dragon: Flying
// Whenever this creature attacks or blocks, scry 2.
// // Psionic Pulse: Counter target noncreature spell. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAPPHIRE_DRAGON_PSIONIC_PULSE,
        "Sapphire Dragon",
        "{5}{U}{U}",
        &["Dragon"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever this creature attacks or blocks, scry 2."),
    )
    .with_adventure(
        CardDefinition::instant(SAPPHIRE_DRAGON_PSIONIC_PULSE, "Psionic Pulse", "{2}{U}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::noncreature_spell()], Effect::counter(0)),
    )
}
