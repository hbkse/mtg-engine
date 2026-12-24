use crate::helpers::*;
use crate::ids::OB_NIXILIS_THE_ADVERSARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ob Nixilis, the Adversary: Casualty X. The copy isn't legendary and has starting loyalty X. (As you cast this spell, you may sacrifice a creature with power X. When you do, copy this spell. The copy becomes a token.)
// +1: Each opponent loses 2 life unless they discard a card. If you control a Demon or Devil, you gain 2 life.
// −2: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
// −7: Target player draws seven cards and loses 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        OB_NIXILIS_THE_ADVERSARY,
        "Ob Nixilis, the Adversary",
        "{1}{B}{R}",
        "Nixilis",
        3,
    )
    .legendary()
    // Rules 702.153a / 107.3a / 707.9b / 306.5b.
    .with_ability(Ability::casualty_x(
        CopyExceptions {
            not_legendary: true,
            ..Default::default()
        },
        true,
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Discard { count: 1 },
                        then: None,
                        otherwise: Some(Box::new(lose(2, PlayerRef::ThatPlayer))),
                    }),
                },
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Demon").subtype("Devil"), 1),
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text("+1: Each opponent loses 2 life unless they discard a card. If you control a Demon or Devil, you gain 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("snc", token_ids::DEVIL), 1),
        )
        .with_text("−2: Create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(7),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(7),
                },
            ]),
        )
        .with_text("−7: Target player draws seven cards and loses 7 life."),
    )
}
