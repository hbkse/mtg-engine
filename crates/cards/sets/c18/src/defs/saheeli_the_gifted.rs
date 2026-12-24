use crate::helpers::*;
use crate::ids::SAHEELI_THE_GIFTED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Saheeli, the Gifted: +1: Create a 1/1 colorless Servo artifact creature token.
// +1: The next spell you cast this turn has affinity for artifacts. (It costs {1} less to cast for each artifact you control as you cast it.)
// −7: For each artifact you control, create a token that's a copy of it. Those tokens gain haste. Exile those tokens at the beginning of the next end step.
// Saheeli, the Gifted can be your commander.
pub fn card() -> CardDefinition {
    // Which deck it may command (rule 903.3) is no part of a game.

    let your_artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::planeswalker(SAHEELI_THE_GIFTED, "Saheeli, the Gifted", "{2}{U}{R}", "Saheeli", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(1, vec![], Effect::create_tokens(token("c18", token_ids::SERVO), 1))
            .with_text("+1: Create a 1/1 colorless Servo artifact creature token."),
        )
        .with_ability(
            Ability::loyalty(1, vec![], Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::Affinity(your_artifacts())),
            })
            .with_text("+1: The next spell you cast this turn has affinity for artifacts."),
        )
        .with_ability(
            Ability::loyalty(-7, vec![], Effect::seq(vec![
                token_copy(Objects::Matching(your_artifacts()), CopyExceptions::default()).named("created"),
                gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                // Rule 603.7c: the tokens created here.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]))
            .with_text("−7: For each artifact you control, create a token that's a copy of it. Those tokens gain haste. Exile those tokens at the beginning of the next end step."),
        )
}
