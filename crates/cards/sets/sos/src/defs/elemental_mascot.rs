use crate::helpers::*;
use crate::ids::ELEMENTAL_MASCOT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Elemental Mascot: Flying, vigilance
// Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn. If five or more mana was spent to cast that spell, exile the top card of your library. You may play that card until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELEMENTAL_MASCOT, "Elemental Mascot", "{1}{U}{R}", &["Elemental", "Bird"], 1, 4)
        .with_keywords(&[Flying, Vigilance])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::when(
                        five_or_more_mana_spent(Objects::Triggering),
                        Effect::seq(vec![
                            Effect::exile(Objects::TopOfLibrary {
                                of: PlayerRef::Controller,
                                count: Box::new(Amount::Fixed(1)),
                            }).named("exiled"),
                            Effect::MayPlay {
                                what: Objects::named("exiled"),
                                choose: None,
                                until: PlayUntil::EndOfYourNextTurn,
                                free: false,
                                cast_only: false,
                                terms: PlayTerms::default(),
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn. If five or more mana was spent to cast that spell, exile the top card of your library. You may play that card until the end of your next turn."),
        )
}
