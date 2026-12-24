use crate::ids::MNEMONIC_BETRAYAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mnemonic Betrayal: Exile all opponents' graveyards. You may cast spells from among those cards this turn, and mana of any type can be spent to cast them. At the beginning of the next end step, if any of those cards remain exiled, return them to their owners' graveyards.
// Exile Mnemonic Betrayal.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MNEMONIC_BETRAYAL, "Mnemonic Betrayal", "{1}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            ))
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
            // Rules 603.7c: fixed now; only those still exiled go back.
            Effect::delayed(
                DelayedAt::NextEndStep,
                Effect::PutIntoGraveyard(Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                )),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
