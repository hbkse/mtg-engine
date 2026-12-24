//! Power-up (rule 702.193): an activated ability (`ActivatedAbility` with
//! `power_up` and `once_ever`) whose cost is reduced by its permanent's
//! mana cost the turn the permanent entered (702.193a-b), through the
//! `activation_cost_modifications` extension point; effects may refer to
//! power-up abilities: "power-up abilities of [creatures] cost {N} less"
//! (`StaticAbility::KeywordAbilitiesCostLess`, applied with the other
//! activation cost reductions) and "can be activated an additional time"
//! (`StaticAbility::PowerUpAdditionalActivation`, the `activations_allowed`
//! extension point) and "power-up abilities can't be activated"
//! (`WhichAbilities::PowerUp`, checked as an ability is
//! activated, rule 602.5).

use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::effect::Effect;
use crate::ids::ObjectId;
use crate::state::GameState;
use crate::target::TargetSpec;

impl Ability {
    /// "Power-up — [Cost]: [Effect]" (rule 702.193a): "[Cost]: [Effect].
    /// If this permanent entered this turn, this ability's cost is reduced
    /// by this permanent's mana cost. Activate this ability only once." The
    /// card gives its text with `with_text`.
    pub fn power_up(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            power_up: true,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }
}

/// Rules 702.193a-b / 118.7: a power-up ability's cost, reduced by its
/// permanent's mana cost if the permanent entered this turn (generic by
/// generic; colored and colorless by the same type, the excess by generic).
/// "Power-up abilities of [these] cost {N} less" is
/// `StaticAbility::KeywordAbilitiesCostLess`, applied with the other
/// activation cost reductions (`casting::reduce_activation_cost`).
pub(crate) fn reduce_activation_cost(s: &GameState, form: &mut ActivatedAbility, source: ObjectId) {
    if !form.power_up {
        return;
    }
    let Some(obj) = s.object(source) else {
        return;
    };
    if !(obj.is_on_battlefield() && obj.zone_entered_turn == s.turn.number) {
        return;
    }
    let Some(reduction) = s
        .characteristics_arc(source)
        .and_then(|c| c.mana_cost.clone())
    else {
        return;
    };
    if let Some(mana) = form.costs.iter_mut().find_map(|c| match c {
        Cost::Mana(m) => Some(m),
        _ => None,
    }) {
        crate::engine::casting::reduce_by_mana(mana, &reduction, 1);
    }
}

/// "Each power-up ability of permanents you control can be activated an
/// additional time": how many more times `form` may be activated.
pub(crate) fn additional_activations(
    s: &GameState,
    form: &ActivatedAbility,
    source: ObjectId,
) -> u32 {
    if !form.power_up {
        return 0;
    }
    let Some(controller) = s.object(source).map(|o| o.controller) else {
        return 0;
    };
    s.player_statics(controller)
        .iter()
        .filter(|st| matches!(st, StaticAbility::PowerUpAdditionalActivation))
        .count() as u32
}
