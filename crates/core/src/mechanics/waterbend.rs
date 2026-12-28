//! Waterbend (keyword action 701.67): a cost whose generic mana may be paid
//! by tapping artifacts and creatures.
//!
//! Rule 701.67a: "Waterbend [cost]" means "Pay [cost]. For each generic mana
//! in that cost, you may tap an untapped artifact or creature you control
//! rather than pay that mana." It's a cost part, `Cost::Waterbend`: in an
//! activated ability's cost ("Waterbend {3}: ..."), or a spell's additional
//! cost (`Ability::AdditionalCost`, "as an additional cost to cast this
//! spell, waterbend {X}"), whose mana joins the total cost. The permanents
//! tapped are named in the payment (`AdditionalCost::Waterbend`) and
//! checked and tapped by the engine's tap-to-pay machinery
//! (`engine::tap_to_pay`, shared with convoke and improvise); rule 701.67b:
//! they pay only for the waterbend cost's generic mana, even within a
//! larger total cost. "As an additional cost to cast this spell, you may
//! waterbend [cost]" is an optional additional cost (118.8b,
//! `Ability::OptionalAdditionalCost`), "if this spell's additional cost was
//! paid" `Condition::AdditionalCostPaid`. Paid as an effect resolves ("unless you waterbend
//! {2}", "ward—waterbend {4}", rule 118.12), it's `ResolutionCost::Waterbend`,
//! asked with `EffectChoice::PayCost` (`waterbend`) and answered with the
//! permanents in the `PayCost` action's payment. Rule 701.67c: paying a
//! waterbend cost, however it's paid, is waterbending (`GameEvent::Bent`).
//! An effect may let a card be cast by waterbending {X}, X its mana value,
//! rather than paying its mana cost (118.9, `PlayTerms::waterbend_for_mana_value`,
//! `AlternativeCost::WaterbendManaValue`).

use crate::ability::{Ability, Cost};
use crate::card::CardDefinition;
use crate::effect::ResolutionCost;
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::mana::ManaCost;
use crate::state::GameState;

impl ResolutionCost {
    /// "Waterbend [cost]" paid as an effect resolves (rules 701.67a,
    /// 118.12): "unless you waterbend {2}", "ward—waterbend {4}".
    pub fn waterbend(mana: &str) -> ResolutionCost {
        ResolutionCost::Waterbend {
            mana: ManaCost::parse(mana).expect("valid waterbend cost"),
        }
    }
}

impl Cost {
    /// "Waterbend [cost]" (rule 701.67a).
    pub fn waterbend(mana: &str) -> Cost {
        Cost::Waterbend(ManaCost::parse(mana).expect("valid waterbend cost"))
    }
}

/// The waterbend costs among a spell's additional costs (rule 118.8),
/// its optional one ("you may waterbend {6}", 118.8b) when `optional_paid`.
pub(crate) fn spell_waterbend_costs(def: &CardDefinition, optional_paid: bool) -> Vec<ManaCost> {
    def.abilities
        .iter()
        .filter_map(|a| match a {
            Ability::AdditionalCost(Cost::Waterbend(m)) => Some(m.clone()),
            Ability::OptionalAdditionalCost(Cost::Waterbend(m)) if optional_paid => Some(m.clone()),
            _ => None,
        })
        .collect()
}

/// Rules 118.9 / 701.67a / 202.3e: "waterbend {X} rather than pay its mana
/// cost, where X is its mana value": {X} counts the mana value, an X in the
/// card's mana cost being the value chosen for it.
pub fn mana_value_cost(def: &CardDefinition) -> ManaCost {
    let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
    let mut symbols = vec![];
    if def.mana_value() > 0 {
        symbols.push(crate::mana::ManaSymbol::Generic(def.mana_value()));
    }
    symbols.extend((0..x_count).map(|_| crate::mana::ManaSymbol::X));
    ManaCost::from(symbols)
}

/// Rule 701.67c: `player` paid a waterbend cost, however they paid it:
/// they waterbent ("whenever you waterbend", `GameEvent::Bent`).
pub(crate) fn waterbent(s: &mut GameState, player: PlayerId) {
    s.log(msg!("log-waterbends", player = s.player_arg(player)));
    crate::engine::triggers::fire(
        s,
        crate::event::GameEvent::Bent {
            player,
            bending: crate::event::Bending::Water,
        },
    );
}
