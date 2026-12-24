use crate::helpers::*;
use crate::ids::BLIGHTWING_BANDIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Blightwing Bandit: Flying, deathtouch
// Whenever you cast your first spell during each opponent's turn, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast it.
pub fn card() -> CardDefinition {
    // "That player" is the opponent whose turn it is.
    let top_card = || Objects::TopOfLibrary {
        of: PlayerRef::ActivePlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        BLIGHTWING_BANDIT,
        "Blightwing Bandit",
        "{3}{B}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top_card(),
                    player: PlayerRef::Controller,
                },
                Effect::ExileFaceDown(top_card()).named("exiled"),
                // Ruling: you may look at the exiled card, even once this
                // creature has left the battlefield.
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast it."),
    )
}
