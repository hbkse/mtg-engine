//! Encore (rule 702.141): "Encore [cost]" means "[Cost], Exile this card
//! from your graveyard: For each opponent, create a token that's a copy of
//! this card that attacks that opponent this turn if able. The tokens gain
//! haste. Sacrifice them at the beginning of the next end step. Activate
//! only as a sorcery" (702.141a).
//!
//! A keyword that is an activated ability functioning from the graveyard
//! (`Ability::Encore`, whose form comes from [`activated_form`] through the
//! extension point `mechanics::activated_form`), like embalm. Its effect is
//! existing vocabulary. Granted, its cost may be the card's mana cost or its
//! mana value (`KeywordCost`).

use crate::ability::{Ability, ActivatedAbility, CopyExceptions, Cost, Keyword, KeywordCost};
use crate::ability::{Restriction, Who};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::mana::ManaCost;
use crate::state::{ContinuousEffectKind, DelayedAt};

impl Ability {
    /// Encore [cost] (rule 702.141a).
    pub fn encore(cost: &str) -> Ability {
        Ability::Encore(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad encore cost"),
        ))
    }

    /// "[It] gains encore. The encore cost is equal to its mana cost"
    /// (rule 702.141a, as a granted ability).
    pub fn encore_equal_to_mana_cost() -> Ability {
        Ability::Encore(KeywordCost::ItsManaCost)
    }
}

/// Rule 702.141a: the activated ability encore stands for, on `card` (its
/// characteristics now, for a cost that depends on them).
pub fn activated_form(ability: &Ability, card: &CardDefinition) -> Option<ActivatedAbility> {
    let Ability::Encore(cost) = ability else {
        return None;
    };
    // Rule 118.6: no mana cost, no payable encore cost.
    let mana = cost.for_card(card)?;
    Some(ActivatedAbility {
        text: Some(format!("Encore {mana}")),
        sorcery_speed: true,
        from_graveyard: true,
        ..ActivatedAbility::new(vec![Cost::Mana(mana), Cost::ExileThis], vec![], effect())
    })
}

fn effect() -> Effect {
    let tokens = || Objects::named("created");
    Effect::seq(vec![
        // "For each opponent": one opponent, so one token (or as many as a
        // replacement makes of it), and "that opponent" is the opponent of
        // the ability's controller.
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: Some(PlayerRef::Controller),
                    except: CopyExceptions::default(),
                    tapped: false,
                }
                .named("created"),
            ),
        },
        // Rule 508.1d: a requirement for this turn.
        Effect::restrict(
            tokens(),
            Restriction::attacks_player_this_turn_if_able(Who::Opponent),
        ),
        // No stated duration (611.2a).
        Effect::Continuous {
            what: tokens(),
            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
            until_end_of_turn: false,
        },
        // Rule 603.7c: "them" are the tokens created.
        Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(tokens())),
    ])
}
