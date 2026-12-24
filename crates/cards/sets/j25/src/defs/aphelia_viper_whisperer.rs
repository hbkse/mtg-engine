use crate::helpers::*;
use crate::ids::APHELIA_VIPER_WHISPERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Aphelia, Viper Whisperer: Deathtouch
// Whenever Aphelia attacks, you may pay {1}{B/G}. If you do, create a 1/1 black Snake creature token with deathtouch.
// {4}{B}: Until end of turn, whenever one or more Gorgons and/or Snakes you control deal combat damage to a player, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHELIA_VIPER_WHISPERER,
        "Aphelia, Viper Whisperer",
        "{1}{B}",
        &["Gorgon", "Assassin"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{B/G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("j25", token_ids::SNAKE_1_1_BLACK),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever Aphelia attacks, you may pay {1}{B/G}. If you do, create a 1/1 black Snake creature token with deathtouch."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}")],
            vec![],
            // Rule 603.7b: a delayed trigger for the rest of the turn, once for damage
            // dealt at the same time (603.2c).
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true)).source(
                        ObjectFilter::permanent()
                            .subtype("Gorgon")
                            .subtype("Snake")
                            .you_control(),
                    ),
                ))),
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                        round_up: true,
                    },
                },
            ),
        )
        .with_text("{4}{B}: Until end of turn, whenever one or more Gorgons and/or Snakes you control deal combat damage to a player, that player loses half their life, rounded up."),
    )
}
