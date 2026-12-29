//! Plot (rule 702.170): from its owner's hand, a card with plot may be
//! exiled by paying its plot cost as a special action (116.2k,
//! `GameAction::Plot`, [`plot`]); it becomes plotted (`plotted_turn`,
//! [`become_plotted`], which also fires `GameEvent::BecamePlotted`), and
//! on a later turn its owner may cast it from exile without paying its mana
//! cost at sorcery timing (702.170d, extension point
//! `mechanics::cast_permission`, [`cast_permission`]).
//!
//! Effects that make a card in exile plotted (702.170c) are
//! `Effect::BecomePlotted` and `Effect::ExileAsItResolves { plotted }`;
//! "when this card becomes plotted" is `Trigger::BecomesPlotted`, which
//! works in exile (113.6k). Static abilities: `StaticAbility::MayPlot`
//! lets plot abilities work outside the hand (702.170f: "you may plot
//! nonland cards from the top of your library"), `PlotCostReduction`
//! makes plotting cheaper (118.7a), and a granted plot ability may cost
//! "its mana cost" (`KeywordCost::ItsManaCost`).

use crate::ability::{Ability, KeywordCost, StaticAbility, Trigger};
use crate::action::{AlternativeCost, Payment};
use crate::effect::{Effect, Objects};
use crate::engine::asker::Asker;
use crate::engine::casting::{self, PaymentPurpose};
use crate::engine::{targets, triggers, zones};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::ObjectFilter;
use crate::zone::Zone;

impl Ability {
    /// Plot [cost] (rule 702.170a).
    pub fn plot(cost: &str) -> Ability {
        Ability::Plot(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad plot cost"),
        ))
    }

    /// Plot, "the plot cost is equal to its mana cost" (a plot ability a
    /// static ability grants, 613.1f).
    pub fn plot_for_mana_cost() -> Ability {
        Ability::Plot(KeywordCost::ItsManaCost)
    }
}

impl Trigger {
    /// "When this card becomes plotted" (rules 702.170a / 702.170c): works
    /// in exile (113.6k).
    pub fn becomes_plotted() -> Trigger {
        Trigger::BecomesPlotted
    }
}

impl Effect {
    /// "Exile [that spell] instead of putting it into your graveyard as it
    /// resolves. If you do, it becomes plotted" (rules 608.2n, 702.170c).
    pub fn exile_as_it_resolves_plotted(spells: Objects) -> Effect {
        Effect::ExileAsItResolves {
            spells,
            counters: vec![],
            plotted: true,
            optional: false,
            if_you_do: None,
        }
    }
}

impl StaticAbility {
    /// "Plotting cards from your hand costs {amount} less" (rules 702.170e,
    /// 118.7a).
    pub fn plotting_from_hand_costs_less(amount: u32) -> StaticAbility {
        StaticAbility::PlotCostReduction {
            cards: ObjectFilter::card_in_hand().you_own(),
            amount,
        }
    }
}

/// Rule 702.170a: plots a card from hand, a special action (116.2k): exile
/// it and pay its plot cost, during your main phase while the stack is
/// empty. Rule 702.170f: a card whose plot ability a static ability lets
/// work elsewhere (`StaticAbility::MayPlot`) is exiled from there. With
/// several plot abilities, `ability` says which (the index among them);
/// `x` is the value of an X in its cost (107.3d).
/// The card can be cast on a later turn (702.170d, [`cast_permission`]).
pub(crate) fn plot(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    payment: &Payment,
    ability: Option<usize>,
    x: u32,
) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let name = obj.card.name.clone();
    // Rule 702.170a: plot functions in its owner's hand; 702.170f: or
    // where a static ability of theirs lets it.
    let from_hand = obj.zone == Zone::Hand(player);
    if !from_hand && !may_plot_from(s, player, card) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let chars = s
        .characteristics_arc(card)
        .ok_or(InvalidAction::NoSuchObject(card))?;
    let costs: Vec<&KeywordCost> = chars
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Plot(c) => Some(c),
            _ => None,
        })
        .collect();
    if costs.is_empty() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-plot", card = crate::i18n::Arg::name(&name)),
        });
    }
    let Some(cost) = costs.get(ability.unwrap_or(0)) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-plot-abilities",
                card = crate::i18n::Arg::name(&name),
                count = costs.len()
            ),
        });
    };
    // Rule 118.6: a plot cost equal to the mana cost of a card with none
    // can't be paid.
    let Some(mut cost) = cost.for_card(&chars) else {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-no-mana-cost", card = crate::i18n::Arg::name(&name)),
        });
    };
    if !casting::sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    if !payment.additional.is_empty() || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-plot-only-mana"),
        });
    }
    // Rule 107.3d: X in the plot cost is chosen as the action is taken.
    if cost.x_count() == 0 && x > 0 {
        return Err(InvalidAction::UnexpectedX { x });
    }
    cost = crate::engine::tap_to_pay::with_x(&cost, x);
    // Rule 118.7a: "plotting [cards] costs {N} less" reduces its generic
    // mana.
    let reduction = plot_cost_reduction(s, player, card);
    casting::reduce_generic(&mut cost, reduction);
    casting::pay_special_action_mana(
        s,
        player,
        &cost,
        0,
        payment,
        PaymentPurpose::Other,
        Some(card),
    )?;
    let plotted = zones::move_object(s, card, Zone::Exile).expect("card exists");
    s.log(msg!(
        "log-plots",
        player = s.player_arg(player),
        card = Arg::name(name)
    ));
    become_plotted(s, plotted);
    Ok(())
}

/// For clients: the costs `player` would pay to plot `card` from where it
/// is now with each of its plot abilities (in `GameAction::Plot`'s
/// `ability` order, after "costs less" reductions; `None` for one that
/// can't be paid, 118.6); empty when it can't be plotted from there.
/// Timing (702.170a: main phase, empty stack) isn't checked.
pub fn plot_costs(s: &GameState, player: PlayerId, card: ObjectId) -> Vec<Option<ManaCost>> {
    let Some(obj) = s.object(card) else {
        return vec![];
    };
    if obj.zone != Zone::Hand(player) && !may_plot_from(s, player, card) {
        return vec![];
    }
    let Some(chars) = s.characteristics_arc(card) else {
        return vec![];
    };
    let reduction = plot_cost_reduction(s, player, card);
    chars
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Plot(c) => Some(c.for_card(&chars).map(|mut cost| {
                casting::reduce_generic(&mut cost, reduction);
                cost
            })),
            _ => None,
        })
        .collect()
}

/// Rule 702.170f: a static ability `player` controls lets them plot
/// `card` where it is.
pub(crate) fn may_plot_from(s: &GameState, player: PlayerId, card: ObjectId) -> bool {
    if !s.could_have_static(|st| matches!(st, StaticAbility::MayPlot { .. })) {
        return false;
    }
    s.static_sources()
        .filter(|src| src.controller == player)
        .any(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::MayPlot { cards }
                    if targets::object_matches(s, cards, card, Asker::new(player, Some(src.id))))
            })
        })
}

/// Rule 118.7a: how much generic mana `player`'s "plotting [cards] costs
/// {N} less" abilities take off plotting `card`.
fn plot_cost_reduction(s: &GameState, player: PlayerId, card: ObjectId) -> u32 {
    if !s.could_have_static(|st| matches!(st, StaticAbility::PlotCostReduction { .. })) {
        return 0;
    }
    s.static_sources()
        .filter(|src| src.controller == player)
        .map(|src| {
            s.active_statics(src)
                .iter()
                .filter_map(|st| match st {
                    StaticAbility::PlotCostReduction { cards, amount }
                        if targets::object_matches(
                            s,
                            cards,
                            card,
                            Asker::new(player, Some(src.id)),
                        ) =>
                    {
                        Some(*amount)
                    }
                    _ => None,
                })
                .sum::<u32>()
        })
        .sum()
}

/// Rules 702.170a / 702.170c: the card, in exile, becomes plotted this
/// turn (so it can be cast on a later one, 702.170d), and
/// `GameEvent::BecamePlotted` fires ("when this card becomes plotted",
/// 113.6k).
pub(crate) fn become_plotted(s: &mut GameState, card: ObjectId) {
    let turn = s.turn.number;
    let Some(obj) = s.object_mut(card).filter(|o| o.zone == Zone::Exile) else {
        return;
    };
    obj.plotted_turn = Some(turn);
    let owner = obj.owner;
    s.log(msg!("log-becomes-plotted", card = s.name_arg(card)));
    triggers::fire(
        s,
        GameEvent::BecamePlotted {
            object: card,
            player: owner,
        },
    );
}

/// Rule 702.170d: its owner may cast a plotted card from exile without
/// paying its mana cost, at sorcery timing, on a later turn.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    let plotted = card.zone == Zone::Exile
        && card.owner == player
        && card.plotted_turn.is_some_and(|t| t < s.turn.number)
        && payment.alternative == Some(AlternativeCost::WithoutPayingManaCost);
    if !plotted {
        return Ok(None);
    }
    if !casting::sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    Ok(Some(CastPermission::new(true)))
}
