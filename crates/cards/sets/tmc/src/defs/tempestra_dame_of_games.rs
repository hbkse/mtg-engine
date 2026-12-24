use crate::helpers::*;
use crate::ids::TEMPESTRA_DAME_OF_GAMES;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tempestra, Dame of Games: {2}{R}, {T}, Sacrifice an artifact: Create a token that's a copy of another target creature you control, except it isn't legendary. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPESTRA_DAME_OF_GAMES,
        "Tempestra, Dame of Games",
        "{1}{R}",
        &["Elemental", "Illusion"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    },
                )
                .named("created"),
                gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("{2}{R}, {T}, Sacrifice an artifact: Create a token that's a copy of another target creature you control, except it isn't legendary. It gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
