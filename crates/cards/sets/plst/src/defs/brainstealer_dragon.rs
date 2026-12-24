use crate::helpers::*;
use crate::ids::BRAINSTEALER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity, That,
};
use mtg_engine_core::target::ControllerFilter;

// Brainstealer Dragon: Flying
// At the beginning of your end step, exile the top card of each opponent's library. You may play those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.
// Whenever a nonland permanent an opponent owns enters the battlefield under your control, they lose life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAINSTEALER_DRAGON, "Brainstealer Dragon", "{5}{B}{B}", &["Dragon", "Horror"], 6, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("At the beginning of your end step, exile the top card of each opponent's library. You may play those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                nonland_permanent()
                    .you_control()
                    .owned_by(ControllerFilter::Opponent),
            ),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::OwnerOf(That::Triggering),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever a nonland permanent an opponent owns enters the battlefield under your control, they lose life equal to its mana value."),
    )
}
