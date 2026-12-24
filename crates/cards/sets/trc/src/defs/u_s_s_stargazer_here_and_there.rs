use crate::helpers::*;
use crate::ids::U_S_S_STARGAZER_HERE_AND_THERE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// U.S.S. Stargazer, Here and There: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying
// Picard Maneuver — Whenever U.S.S. Stargazer attacks, create a tapped and attacking 4/3 colorless Spacecraft Illusion artifact creature token with flying. Exile that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(U_S_S_STARGAZER_HERE_AND_THERE, "U.S.S. Stargazer, Here and There", "{3}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 3)

        .with_ability(Ability::station())
        .station_symbol(
            6,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::seq(vec![
                        Effect::create_tokens(token("trc", token_ids::SPACECRAFT_ILLUSION), 1)
                            .tokens_tapped()
                            .named("created"),
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                        Effect::delayed(
                            DelayedAt::EndOfCombat,
                            Effect::exile(Objects::named("created")),
                        ),
                    ]),
                )
                .with_text("Picard Maneuver — Whenever U.S.S. Stargazer attacks, create a tapped and attacking 4/3 colorless Spacecraft Illusion artifact creature token with flying. Exile that token at end of combat."),
            ],
            true,
        )
}
