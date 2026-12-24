use crate::ids::SCATHING_SHADELOCK_VENOMOUS_WORDS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Scathing Shadelock: At the beginning of your first main phase, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Venomous Words: Target creature you control gets +2/+0 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCATHING_SHADELOCK_VENOMOUS_WORDS,
        "Scathing Shadelock",
        "{4}{B}",
        &["Snake", "Warlock"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of your first main phase, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(SCATHING_SHADELOCK_VENOMOUS_WORDS, "Venomous Words", "{B}").spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
            ]),
        ),
    )
}
