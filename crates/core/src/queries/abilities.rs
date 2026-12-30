//! Abilities: an object's current abilities (printed plus granted, rule
//! 613), with what activating each asks the client for.

use super::activated_form_of;
use super::casting::Tried;
use super::costs::{Attempt, CostChoice, cost_choices_with_x, first_payment};
use super::describe::{costs_list, describe_ability, short};
use super::mana::find_payment_with_keyword_payers;
use super::mana::{combination_count, combination_counts, combination_options};
use super::targets::{first_legal_targets, first_legal_targets_preferring};
use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::action::{AdditionalCost, GameAction, Payment};
use crate::i18n::{self, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaSymbol, ManaType};
use crate::state::GameState;
use crate::target::{Target, TargetFilter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What kind of ability an [`AbilityInfo`] is; serialized in lower case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AbilityKind {
    /// A mana ability (rule 605.1a), activated or a keyword's activated
    /// form.
    Mana,
    /// Any other activated ability, or a keyword's activated form (equip,
    /// cycling, station, embalm, ninjutsu, ...).
    Activated,
    Triggered,
    Static,
    /// A keyword that isn't activated (flying, trample, ...).
    Keyword,
    /// The spell ability of an instant or sorcery (what casting it asks for
    /// is in `cast_info`).
    Spell,
    /// Anything else, for display only: nothing to activate.
    Other,
}

/// The types of mana a mana ability may add when `object` pays its cost
/// ([`AbilityInfo::mana_options_paid_with`]); none when it adds nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ManaOptionsPaidWith {
    pub object: ObjectId,
    pub options: Vec<ManaType>,
}

/// An ability of an object, for an "activate" menu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AbilityInfo {
    /// Its index, for `ActivateAbility.ability`.
    pub index: usize,
    pub kind: AbilityKind,
    pub description: String,
    /// Activated abilities only.
    pub mana_ability: bool,
    pub targets: usize,
    pub mana_options: Vec<ManaType>,
    /// "Add N mana in any combination of colors" (rule 106.1a): N, the
    /// colors (among `mana_options`) to name in the payment's
    /// `AdditionalCost::ManaCombination`; 0 otherwise.
    pub mana_combination: u32,
    /// Rule 106.1a: how much of a `mana_combination` is of each color, no
    /// color twice ([`super::ManaSourceOption::combination_counts`]); empty
    /// when its colors are free.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_combination_counts: Vec<u32>,
    /// Rule 106.12a: with a `mana_combination`: when the colors named for it
    /// are of several types, one of them is to be chosen too, the one a
    /// triggered mana ability adds ([`super::ManaSourceOption::asks_type`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asks_mana_type: bool,
    /// Rules 605.3b / 106.12b: when `mana_options` are the choice a
    /// replacement effect gives and how much mana there is depends on the
    /// ability's own choice, those types, the one making the most mana first
    /// (the one chosen unless the payment's `AdditionalCost::OwnManaChoice`
    /// names another); empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_mana_options: Vec<ManaType>,
    /// Rule 106.7: for "add one mana of any type the sacrificed land could
    /// produce" (or "that land", untapped for the cost), the types of
    /// `mana_options` each object that may pay the cost gives: the one to
    /// choose follows the object named in the payment; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_options_paid_with: Vec<ManaOptionsPaidWith>,
    /// Rules 605.1b / 605.4a: the permanents whose triggered mana ability
    /// "may add" mana as this taps its source for mana: each does unless
    /// the payment names it in `AdditionalCost::DeclineTriggeredMana`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_mana_from: Vec<ObjectId>,
    /// Rule 107.4f: how many mana symbols of its activation cost may each be
    /// paid with 2 life instead of mana: Phyrexian ones, and those an effect
    /// lets its controller pay life for
    /// (`Payment::phyrexian_life`, rule 119.4: only with that much life).
    #[serde(default)]
    pub phyrexian: u32,
    /// The words offering that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phyrexian_label: Option<String>,
    pub has_x: bool,
    /// Costs that name objects (sacrifice, discard, tap, crew).
    pub costs: Vec<CostChoice>,
    /// Activated only while the card is in its owner's hand (cycling,
    /// rule 702.29a; a "discard this card" cost, 113.6j).
    pub from_hand: bool,
    /// Activated only while the card is in its owner's graveyard (rule
    /// 113.6b: "exile this card from your graveyard: ...").
    pub from_graveyard: bool,
    /// Activated only while the card is face up in exile, by its owner
    /// (rule 113.6b: "activate only if this card is exiled").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_exile: bool,
    /// Activated only while the card is in the command zone, by its owner
    /// (rule 113.6b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_command: bool,
    /// The ability's oracle text, when the card gives it.
    pub text: Option<String>,
    /// Rule 118.9: a cost that may be paid rather than this ability's
    /// ("{0}" rather than an equip cost), with `AlternativeCost::Allowed`.
    pub alternative: Option<String>,
    /// Rules 700.2 / 700.2a: a modal activated ability's modes, in order
    /// (one is chosen as it's activated, `ActivateAbility.mode`; its
    /// targets come from `target_options` with `mode`); empty otherwise.
    /// The labels are the bulleted lines of the card's oracle text.
    pub modes: Vec<AbilityModeInfo>,
    /// The ability in words, for a menu: its oracle text without reminder
    /// text, or its description.
    #[serde(default)]
    pub label: String,
    /// Its cost in words, for a short button: the part of `label` before
    /// the colon ("{2}, Exile this card from your graveyard"); `None` for
    /// an ability without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_label: Option<String>,
    /// Rule 700.2a: how its mode is chosen ("Choose one", "Choose one that
    /// hasn't been chosen"); `None` unless it's modal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes_prompt: Option<String>,
    /// Rule 118.9: "Pay {0} rather than its cost", with `alternative`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_label: Option<String>,
    /// Rule 106.1a: "Add which mana?" when the mana it adds is chosen
    /// (`mana_options`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_prompt: Option<String>,
}

/// `text` without reminder text (in parentheses, full-width ones too),
/// trimmed.
pub(crate) fn without_reminder(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '(' | '（' => depth += 1,
            ')' | '）' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" .", ".")
        .replace(" ,", ",")
}

/// The first line of `text` that says more than reminder text: some cards
/// open with a line of nothing else ("(You may cast a legendary instant only
/// if ...)"). The first line when none does.
fn first_line(text: &str) -> &str {
    text.lines()
        .find(|line| !without_reminder(line).is_empty())
        .or_else(|| text.lines().next())
        .unwrap_or_default()
}

/// What an ability's `text` has before its colon (rule 602.1a): not before
/// that of an ability it quotes ("create a token with \"{T}: ...\"").
fn cost_of(text: &str) -> Option<&str> {
    let mut quoted = false;
    let colon = text.char_indices().find(|(_, c)| {
        quoted ^= *c == '"';
        *c == ':' && !quoted
    });
    let cost = text[..colon?.0].trim();
    (!cost.is_empty()).then_some(cost)
}

impl AbilityInfo {
    /// Fills the labels from the rest (`label`, `cost_label`, ...);
    /// `english_text` is the card's oracle text for it (`text` is that, as
    /// shown). For an activated ability without text, `costs` are its costs.
    fn labelled(
        mut self,
        english_text: Option<&str>,
        costs: &[Cost],
        modes_once: (bool, bool),
    ) -> Self {
        match english_text {
            Some(full) => {
                // A modal ability's text carries its mode lines: the menu
                // shows the first.
                let first = first_line(full);
                self.label = without_reminder(&i18n::card_text(first));
                self.cost_label = cost_of(&without_reminder(first))
                    .filter(|_| self.kind != AbilityKind::Spell)
                    .map(i18n::card_text);
            }
            None => {
                let first = first_line(&self.description);
                self.label = without_reminder(first);
                self.cost_label = (!costs.is_empty())
                    .then(|| tr!("abilities-cost-label", costs = costs_list(costs)));
            }
        }
        if !self.modes.is_empty() {
            self.modes_prompt = Some(if modes_once.1 {
                // Rule 700.2.
                tr!("modes-choose-one-not-chosen-this-turn")
            } else if modes_once.0 {
                tr!("modes-choose-one-not-chosen")
            } else {
                tr!("modes-choose-one")
            });
        }
        self.alternative_label = self
            .alternative
            .as_ref()
            .map(|c| tr!("abilities-alternative", cost = c));
        if !self.mana_options.is_empty()
            && (self.mana_options.len() > 1 || self.mana_combination > 0)
        {
            self.mana_prompt = Some(tr!("abilities-mana-prompt"));
        }
        self
    }
}

/// One mode of a modal activated ability (rule 700.2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AbilityModeInfo {
    /// How many targets choosing it asks for.
    pub targets: usize,
    /// Its bulleted line of the card's oracle text ("Untap target
    /// land."), or a short description of its effect when the card's text
    /// doesn't give one.
    pub description: String,
    /// Rule 700.2: "choose one that hasn't been chosen": this mode was
    /// chosen before, so it can't be chosen now.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
}

/// The current abilities of `object` (printed plus granted), with indexes
/// usable in `ActivateAbility`. `x`: the X announced for the ability (rules
/// 107.3a / 602.2b), for costs naming X ("sacrifice a creature you control
/// with mana value X"): their candidates are those for that X; none, they're
/// every candidate that pays for some X, with `x_values`.
pub fn abilities(state: &GameState, object: ObjectId, x: Option<u32>) -> Vec<AbilityInfo> {
    let controller = state.object(object).map_or(PlayerId(0), |o| o.controller);
    listed(state, object, controller, x, |_| true)
}

/// [`abilities`] of a permanent as `player` would activate them (what they
/// may pay with, the mana they may add), without the activated ones that
/// aren't theirs to activate: another player's, unless it or an effect lets
/// them (rules 602.2 / 602.1b).
pub fn abilities_for(
    state: &GameState,
    object: ObjectId,
    player: PlayerId,
    x: Option<u32>,
) -> Vec<AbilityInfo> {
    let _layers = state.layer_session();
    let Some(obj) = state.object(object) else {
        return vec![];
    };
    listed(state, object, player, x, |form| {
        crate::engine::casting::is_activator(state, obj, form, player)
    })
}

/// The abilities of `object`, activated by `controller`: the activated ones
/// that are `theirs`, and the others.
fn listed(
    state: &GameState,
    object: ObjectId,
    controller: PlayerId,
    x: Option<u32>,
    theirs: impl Fn(&ActivatedAbility) -> bool,
) -> Vec<AbilityInfo> {
    let _layers = state.layer_session();
    let id = object;
    let announced = x;
    state
        .ability_list(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| activated_form_of(state, id, Some(a)).is_none_or(|form| theirs(&form)))
        .map(|(index, a)| {
            // The ability as the engine activates it: itself, or a keyword's
            // activated form (equip, cycling, station, embalm, ninjutsu, ...:
            // `mechanics::activated_form`), so a new keyword activated
            // ability is listed without a change here.
            let form = activated_form_of(state, id, Some(a));
            let life = form
                .as_ref()
                .map_or(vec![], |x| life_symbols(state, controller, id, &x.costs));
            let (kind, targets, has_x) = match (&form, a) {
                (Some(x), _) => (
                    if x.mana_ability {
                        AbilityKind::Mana
                    } else {
                        AbilityKind::Activated
                    },
                    x.targets.len(),
                    // Rule 107.7: "[−X]" chooses X as it's activated too;
                    // rule 107.3a: so does a cost naming X ("sacrifice a
                    // creature you control with mana value X"). Rule
                    // 107.3c: not an X the text defines.
                    x.x_is.is_none() && x.costs.iter().any(Cost::has_x),
                ),
                (None, Ability::Triggered(_)) => (AbilityKind::Triggered, 0, false),
                (None, Ability::Static(_)) => (AbilityKind::Static, 0, false),
                (None, Ability::Keyword(_)) => (AbilityKind::Keyword, 0, false),
                (None, Ability::Spell(s)) => (AbilityKind::Spell, s.targets.len(), false),
                // Display only: nothing to activate (what casting asks for
                // is in `cast_info`).
                (None, _) => (AbilityKind::Other, 0, false),
            };
            let mana_ability = form.as_ref().is_some_and(|x| x.mana_ability);
            let text = match english_text(a) {
                None if mana_ability => super::printed::mana_ability(state, id, index),
                text => text.map(str::to_string),
            };
            let mana_combination = match &form {
                Some(x) if x.mana_ability => combination_count(state, controller, id, x, announced),
                _ => 0,
            };
            let printed = super::printed::instead_of_words(state, id, a);
            AbilityInfo {
                index,
                kind,
                description: printed.map_or_else(|| describe_ability(a), i18n::card_text),
                mana_ability,
                targets,
                mana_options: match &form {
                    Some(x) if mana_combination > 0 => {
                        combination_options(state, controller, id, &x.effect)
                    }
                    Some(x) if x.mana_ability => mana_options(state, id, x, controller, None),
                    _ => vec![],
                },
                mana_combination,
                mana_combination_counts: match &form {
                    Some(x) if mana_combination > 0 => combination_counts(&x.effect),
                    _ => vec![],
                },
                asks_mana_type: form.as_ref().is_some_and(|x| {
                    mana_combination > 0
                        && super::mana::asks_type(
                            state,
                            id,
                            x,
                            controller,
                            &combination_options(state, controller, id, &x.effect),
                        )
                }),
                own_mana_options: match &form {
                    Some(x) if x.mana_ability => state.own_mana_choices(controller, id, x),
                    _ => vec![],
                },
                mana_options_paid_with: match &form {
                    Some(x) if x.mana_ability => mana_options_paid_with(state, controller, id, x),
                    _ => vec![],
                },
                optional_mana_from: form.as_ref().map_or(vec![], |x| {
                    crate::engine::casting::optional_triggered_mana(state, id, x)
                }),
                phyrexian: life.len() as u32,
                phyrexian_label: super::mana::life_label(&life),
                has_x,
                costs: form
                    .as_ref()
                    .map(|x| {
                        let mut costs = x.costs.clone();
                        costs.extend(crate::engine::casting::costs_added_to_activation(
                            state, x, controller, id,
                        ));
                        cost_choices_with_x(state, controller, id, &costs, announced)
                    })
                    .unwrap_or_default(),
                // Rule 118.9: an alternative cost a static ability allows.
                alternative: crate::mechanics::equip::alternative_available(state, controller, a)
                    .map(|c| c.to_string()),
                // Rules 702.29a / 702.49a / 113.6j.
                from_hand: crate::mechanics::functions_only_from_hand(a)
                    || form.as_ref().is_some_and(|x| x.functions_only_from_hand()),
                // Rule 113.6b (embalm, 702.128a).
                from_graveyard: form.as_ref().is_some_and(|x| x.from_graveyard),
                // Rule 113.6b.
                from_exile: form.as_ref().is_some_and(|x| x.from_exile),
                from_command: form.as_ref().is_some_and(|x| x.from_command),
                modes: form
                    .as_ref()
                    .map(|x| {
                        let labels = ability_mode_labels(state, id, x);
                        x.modes
                            .iter()
                            .zip(labels)
                            .enumerate()
                            .map(|(i, (m, description))| AbilityModeInfo {
                                targets: m.targets.len(),
                                description,
                                chosen: (x.modes_once
                                    && crate::engine::casting::mode_chosen_before(state, id, i))
                                    || (x.modes_once_each_turn
                                        && crate::engine::casting::mode_chosen_this_turn(
                                            state, id, i,
                                        )),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                // The oracle text the card carries for the ability.
                text: text.as_deref().map(i18n::card_text),
                label: String::new(),
                cost_label: None,
                modes_prompt: None,
                alternative_label: None,
                mana_prompt: None,
            }
            .labelled(
                text.as_deref().or(printed),
                match a {
                    Ability::Activated(x) => &x.costs,
                    _ => &[],
                },
                (
                    form.as_ref().is_some_and(|x| x.modes_once),
                    form.as_ref().is_some_and(|x| x.modes_once_each_turn),
                ),
            )
        })
        .collect()
}

/// Rule 106.7: what each object that may pay the cost of `source`'s mana
/// ability, activated by `by`, gives ([`AbilityInfo::mana_options_paid_with`]).
pub(crate) fn mana_options_paid_with(
    state: &GameState,
    by: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> Vec<ManaOptionsPaidWith> {
    crate::engine::casting::objects_paying(state, by, source, ability, None)
        .into_iter()
        .map(|object| ManaOptionsPaidWith {
            object,
            options: state.mana_choices_for(by, source, ability, &[object]),
        })
        .collect()
}

/// The oracle text the card carries for ability `a`, in English.
pub(crate) fn english_text(a: &Ability) -> Option<&str> {
    match a {
        Ability::Activated(x) | Ability::EquipWith(x) => x.text.as_deref(),
        Ability::Triggered(t) => t.text.as_deref(),
        _ => None,
    }
}

/// Rules 107.4f / 118.13: the mana symbols among `costs` `player` may pay
/// 2 life each for: Phyrexian ones, and those an effect lets them.
fn life_symbols(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
) -> Vec<ManaSymbol> {
    let colors = state.life_for_mana(player);
    let symbols = |m: &ManaCost| m.life_symbols(&colors);
    costs
        .iter()
        .flat_map(|c| match c {
            Cost::Mana(m) => symbols(m),
            Cost::ManaCostOf(what) => {
                crate::engine::casting::mana_costs_of(state, player, source, what)
                    .iter()
                    .flat_map(symbols)
                    .collect()
            }
            _ => vec![],
        })
        .collect()
}

/// Rules 602.2 / 602.1b: whether the object has an ability its text might
/// let `player` activate: any of theirs, or one that says someone else may.
/// Quick, and checks nothing else ([`can_activate`]).
pub fn may_have_abilities_for(state: &GameState, player: PlayerId, object: ObjectId) -> bool {
    state.object(object).is_some_and(|o| o.controller == player)
        || state
            .ability_list(object)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if !a.activator.is_controller()))
}

/// How many candidates `can_activate` tries per way of activating.
const CAN_ACTIVATE_BUDGET: usize = 2_000;

/// The largest X `can_activate` tries for an ability that announces X.
const MAX_X_TRIED: u32 = 12;

/// Whether `player` can activate ability `ability` of `object` now (rule
/// 602.2): some mode, X, legal targets, the first candidates for each cost
/// and some mana sources make `ActivateAbility` legal (see
/// [`activation_action`]).
pub fn can_activate(state: &GameState, player: PlayerId, object: ObjectId, ability: usize) -> bool {
    activation_action(state, player, object, ability).is_some()
}

/// The activation [`can_activate`] found: an `ActivateAbility` that
/// `apply` accepts, built as a client builds it from these queries: each
/// mode in turn (rule 700.2a), X from 0 when the ability announces one
/// (107.3a), the first legal targets ([`first_legal_targets`]) as
/// [`target_options`](super::target_options) lists them, the first
/// candidates for each cost ([`AbilityInfo::costs`]), the first mana a
/// mana ability may add, and mana sources found by
/// [`auto_payment`](super::auto_payment). `None` when there's none.
pub fn activation_action(
    state: &GameState,
    player: PlayerId,
    object: ObjectId,
    ability: usize,
) -> Option<GameAction> {
    i18n::without_words(|| {
        Attempt::each(|attempt| activation(state, player, object, ability, attempt, None))
    })
}

/// Tries every way of activating ability `ability` of `object`, and notes
/// how they fail; `None` when one doesn't.
pub(crate) fn try_to_activate(
    state: &GameState,
    player: PlayerId,
    object: ObjectId,
    ability: usize,
) -> Option<Tried> {
    let tried = Tried::default();
    let activated = i18n::without_words(|| {
        Attempt::each(|attempt| activation(state, player, object, ability, attempt, Some(&tried)))
    });
    activated.is_none().then_some(tried)
}

fn activation(
    state: &GameState,
    player: PlayerId,
    id: ObjectId,
    ability: usize,
    attempt: &Attempt,
    tried: Option<&Tried>,
) -> Option<GameAction> {
    let abilities = state.ability_list(id);
    let form = activated_form_of(state, id, abilities.get(ability))?;
    // Rule 107.3c: an X the text defines isn't announced.
    let has_x = form.x_is.is_none() && form.costs.iter().any(Cost::has_x);
    let xs: Vec<u32> = if has_x {
        (0..=MAX_X_TRIED).collect()
    } else {
        vec![0]
    };
    let modes: Vec<Option<usize>> = if form.modes.is_empty() {
        vec![None]
    } else {
        (0..form.modes.len()).map(Some).collect()
    };
    for mode in &modes {
        for &x in &xs {
            // Rule 106.1a: a mana ability's first choice of mana; 107.3a:
            // "add X mana in any combination of colors" with this X.
            let combination = combination_count(state, player, id, &form, Some(x));
            let mut specs = match mode {
                Some(m) => form.modes.get(*m)?.targets.clone(),
                None => form.targets.clone(),
            };
            // Rules 107.3a / 602.2b: a target restriction naming X reads the
            // X announced.
            for spec in &mut specs {
                if let TargetFilter::Object(filter) = &mut spec.filter {
                    filter.fix_x(x);
                }
            }
            let mut probe;
            let at_x = if has_x {
                probe = state.clone();
                if let Some(o) = probe.object_mut(id) {
                    o.x = x;
                }
                &probe
            } else {
                state
            };
            // Rule 602.2b: the costs effects add to it too.
            let mut costs = form.costs.clone();
            costs.extend(crate::engine::casting::costs_added_to_activation(
                state, &form, player, id,
            ));
            let choices = cost_choices_with_x(state, player, id, &costs, Some(x));
            let Some(additional) = first_payment(state, player, choices, x, attempt) else {
                if let Some(tried) = tried {
                    tried.note_short(|| cost_choices_with_x(state, player, id, &costs, Some(x)));
                }
                continue;
            };
            let mut payment = Payment {
                additional,
                ..Payment::default()
            };
            super::targets::fix_totals_paid(state, &mut specs, player, id, &costs, &payment);
            let Some(targets) = first_legal_targets(at_x, &specs, player, id, Some(x), None) else {
                continue;
            };
            if let Some(tried) = tried {
                tried.targets.set(true);
            }
            if combination > 0 {
                let options = combination_options(state, player, id, &form.effect);
                let mana = match combination_counts(&form.effect).as_slice() {
                    [] => options.first().map(|m| vec![*m; combination as usize]),
                    counts => crate::effect::different_colors(&options, counts)
                        .into_iter()
                        .next(),
                };
                payment
                    .additional
                    .extend(mana.map(|mana| AdditionalCost::ManaCombination {
                        source: id,
                        ability,
                        mana,
                    }));
            }
            // Rule 106.7: "any type the sacrificed land could produce" goes
            // by what this payment names.
            let mana_choice = if form.mana_ability && combination == 0 {
                mana_options(state, id, &form, player, Some(&payment))
                    .first()
                    .copied()
            } else {
                None
            };
            let paid_with = |targets: &[Target]| {
                let mut action = GameAction::activate(player, id, ability)
                    .targets(targets.to_vec())
                    .x(x)
                    .mana_choice(mana_choice)
                    .payment(payment.clone());
                if let Some(m) = mode {
                    action = action.mode(*m);
                }
                let action = action.build();
                let paid = find_payment_with_keyword_payers(state, &action, CAN_ACTIVATE_BUDGET);
                if paid.is_err()
                    && let Some(tried) = tried
                {
                    tried.note_refused(&action);
                }
                paid.ok()
            };
            if let Some(paid) = paid_with(&targets) {
                return Some(paid);
            }
            // Rules 602.2b / 601.2f: what it costs may depend on its targets
            // ("this ability costs {X} less to activate, where X is the
            // power of the creature it targets"): those it costs least with.
            let mana = |targets: &[Target]| {
                crate::engine::casting::activation_mana_value(
                    at_x, player, id, ability, &form, targets, x,
                )
            };
            let with_one = |t: &Target| {
                let mut with = targets.clone();
                if let Some(first) = with.first_mut() {
                    *first = *t;
                }
                mana(&with)
            };
            let least = specs.first().and_then(|spec| {
                at_x.legal_targets(spec, player, Some(id))
                    .iter()
                    .map(with_one)
                    .min()
            });
            if let Some(least) = least.filter(|n| !targets.is_empty() && *n < mana(&targets))
                && let Some(cheaper) = first_legal_targets_preferring(
                    at_x,
                    &specs,
                    player,
                    id,
                    Some(x),
                    None,
                    Some(&|t| with_one(t) == least),
                )
                && let Some(paid) = paid_with(&cheaper)
            {
                return Some(paid);
            }
        }
    }
    None
}

/// Labels for a modal activated ability's modes (rule 700.2), one per mode
/// ([`mode_labels`]; an ability without text gets short descriptions).
fn ability_mode_labels(state: &GameState, id: ObjectId, ability: &ActivatedAbility) -> Vec<String> {
    match ability.text.as_deref() {
        Some(text) => mode_labels(state, id, Some(text), &ability.modes),
        None => ability.modes.iter().map(|m| short(&m.effect)).collect(),
    }
}

/// Labels for the modes (rule 700.2) of an ability or a spell of `id`'s
/// card, one per mode: the mode lines of the card's oracle text
/// (`registry::oracle_text`) — bulleted ("• Untap target land."), spree
/// ("+ {1} — ...", 702.172a) or pawprint ("{P} — ...", 700.2i) lines: for
/// an ability with `text`, those that follow that text; for a spell
/// (`None`), the first run of them with one line per mode — or a short
/// description of each mode's effect when the text doesn't give one per
/// mode.
pub(crate) fn mode_labels(
    state: &GameState,
    id: ObjectId,
    text: Option<&str>,
    modes: &[crate::ability::SpellMode],
) -> Vec<String> {
    if i18n::wordless() {
        return vec![String::new(); modes.len()];
    }
    fn mode_line(line: &str) -> Option<String> {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix('•') {
            Some(rest.trim().to_string())
        } else if line.starts_with("+ ") || line.starts_with("{P}") {
            Some(line.to_string())
        } else {
            None
        }
    }
    let from_text = || -> Option<Vec<String>> {
        // The text may carry its own mode lines ("choose one —\n• ...").
        if let Some(text) = text {
            let own: Vec<String> = text.lines().skip(1).filter_map(mode_line).collect();
            if !own.is_empty() && own.len() == modes.len() {
                return Some(own);
            }
        }
        let oracle_id = state.object(id)?.card.oracle_id.as_ref()?;
        let oracle = crate::registry::oracle_text(oracle_id)?;
        if let Some(text) = text.map(str::trim) {
            let mut lines = oracle.lines().skip_while(|line| line.trim() != text);
            lines.next()?;
            let found: Vec<String> = lines.map_while(mode_line).collect();
            return (found.len() == modes.len()).then_some(found);
        }
        // A card with several faces or parts has each one's text, separated
        // by "//": the part being cast first (a back face, 712.8b; an
        // Adventure or Omen, 716.3 / 721.3; a split card's right half,
        // 709.3), then the others.
        let obj = state.object(id)?;
        let card = &obj.card;
        let second = card.is_back_face()
            || card.split.as_ref().and_then(|s| s.cast) == Some(crate::card::SplitHalf::Right)
            || obj
                .original_card
                .as_ref()
                .is_some_and(|o| o.inset_spell.as_ref().is_some_and(|i| i.name == card.name));
        let mut faces: Vec<&str> = oracle.split("\n//\n").collect();
        if second && faces.len() > 1 {
            faces.swap(0, 1);
        }
        for face in faces {
            let lines: Vec<&str> = face.lines().collect();
            let mut i = 0;
            while i < lines.len() {
                let run: Vec<String> = lines[i..].iter().map_while(|l| mode_line(l)).collect();
                if !run.is_empty() && run.len() == modes.len() {
                    return Some(run);
                }
                i += run.len().max(1);
            }
        }
        None
    };
    match from_text() {
        Some(lines) => lines.iter().map(|l| i18n::card_text(l)).collect(),
        None => modes.iter().map(|m| short(&m.effect)).collect(),
    }
}

/// The types to choose among as `player` activates the mana ability `form`
/// of `source`: its own (`GameState::mana_choices`; with the objects
/// `payment` names paying its cost, when it's about them), else those of a
/// triggered mana ability that adds "one mana of any type that land
/// produced" (rule 106.12a).
fn mana_options(
    state: &GameState,
    source: ObjectId,
    form: &ActivatedAbility,
    player: PlayerId,
    payment: Option<&Payment>,
) -> Vec<ManaType> {
    let paid = crate::engine::casting::objects_paying(state, player, source, form, payment);
    let own = state.mana_choices_for(player, source, form, &paid);
    if own.is_empty() {
        crate::engine::casting::triggered_type_choices(state, source, form, player, &[])
    } else {
        own
    }
}
