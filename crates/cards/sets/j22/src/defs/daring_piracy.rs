use crate::helpers::*;
use crate::ids::DARING_PIRACY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Daring Piracy: At the beginning of combat on your turn, create a 1/1 red Pirate creature token with menace and haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DARING_PIRACY, "Daring Piracy", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(
                    CardDefinition::creature_token("Pirate", &[Color::Red], &["Pirate"], 1, 1)
                        .with_keywords(&[Keyword::Menace, Keyword::Haste]),
                    1,
                )
                .named("created"),
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 red Pirate creature token with menace and haste. Exile it at the beginning of the next end step."),
    )
}
