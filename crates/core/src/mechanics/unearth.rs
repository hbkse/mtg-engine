//! Unearth (rule 702.84): "Unearth [cost]" means "[Cost]: Return this card
//! from your graveyard to the battlefield. It gains haste. Exile it at the
//! beginning of the next end step. If it would leave the battlefield, exile
//! it instead of putting it anywhere else. Activate only as a sorcery."
//! (702.84a).
//!
//! A keyword that is an activated ability functioning while the card is in
//! a graveyard (`Ability::Unearth`, whose form comes from [`activated_form`]
//! through the extension point `mechanics::activated_form`), like embalm.
//! Its effect is existing vocabulary: the card is put onto the battlefield,
//! the permanent it becomes gains haste and "if it would leave the
//! battlefield, exile it instead" with no stated duration (both end as it
//! leaves, 611.2a / 400.7), and a delayed triggered ability exiles it at
//! the beginning of the next end step (603.7). A static ability may grant
//! unearth to cards in a graveyard (613.1f: "each artifact card in your
//! graveyard has unearth {1}{B}{R}"); "if it has unearth" is
//! `Predicate::WithKeywordAbility(KeywordAbility::Unearth)`.

use crate::ability::{Ability, ActivatedAbility, Cost, Keyword, KeywordCost};
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects};
use crate::i18n::tr;
use crate::mana::ManaCost;
use crate::state::{ContinuousEffectKind, DelayedAt};

impl Ability {
    /// Unearth [cost] (rule 702.84a).
    pub fn unearth(cost: &str) -> Ability {
        Ability::Unearth(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad unearth cost"),
        ))
    }

    /// "Unearth—[costs]" (rule 702.84a), where the cost isn't only mana.
    pub fn unearth_with(costs: Vec<Cost>) -> Ability {
        Ability::UnearthWith(costs)
    }
}

/// Rule 702.84a: the activated ability unearth stands for, on `card` (its
/// characteristics now, for a cost equal to its mana cost).
pub fn activated_form(ability: &Ability, card: &CardDefinition) -> Option<ActivatedAbility> {
    let (costs, text) = match ability {
        Ability::Unearth(cost) => {
            // Rule 118.6: no mana cost, no payable unearth cost.
            let mana = cost.for_card(card)?;
            let text = format!("Unearth {mana}");
            (vec![Cost::Mana(mana)], text)
        }
        Ability::UnearthWith(costs) => {
            let list = crate::queries::describe::costs_list(costs);
            (costs.clone(), tr!("ability-unearth-with", costs = list))
        }
        _ => return None,
    };
    Some(ActivatedAbility {
        text: Some(text),
        sorcery_speed: true,
        from_graveyard: true,
        ..ActivatedAbility::new(costs, vec![], effect())
    })
}

/// Rule 702.84a: "Return this card from your graveyard to the battlefield.
/// It gains haste. Exile it at the beginning of the next end step. If it
/// would leave the battlefield, exile it instead of putting it anywhere
/// else."
fn effect() -> Effect {
    Effect::seq(vec![
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        }
        .named("entered"),
        // "It gains haste": no stated duration, so as long as it stays on
        // the battlefield (611.2a, 400.7).
        Effect::Continuous {
            what: Objects::named("entered"),
            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
            until_end_of_turn: false,
        },
        // Rule 614.1a: a replacement effect on the permanent it became.
        Effect::exile_instead_of_leaving(Objects::named("entered")),
        // Rules 603.7a / 603.7c: the delayed ability follows the permanent
        // it returned (the objects the previous instruction moved).
        Effect::delayed(
            DelayedAt::NextEndStep,
            Effect::exile(Objects::named("entered")),
        ),
    ])
}
