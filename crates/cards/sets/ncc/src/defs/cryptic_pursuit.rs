use crate::helpers::*;
use crate::ids::CRYPTIC_PURSUIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cryptic Pursuit: Whenever you cast an instant or sorcery spell from your hand, manifest the top card of your library. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever a face-down creature you control dies, exile it if it's an instant or sorcery card. You may cast that card until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRYPTIC_PURSUIT, "Cryptic Pursuit", "{2}{U}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().cast_from_hand()),
                vec![],
                Effect::manifest_top(1),
            )
            .with_text("Whenever you cast an instant or sorcery spell from your hand, manifest the top card of your library."),
        )
        .with_ability(
            Ability::triggered(
                // Judged as it last existed: face down (603.10a).
                Trigger::dies(creatures_you_control().face_down(true)),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        instant_or_sorcery_in_graveyard().with(Predicate::Is(Objects::Triggering)),
                    ))
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Whenever a face-down creature you control dies, exile it if it's an instant or sorcery card. You may cast that card until the end of your next turn."),
        )
}
