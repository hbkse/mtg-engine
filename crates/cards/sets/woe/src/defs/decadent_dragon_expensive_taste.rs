use crate::helpers::*;
use crate::ids::DECADENT_DRAGON_EXPENSIVE_TASTE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::{Flying, Trample};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Decadent Dragon: Flying, trample
// Whenever this creature attacks, create a Treasure token.
// // Expensive Taste: Exile the top two cards of target opponent's library face down. You may look at and play those cards for as long as they remain exiled. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECADENT_DRAGON_EXPENSIVE_TASTE,
        "Decadent Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
        )
        .with_text("Whenever this creature attacks, create a Treasure token."),
    )
    .with_adventure(
        CardDefinition::instant(DECADENT_DRAGON_EXPENSIVE_TASTE, "Expensive Taste", "{2}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(2)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            ),
    )
}
