//! Targets (rules 115, 601.2c, 602.2b, 603.3d): the target specs of what a
//! player is about to do, each with its legal choices now, and the search
//! for a legal choice of them all together.

use super::describe::{Divided, describe_spec};
use super::{activated_form_of, as_adventure, as_half, back_face_up, each_combination};
use crate::card::{CardDefinition, SplitHalf};
use crate::effect::Amount;
use crate::engine::asker::{Asker, ChosenTargets};
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EffectChoice, GameState};
use crate::target::{Target, TargetFilter, TargetSpec, Together};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What [`target_options`] is asked about: an activated ability
/// (`source` + `ability`), casting a card (`source` alone, with how it's
/// cast), or neither for the pending decision that asks for targets
/// (trigger targets, new targets for a copy).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TargetQuery {
    /// The card being cast or the object whose ability is activated; none
    /// for the pending decision.
    #[serde(default)]
    pub source: Option<ObjectId>,
    /// The index of the activated ability (among `GameState::abilities_of`);
    /// none for casting `source`.
    #[serde(default)]
    pub ability: Option<usize>,
    /// The chosen mode of a modal spell or ability (rule 700.2).
    #[serde(default)]
    pub mode: Option<usize>,
    /// The spell is being kicked: targets that depend on kicker are
    /// announced only then (rule 601.2c).
    #[serde(default)]
    pub kicked: bool,
    /// The chosen modes of a spell that chooses several (rule 700.2d: each
    /// mode's targets in turn); replaces `mode` for such a spell.
    #[serde(default)]
    pub modes: Vec<usize>,
    /// Casting a modal double-faced card's back face (rule 712.8c).
    #[serde(default)]
    pub back_face: bool,
    /// Casting a transforming double-faced card transformed (rules
    /// 712.8a, 702.146a: with disturb; 702.162a: More Than Meets the Eye): it targets what its back face says.
    #[serde(default)]
    pub transformed: bool,
    /// Casting the card for its cleave cost (rule 702.148b): it targets what
    /// its cleaved text says.
    #[serde(default)]
    pub cleaved: bool,
    /// Casting the card for its overload cost (rule 702.96b): its text says
    /// "each" for "target", so it targets what its overloaded text says.
    #[serde(default)]
    pub overloaded: bool,
    /// Casting the card bestowed (rule 702.103b): a bestowed Aura spell, it
    /// targets a creature to enchant.
    #[serde(default)]
    pub bestowed: bool,
    /// Casting the card for its mutate cost (rule 702.140a): it targets the
    /// creature it will merge with.
    #[serde(default)]
    pub mutating: bool,
    /// Casting the card as its Adventure or Omen (rules 716.3, 721.3).
    #[serde(default)]
    pub adventure: bool,
    /// The gift is promised (rule 702.174m: some targets exist only then).
    #[serde(default)]
    pub gift: bool,
    /// Cast using teamwork: targets that depend on it are announced only
    /// then (rules 702.194b-c).
    #[serde(default)]
    pub teamwork: bool,
    /// Its optional additional cost is paid (`AdditionalCost::OptionalCost`):
    /// targets of a part that needs the spell bargained are announced only
    /// then (rule 702.166d).
    #[serde(default)]
    pub optional_cost: bool,
    /// Its awaken cost is paid (`AlternativeCost::Printed` on a card with
    /// awaken): the awaken target is announced only then (rules
    /// 702.113a-b).
    #[serde(default)]
    pub awaken: bool,
    /// The cards spliced onto the spell, in order (rule 702.47d): what they
    /// target is announced too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splice: Vec<ObjectId>,
    /// Casting a split card as this half (rule 709.3a).
    #[serde(default)]
    pub half: Option<SplitHalf>,
    /// Casting a split card with fuse as both halves (rule 702.102a): the
    /// left half's targets, then the right half's.
    #[serde(default)]
    pub fused: bool,
    /// The X announced (rules 107.3a / 601.2b / 602.2b: X is chosen before
    /// targets, so a target "with mana value X plus 1" reads it); none, X
    /// reads as the source has it now.
    #[serde(default)]
    pub x: Option<u32>,
    /// The targets chosen so far, in order, one per target slot as the
    /// action lists them (`Target::Unchosen` for an optional one left
    /// unchosen). Rule 601.2c: targets are chosen in order, so a spec
    /// described by an earlier target ("destroy target land that player
    /// controls") lists its options given the ones chosen before it; with
    /// those not chosen yet, as if any could be.
    #[serde(default)]
    pub chosen: Vec<Target>,
    /// Rules 601.2d / 602.2b: what the ability's cost will unattach
    /// (`AdditionalCost::Unattach`), for a total divided that reads it
    /// (`TargetOptions::divide_paid_with`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paid_with: Vec<ObjectId>,
    /// Rules 601.2b-c: the creature type named for "choose a creature type"
    /// (`AdditionalCost::CreatureType`), chosen before the targets, which
    /// may have to be of it; none, not chosen yet: a target may be of any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creature_type: Option<String>,
    /// Rule 702.33c: how many times its multikicker cost will be paid
    /// (`AdditionalCost::Kicker { times }`), which its number of targets may
    /// count ("another target for each time this spell was kicked").
    #[serde(default)]
    pub times_kicked: u32,
    /// Rule 118.8: how many times each additional cost that may be paid any
    /// number of times will be, by its position in `CastInfo::repeatable`
    /// (`AdditionalCost::Repeatable`), counted by its number of targets too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeated: Vec<u32>,
    /// Casting the card the player owns outside the game at this index of
    /// their sideboard (rule 400.11b; `CardToPlay::Outside` in the cast);
    /// `source` is then left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside: Option<usize>,
}

impl TargetQuery {
    /// Casting the card at `index` of the player's sideboard (rule
    /// 400.11b).
    pub fn spell_from_outside(index: usize) -> TargetQuery {
        TargetQuery {
            outside: Some(index),
            ..TargetQuery::default()
        }
    }

    /// Casting the card `source`.
    pub fn spell(source: ObjectId) -> TargetQuery {
        TargetQuery {
            source: Some(source),
            ..TargetQuery::default()
        }
    }

    /// Activating ability `ability` of `source`.
    pub fn ability(source: ObjectId, ability: usize) -> TargetQuery {
        TargetQuery {
            source: Some(source),
            ability: Some(ability),
            ..TargetQuery::default()
        }
    }

    /// The pending decision's targets.
    pub fn pending() -> TargetQuery {
        TargetQuery::default()
    }

    pub fn mode(mut self, mode: Option<usize>) -> TargetQuery {
        self.mode = mode;
        self
    }

    pub fn modes(mut self, modes: Vec<usize>) -> TargetQuery {
        self.modes = modes;
        self
    }

    pub fn kicked(mut self, kicked: bool) -> TargetQuery {
        self.kicked = kicked;
        self
    }

    pub fn back_face(mut self, back_face: bool) -> TargetQuery {
        self.back_face = back_face;
        self
    }

    pub fn transformed(mut self, transformed: bool) -> TargetQuery {
        self.transformed = transformed;
        self
    }

    pub fn cleaved(mut self, cleaved: bool) -> TargetQuery {
        self.cleaved = cleaved;
        self
    }

    pub fn overloaded(mut self, overloaded: bool) -> TargetQuery {
        self.overloaded = overloaded;
        self
    }

    pub fn bestowed(mut self, bestowed: bool) -> TargetQuery {
        self.bestowed = bestowed;
        self
    }

    pub fn mutating(mut self, mutating: bool) -> TargetQuery {
        self.mutating = mutating;
        self
    }

    pub fn adventure(mut self, adventure: bool) -> TargetQuery {
        self.adventure = adventure;
        self
    }

    pub fn gift(mut self, gift: bool) -> TargetQuery {
        self.gift = gift;
        self
    }

    pub fn teamwork(mut self, teamwork: bool) -> TargetQuery {
        self.teamwork = teamwork;
        self
    }

    pub fn optional_cost(mut self, optional_cost: bool) -> TargetQuery {
        self.optional_cost = optional_cost;
        self
    }

    pub fn awaken(mut self, awaken: bool) -> TargetQuery {
        self.awaken = awaken;
        self
    }

    pub fn splice(mut self, splice: Vec<ObjectId>) -> TargetQuery {
        self.splice = splice;
        self
    }

    pub fn fused(mut self, fused: bool) -> TargetQuery {
        self.fused = fused;
        self
    }
    pub fn half(mut self, half: Option<SplitHalf>) -> TargetQuery {
        self.half = half;
        self
    }

    pub fn x(mut self, x: Option<u32>) -> TargetQuery {
        self.x = x;
        self
    }

    pub fn paid_with(mut self, paid_with: Vec<ObjectId>) -> TargetQuery {
        self.paid_with = paid_with;
        self
    }

    pub fn creature_type(mut self, creature_type: Option<String>) -> TargetQuery {
        self.creature_type = creature_type;
        self
    }

    pub fn chosen(mut self, chosen: Vec<Target>) -> TargetQuery {
        self.chosen = chosen;
        self
    }
}

/// One "target" of a spell or ability, with the choices the client may
/// pick for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TargetOptions {
    pub description: String,
    /// What choosing it asks, for a prompt: "Choose " and the description,
    /// with the number of targets filled in once it's known (rule 601.2c:
    /// "up to 2 target creatures"; "X" while it's the X still to be
    /// announced) and "any target" as "a target".
    #[serde(default)]
    pub prompt: String,
    /// Rule 115.3: which of the text's targets it is, where another is asked
    /// for in the same words: the sentence that's about it ("Up to one
    /// target creature gets -1/-1 until end of turn."), with its place where
    /// that names several ("Second target: Arc Trail deals 2 damage to any
    /// target and 1 damage to any other target."). `None` too when the text
    /// doesn't tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub which: Option<String>,
    /// The answer that chooses none, when choosing none is allowed: "No
    /// target" (rule 601.2c: an optional target) or "No targets" (any
    /// number).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub none_label: Option<String>,
    /// Rule 601.2d: "at most 2 targets" for a total divided among up to N
    /// targets, "exactly 2 targets" for one divided among exactly N.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_label: Option<String>,
    /// What keeps it from being chosen as asked, when something does: "no
    /// legal targets", "only 1 legal target" ("exactly N").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
    /// Whether none may be chosen (rule 601.2c), with `any_number` too: "any
    /// number" and "up to N" include none, "exactly N" and "divided among
    /// one or two" don't.
    pub optional: bool,
    pub any_number: bool,
    /// The total divided (rule 601.2d), as computed now (with the `x`
    /// given for a total naming X); none when it's the X still to be
    /// announced (`divide_x` without `x`).
    pub divide_total: Option<u32>,
    /// With `divide_total` or `divide_x`: fewer units than that may be
    /// divided ("distribute up to that many counters").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub divide_up_to: bool,
    /// The total divided is the X announced (rule 601.2d).
    pub divide_x: bool,
    /// Rule 601.2d: the total divided depends on which of these pays the
    /// ability's cost ("damage equal to that Equipment's mana value divided
    /// as you choose"), so `divide_total` is none until one is named: ask
    /// again with it (`TargetQuery::paid_with`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub divide_paid_with: Vec<ObjectId>,
    /// Rule 601.2c: "up to N" / "exactly N target ..." (with `any_number`):
    /// at most N targets, as computed now (with the `x` given for a number
    /// that's the X announced); none when there's no such limit or it's the
    /// X still to be announced (`count_x`).
    pub max_count: Option<u32>,
    /// With `max_count` or `count_x`: exactly that many.
    pub exact: bool,
    /// The limit is the X still to be announced ("up to X target ...").
    pub count_x: bool,
    /// Which instance of the word "target" this spec is, counting from 0
    /// (rule 115.3): specs with the same `word` take different objects (a
    /// divided spec lists one once per unit); specs of different words may
    /// take the same one.
    pub word: usize,
    /// Rule 601.2c: the spec is described by an earlier target ("target
    /// land that player controls"), or counted by one ("up to X target
    /// cards, where X is the number of permanents target opponent
    /// controls"), so its `legal` choices or its `max_count` depend on the
    /// targets chosen before it: ask again with them
    /// (`TargetQuery::chosen`) once they're chosen.
    #[serde(default)]
    pub depends_on_earlier: bool,
    /// Rule 601.2c: an effect says at least one of the targets of the spell
    /// or ability must be one of these if able ("must choose at least one
    /// Flagbearer"): the ones among `legal` for this spec. Empty when
    /// nothing asks for one, or one of `TargetQuery::chosen` is one already.
    /// When only this target can still be one, `legal` lists nothing else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub must_include: Vec<Target>,
    /// With `must_include`, what must be among the targets: "at least one
    /// Flagbearer permanent".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub must_include_label: Option<String>,
    pub legal: Vec<Target>,
}

/// The units a divided `spec` divides now (rule 601.2d), with `x` the X
/// announced; none when it isn't divided or divides the X still to be
/// announced.
pub(crate) fn divided_units(
    state: &GameState,
    spec: &TargetSpec,
    controller: PlayerId,
    source: Option<ObjectId>,
    x: Option<u32>,
) -> Option<u32> {
    let mut total = spec.divided_total()?;
    match x {
        // Rules 107.3a / 601.2b: X is announced before the division
        // (601.2d), so a total naming X reads the X given.
        Some(x) => {
            total.fix_x(x);
            Some(state.evaluate_amount(&total, controller, source).max(0) as u32)
        }
        None if total == Amount::X => None,
        None => state.divided_total(spec, controller, source),
    }
}

/// Whether the total `spec` divides depends on what pays the cost (rule
/// 601.2d).
fn divides_by_cost(spec: &TargetSpec) -> bool {
    struct Paid(bool);
    impl crate::walk::Visitor for Paid {
        fn objects(&mut self, o: &mut crate::effect::Objects) -> bool {
            use crate::effect::Objects;
            self.0 |= matches!(o, Objects::PaidForCost | Objects::PermanentsPaidForCost);
            true
        }
    }
    let mut paid = Paid(false);
    if let Some(mut total) = spec.divided_total() {
        crate::walk::Walk::walk(&mut total, &mut paid);
    }
    paid.0
}

/// Rule 601.2d: what the spell or ability whose targets `query` asks for
/// divides among them, by its effect.
fn what_is_divided(
    state: &GameState,
    query: &TargetQuery,
    source: Option<ObjectId>,
) -> Option<Divided> {
    let of_spell = |id: ObjectId, modes: &[usize]| {
        let card = crate::engine::text::as_cast(state, &state.object(id)?.card);
        let spell = card.spell_ability()?;
        modes
            .iter()
            .filter_map(|m| spell.modes.get(*m))
            .map(|mode| &mode.effect)
            .chain([&spell.effect])
            .find_map(Divided::by)
    };
    let modes: Vec<usize> = query.mode.into_iter().chain(query.modes.clone()).collect();
    if let Some(id) = query.source {
        let Some(i) = query.ability else {
            return of_spell(id, &modes);
        };
        let form = activated_form_of(state, id, state.ability_list(id).get(i))?;
        return modes
            .iter()
            .filter_map(|m| form.modes.get(*m))
            .map(|mode| &mode.effect)
            .chain([&form.effect])
            .find_map(Divided::by);
    }
    match state.pending.as_ref()? {
        // A spell whose mode was just chosen for its caster is on the stack.
        Decision::TriggerTargets { spell: Some(_), .. } => {
            let id = source?;
            let modes: Vec<usize> =
                (0..state.object(id)?.card.spell_ability()?.modes.len()).collect();
            of_spell(id, &modes)
        }
        Decision::TriggerTargets { .. } => Divided::by(&state.pending_triggers.first()?.effect),
        Decision::EffectChoice {
            choice: EffectChoice::NewTargets { entry, .. },
            ..
        } => {
            let entry = state.stack.get(*entry)?;
            match &entry.source {
                crate::stack::StackSource::Spell(id) => {
                    let modes: Vec<usize> =
                        entry.mode.into_iter().chain(entry.modes.clone()).collect();
                    of_spell(*id, &modes)
                }
                crate::stack::StackSource::Ability { effect, .. } => Divided::by(effect),
            }
        }
        _ => None,
    }
}

/// Rule 601.2d: each total that depends on what pays the cost of
/// `source`'s ability, known for `payment`.
pub(crate) fn fix_totals_paid(
    state: &GameState,
    specs: &mut [TargetSpec],
    player: PlayerId,
    source: ObjectId,
    costs: &[crate::ability::Cost],
    payment: &crate::action::Payment,
) {
    for spec in specs.iter_mut().filter(|spec| divides_by_cost(spec)) {
        let mut ctx = crate::state::ResolutionContext::new(player, source);
        ctx.paid_for_cost =
            crate::engine::costs::to_be_paid_with(state, player, source, costs, payment);
        let total = spec.divided_total();
        spec.divide_total = total
            .map(|total| Amount::Fixed(crate::engine::resolve::amount(state, &ctx, &total).max(0)));
    }
}

/// The target specs of what `player` is about to do (`query`), each with
/// its legal choices right now: what the spell being cast can't target as
/// it's cast left out (rule 601.2c), and restrictions naming X reading the
/// X announced. `Err` for a source or ability that doesn't exist or can't
/// be cast or activated that way.
pub fn target_options(
    state: &GameState,
    player: PlayerId,
    query: &TargetQuery,
) -> Result<Vec<TargetOptions>, String> {
    // Rule 400.11b: a card outside the game, as it's brought in to be cast.
    if let Some(index) = query.outside {
        let (staged, id) = super::brought_in(state, player, index)
            .ok_or_else(|| format!("no card {index} outside the game"))?;
        let query = TargetQuery {
            source: Some(id),
            outside: None,
            ..query.clone()
        };
        return target_options(&staged, player, &query);
    }
    let (source, ability, mode, x) = (query.source, query.ability, query.mode, query.x);
    // Rule 709.3a: casting a split card's half targets what that half says.
    let halved;
    let state = match (query.half, source, ability) {
        (Some(half), Some(id), None) => {
            halved =
                as_half(state, id, half).ok_or_else(|| format!("{} isn't a split card", id.0))?;
            &halved
        }
        // Rule 702.102a: cast fused, it targets what both halves say.
        (None, Some(id), None) if query.fused => {
            halved = super::as_fused(state, id)
                .ok_or_else(|| format!("{} can't be cast fused", id.0))?;
            &halved
        }
        _ => state,
    };
    // Rule 712.8c: casting a modal double-faced card's back face targets
    // what that face says.
    let turned;
    let state = match (source, ability) {
        (Some(id), None) if query.back_face => {
            turned = back_face_up(state, id)?;
            &turned
        }
        // Rule 712.8a: cast transformed, it targets what its back face
        // says.
        // Rule 702.148b: cast for its cleave cost, it targets what its
        // cleaved text says.
        (Some(id), None) if query.cleaved => {
            turned = super::text_changed_up(state, id, crate::action::AlternativeCost::Cleave)
                .ok_or_else(|| format!("{} has no cleave", id.0))?;
            &turned
        }
        // Rule 702.96b: cast for its overload cost, it targets what its
        // overloaded text says ("each" for "target").
        (Some(id), None) if query.overloaded => {
            turned = super::text_changed_up(state, id, crate::action::AlternativeCost::Overload)
                .ok_or_else(|| format!("{} has no overload", id.0))?;
            &turned
        }
        // Rule 702.103b: cast bestowed, it targets a creature to enchant.
        (Some(id), None) if query.bestowed => {
            turned =
                super::bestowed_up(state, id).ok_or_else(|| format!("{} has no bestow", id.0))?;
            &turned
        }
        // Rule 702.140a: cast for its mutate cost, it targets a creature.
        (Some(id), None) if query.mutating => {
            turned = super::mutating(state, id).ok_or_else(|| format!("{} has no mutate", id.0))?;
            &turned
        }
        (Some(id), None) if query.transformed || super::pending_turned_cast(state, id) => {
            turned = super::transformed_up(state, id)
                .ok_or_else(|| format!("{} can't be cast transformed", id.0))?;
            &turned
        }
        _ => state,
    };
    // Rule 716.3b: cast as an Adventure, the spell targets what the
    // Adventure does.
    let adventured;
    let state = match source {
        Some(id) if query.adventure => {
            adventured =
                as_adventure(state, id).ok_or_else(|| format!("{} has no Adventure", id.0))?;
            &adventured
        }
        _ => state,
    };
    // Rule 702.47d: it targets what the cards spliced onto it do too.
    let spliced;
    let state = match source {
        Some(id) if ability.is_none() && !query.splice.is_empty() => {
            let payment = crate::action::Payment {
                additional: query
                    .splice
                    .iter()
                    .map(|c| crate::action::AdditionalCost::Splice(*c))
                    .collect(),
                ..crate::action::Payment::default()
            };
            let mut s = state.clone();
            crate::mechanics::splice::begin_casting(&mut s, player, id, &payment)
                .map_err(|e| e.to_string())?;
            spliced = s;
            &spliced
        }
        _ => state,
    };
    // Rule 601.2c: its number of targets may count how often a cost chosen
    // before them (601.2b) is paid. Rules 202.3e / 601.2a: so may its mana
    // value, the X announced with it on the stack by then ("protection from
    // mana value 3 or less").
    let paid;
    let state = match source {
        Some(id)
            if ability.is_none()
                && (x.is_some()
                    || query.times_kicked > 0
                    || !query.repeated.is_empty()
                    || query.creature_type.is_some()) =>
        {
            let mut s = match x {
                Some(x) => with_x_announced(state, id, x),
                None => state.clone(),
            };
            if let Some(spell) = s.object_mut(id) {
                spell.costs_paid.times_kicked = query.times_kicked;
                spell.costs_paid.repeatable = query.repeated.clone();
                // Rules 601.2b-c: "of the creature type of your choice".
                if query.creature_type.is_some() {
                    spell.chosen_creature_type = query.creature_type.clone();
                }
            }
            paid = s;
            &paid
        }
        _ => state,
    };
    let _layers = state.layer_session();
    // Rules 603.3d / 115.1: a trigger's targets another player chooses are
    // judged for the ability's controller.
    let chooser = match (&state.pending, source) {
        (Some(Decision::TriggerTargets { spell: None, .. }), None) => state
            .pending_triggers
            .first()
            .map_or(player, |t| t.controller),
        _ => player,
    };
    let (mut specs, src): (Vec<TargetSpec>, Option<ObjectId>) = match source {
        Some(id) => {
            let obj = state.object(id).ok_or_else(|| format!("no object {id}"))?;
            let abilities = state.ability_list(id);
            match ability {
                Some(i) => match activated_form_of(state, id, abilities.get(i)) {
                    // Rules 700.2 / 700.2a: a modal ability's targets are its
                    // chosen mode's.
                    Some(form) if !form.modes.is_empty() && mode.is_some() => {
                        match mode.and_then(|m| form.modes.get(m)) {
                            Some(chosen) => (chosen.targets.clone(), Some(id)),
                            None => {
                                return Err(format!(
                                    "ability {i} of {} has {} modes",
                                    obj.card.name,
                                    form.modes.len()
                                ));
                            }
                        }
                    }
                    // Rule 602.2b: an opponent chooses a target "of an
                    // opponent's choice".
                    Some(form) => (
                        form.targets
                            .into_iter()
                            .filter(|spec| !spec.chosen_by_opponent)
                            .collect(),
                        Some(id),
                    ),
                    None => {
                        return Err(format!("ability {i} of {} is not activated", obj.card.name));
                    }
                },
                None => {
                    let card = crate::engine::text::as_cast(state, &obj.card);
                    let specs = if let Some(target) = crate::mechanics::mutate::targets(obj) {
                        target
                    } else if query.modes.is_empty() {
                        spell_specs(&card, mode, query.kicked)
                    } else {
                        multi_mode_specs(&card, &query.modes, query.kicked)
                    };
                    let specs = specs
                        .into_iter()
                        // Rules 702.194b-c: cast using teamwork or not.
                        .filter(|spec| spec.teamwork.is_none_or(|t| t == query.teamwork))
                        // Rule 702.174m: targets chosen only if the gift was
                        // promised (or only if it wasn't).
                        .filter(|spec| spec.gift.is_none_or(|g| g == query.gift))
                        // Rule 702.166d: targets chosen only if bargained
                        // (or only if not).
                        .filter(|spec| spec.optional_cost.is_none_or(|o| o == query.optional_cost))
                        // Rules 702.113a-b: the awaken target only when
                        // awakened.
                        .filter(|spec| !spec.awaken || query.awaken)
                        // Rule 601.2c: targets chosen only if it's cast
                        // under a condition.
                        .filter(|spec| spec.chosen_as_cast(state, player, id))
                        // Rule 601.2c: an opponent chooses that target.
                        .filter(|spec| !spec.chosen_by_opponent)
                        .collect();
                    let specs = crate::mechanics::splice::with_spliced_targets(&obj.card, specs);
                    (specs, Some(id))
                }
            }
        }
        None => match &state.pending {
            Some(decision) => decision_target_specs(state, decision),
            None => (vec![], None),
        },
    };
    // Rule 115.1: targets chosen at random aren't chosen by the player:
    // nothing to offer.
    specs.retain(|spec| !spec.at_random);
    // Rules 107.3a / 602.2b: a target restriction naming X reads the X
    // announced.
    if let Some(x) = x {
        for spec in &mut specs {
            if let TargetFilter::Object(filter) = &mut spec.filter {
                filter.fix_x(x);
            }
        }
    }
    // Rules 601.2b-c: the creature type isn't chosen yet: any may be.
    if let (Some(id), None, None) = (src, ability, &query.creature_type)
        && state.object(id).is_some_and(|o| {
            crate::engine::casting::asks_creature_type(&o.card, query.optional_cost)
        })
    {
        let of_the_type =
            crate::target::Predicate::Source(crate::target::SourceRelation::ChosenType);
        for spec in &mut specs {
            if let TargetFilter::Object(filter) = &mut spec.filter {
                *filter = filter.clone().without(&of_the_type);
            }
        }
    }
    // Rule 601.2d: a total that depends on what pays the ability's cost is
    // known once that is, or when only one thing can.
    let mut could_pay = vec![];
    if let (Some(id), Some(i)) = (src, ability)
        && specs.iter().any(divides_by_cost)
        && let Some(form) = activated_form_of(state, id, state.ability_list(id).get(i))
    {
        for cost in &form.costs {
            if let crate::ability::Cost::Unattach(filter) = cost {
                could_pay.extend(crate::engine::costs::attached_for_cost(
                    state, player, id, filter,
                ));
            }
        }
        if could_pay.len() < 2 || !query.paid_with.is_empty() {
            could_pay.clear();
            let payment = crate::action::Payment {
                additional: query
                    .paid_with
                    .iter()
                    .map(|id| crate::action::AdditionalCost::Unattach(*id))
                    .collect(),
                ..Default::default()
            };
            fix_totals_paid(state, &mut specs, player, id, &form.costs, &payment);
        }
    }
    // Rule 601.2c: what the spell being cast says can't be chosen as it's
    // cast (`GameState::allowed_as_cast_target`).
    let cast_card = match (src, ability) {
        (Some(id), None) => state.object(id).map(|o| o.card.clone()),
        _ => None,
    };
    let what_divided = match specs.iter().any(|spec| spec.divided_total().is_some()) {
        true => what_is_divided(state, query, src),
        false => None,
    };
    // Rules 115.7 / 707.10c: what the spell or ability given new targets
    // has now, and whether each must change.
    let new_targets: Option<(&[Target], bool)> = match &state.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::NewTargets {
                    current,
                    must_change,
                    ..
                },
            ..
        }) if source.is_none() => Some((current, *must_change)),
        _ => None,
    };
    let mut word = 0;
    // Rule 115.3: which of `specs` are the same instance of "target".
    let words: Vec<usize> = specs
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            word += usize::from(i > 0 && spec.separate_word);
            word
        })
        .collect();
    let mut options: Vec<TargetOptions> = specs
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let word = words[i];
            // Rule 601.2c: given the targets chosen before it, when they are.
            let chosen = query.chosen.get(..i);
            let counted_by_earlier = i > 0
                && spec
                    .max_count
                    .as_ref()
                    .is_some_and(crate::engine::targets::refers_to_targets);
            // Rule 115.3: "each mode must target a different player".
            let apart_from = |j: usize| {
                spec.different_from == Some(j) || (spec.each_different && specs[j].each_different)
            };
            // Rule 601.2c: "two target creatures that share a creature type".
            let together: Vec<&Together> = specs
                .iter()
                .zip(&words)
                .filter(|(_, its)| **its == word)
                .flat_map(|(spec, _)| &spec.together)
                .filter(|r| r.broken_for_good())
                .collect();
            let with_another = !together.is_empty() && i > 0 && words[i - 1] == word;
            let depends_on_earlier = i > 0
                && (crate::engine::targets::described_by_targets(spec)
                    || counted_by_earlier
                    || (0..i).any(apart_from)
                    || with_another
                    || spec.related_to_another());
            let mut legal = state.legal_targets_given(
                spec,
                Asker::new(chooser, src)
                    .choosing(chosen.map_or(ChosenTargets::NotYet, ChosenTargets::These)),
                match ability {
                    Some(_) => crate::stack::TargetedBy::ActivatedAbility,
                    None => state.targeting_with(src),
                },
            );
            if let (Some(card), Some(id)) = (&cast_card, src) {
                legal.retain(|t| state.allowed_as_cast_target(card, t, chooser, id));
            }
            if let Some((now, must_change)) = new_targets {
                let its = crate::engine::targets::chosen_for(&specs, now, i);
                match (&its[..], must_change) {
                    // Rule 601.2c: with none chosen for it, it gets none.
                    ([], _) => legal.clear(),
                    // Rule 115.7a: "change the target": the one it has is
                    // no choice (several may change places, 115.7e).
                    ([one], true) => legal.retain(|t| t != one),
                    (_, true) => {}
                    // Rule 115.7d: one may stay even if it's illegal now.
                    (_, false) => {
                        for t in its {
                            if !legal.contains(&t) && is_there(state, t) {
                                legal.push(t);
                            }
                        }
                    }
                }
            }
            // "Controlled by the same player", "attached to that creature".
            if let Some(chosen) = chosen {
                legal.retain(|t| {
                    crate::engine::targets::related_target_ok(state, spec, *t, chosen)
                        && !(0..i).any(|j| apart_from(j) && chosen.get(j) == Some(t))
                });
                if with_another {
                    let source = src.unwrap_or(crate::ids::ObjectId(u32::MAX));
                    let ctx = crate::state::ResolutionContext::new(chooser, source);
                    let object = |t: &Target| match t {
                        Target::Object(id) => Some(*id),
                        _ => None,
                    };
                    let mut ids: Vec<ObjectId> = chosen
                        .iter()
                        .zip(&words)
                        .filter(|(_, its)| **its == word)
                        .filter_map(|(t, _)| object(t))
                        .collect();
                    legal.retain(|t| {
                        let Some(id) = object(t) else { return true };
                        ids.push(id);
                        let holds = together
                            .iter()
                            .all(|r| crate::engine::targets::together_holds(state, r, &ids, &ctx));
                        ids.pop();
                        holds
                    });
                }
            }
            // Rule 601.2c: the number of targets the text defines, computed
            // as they're chosen; one an earlier target counts isn't known
            // before that target is.
            let (max_count, count_x) = match (&spec.max_count, x) {
                (None, _) => (None, false),
                (Some(Amount::X), Some(x)) => (Some(x), false),
                (Some(Amount::X), None) => (None, true),
                (Some(amount), _) if counted_by_earlier => (
                    chosen.map(|chosen| {
                        let source = src.unwrap_or(crate::ids::ObjectId(u32::MAX));
                        let mut ctx = crate::state::ResolutionContext::new(chooser, source);
                        ctx.targets = chosen.iter().copied().map(Some).collect();
                        ctx.x = x.unwrap_or(0);
                        crate::engine::resolve::amount(state, &ctx, amount).max(0) as u32
                    }),
                    false,
                ),
                (Some(amount), _) => (
                    Some(state.evaluate_amount(amount, chooser, src).max(0) as u32),
                    false,
                ),
            };
            let divide_paid_with = match divides_by_cost(spec) {
                true => could_pay.clone(),
                false => vec![],
            };
            let divided = match divide_paid_with.is_empty() {
                true => divided_units(state, spec, chooser, src, x),
                false => None,
            };
            let description = describe_spec(spec, what_divided.as_ref());
            let prompt = super::describe::describe_spec_prompt(
                spec,
                max_count,
                (what_divided.as_ref(), divided),
            );
            // Rules 601.2c-d: "exactly N" takes N, "divided among one or two"
            // at least one, and an "if able" one a legal choice if it has any.
            let exactly_some = spec.exact_count && max_count.is_some_and(|n| n > 0);
            let optional = !spec.required(|| !legal.is_empty()) && !exactly_some;
            let none_label = optional.then(|| {
                if spec.any_number && max_count != Some(1) {
                    tr!("targets-none-several")
                } else {
                    tr!("targets-none-one")
                }
            });
            let limit_label = match (divided, max_count) {
                (Some(_), Some(n)) if spec.exact_count => Some(tr!("targets-exactly", count = n)),
                (Some(_), Some(n)) => Some(tr!("targets-at-most", count = n)),
                _ => None,
            };
            let need = match max_count {
                Some(n) if spec.exact_count => n as usize,
                _ => usize::from(!optional),
            };
            let warning = if legal.is_empty() && need > 0 {
                Some(tr!("targets-no-legal"))
            } else if legal.len() < need {
                Some(tr!("targets-only-legal", count = legal.len()))
            } else {
                None
            };
            TargetOptions {
                description,
                prompt,
                which: None,
                none_label,
                limit_label,
                warning,
                optional,
                any_number: spec.any_number,
                divide_total: divided,
                divide_up_to: spec.divide_up_to,
                divide_x: spec.divided_total() == Some(Amount::X),
                divide_paid_with,
                max_count,
                exact: spec.exact_count,
                count_x,
                word,
                depends_on_earlier,
                must_include: vec![],
                must_include_label: None,
                legal,
            }
        })
        .collect();
    say_which(state, query, src, &specs, &mut options);
    // Triggered abilities and new targets aren't affected.
    if source.is_some() {
        require_targets(state, player, &query.chosen, &mut options);
    }
    if let (Some(id), Some(card)) = (src, &cast_card) {
        targets_for_flash(state, player, id, card, query, &mut options);
    }
    Ok(options)
}

/// Rule 115.3: fills in `TargetOptions::which` when two targets are asked for
/// in the same words.
fn say_which(
    state: &GameState,
    query: &TargetQuery,
    src: Option<ObjectId>,
    specs: &[TargetSpec],
    options: &mut [TargetOptions],
) {
    if crate::i18n::wordless() {
        return;
    }
    let what: Vec<String> = specs.iter().map(super::describe::what_it_targets).collect();
    // Only what's asked for in the same words needs it.
    if !(0..what.len()).any(|i| what[..i].contains(&what[i])) {
        return;
    }
    // Each "target" of the text takes the next of `specs`, or as many as it
    // says ("two target creatures"); when they don't pair up so, there's
    // nothing to say.
    let said = super::printed::targets_said(&words_of_query(state, query, src));
    let mut of: Vec<usize> = vec![];
    for (k, one) in said.iter().enumerate() {
        let Some(spec) = specs.get(of.len()) else {
            return;
        };
        let several = spec.max_count.is_some() || spec.any_number || spec.divided_total().is_some();
        let takes = if several { 1 } else { one.count };
        let next = of.len()..of.len() + takes;
        let fits = |i: usize| match specs.get(i).map(|spec| &spec.filter) {
            Some(TargetFilter::AnyTarget) => true,
            Some(_) => one.may_be(&what[i]),
            None => false,
        };
        if !next.clone().all(fits) {
            return;
        }
        of.extend(next.map(|_| k));
    }
    let apart = |i: usize| (0..i).any(|j| of[i] != of[j] && what[i] == what[j]);
    if of.len() != options.len() || !(0..of.len()).any(apart) {
        return;
    }
    for (option, k) in options.iter_mut().zip(of) {
        let text = crate::i18n::card_text(&said[k].text);
        option.which = Some(match said[k].place {
            Some(place) => tr!("targets-which-of", place = place, text = text),
            None => text,
        });
    }
}

/// The printed words that name the targets `query` asks for: its chosen
/// modes', the ability's, or the card's.
fn words_of_query(state: &GameState, query: &TargetQuery, src: Option<ObjectId>) -> Vec<String> {
    let modes: Vec<usize> = query.mode.into_iter().chain(query.modes.clone()).collect();
    let chosen = |labels: Vec<String>| -> Vec<String> {
        modes
            .iter()
            .filter_map(|m| labels.get(*m).cloned())
            .collect()
    };
    let Some(id) = query.source else {
        return match &state.pending {
            Some(Decision::TriggerTargets { spell: None, .. }) => {
                state.pending_triggers.first().and_then(|t| {
                    super::printed::ability(t.text.as_deref(), t.created_by.as_deref(), true)
                })
            }
            Some(Decision::TriggerTargets { .. }) => {
                src.and_then(|id| super::printed::card_words(state, id))
            }
            _ => None,
        }
        .into_iter()
        .collect();
    };
    if let Some(i) = query.ability {
        let Some(form) = activated_form_of(state, id, state.ability_list(id).get(i)) else {
            return vec![];
        };
        if !modes.is_empty() {
            let text = form.text.as_deref();
            return chosen(super::abilities::mode_labels(state, id, text, &form.modes));
        }
        return form.text.into_iter().collect();
    }
    if !modes.is_empty() {
        let spell = state.object(id).and_then(|o| o.card.spell_ability());
        return spell.map_or(vec![], |s| {
            chosen(super::abilities::mode_labels(state, id, None, &s.modes))
        });
    }
    super::printed::card_words(state, id).into_iter().collect()
}

/// Whether the target is still in the game, to be shown.
fn is_there(state: &GameState, target: Target) -> bool {
    match target {
        Target::Object(id) => {
            state.object(id).is_some() || state.stack.iter().any(|e| e.ability_id == Some(id))
        }
        Target::Player(p) => state.players_in_game().any(|q| q == p),
        Target::Unchosen => false,
    }
}

/// Rules 601.2a-c: `state` as `card` is being cast with `x` announced, when
/// its targets are chosen.
pub(crate) fn with_x_announced(state: &GameState, card: ObjectId, x: u32) -> GameState {
    let mut proposed = state.clone();
    if let Some(o) = proposed.object_mut(card) {
        o.x = x;
    }
    proposed.casting_targets = Some((card, vec![]));
    proposed
}

/// Rule 601.3d: a spell that may be cast now only "as though it had flash if
/// it targets [a permanent you control]": the last target left to choose,
/// when none of those chosen meets the condition, must.
fn targets_for_flash(
    state: &GameState,
    player: PlayerId,
    id: ObjectId,
    card: &std::sync::Arc<CardDefinition>,
    query: &TargetQuery,
    options: &mut [TargetOptions],
) {
    if state.pending.is_some() || state.priority != Some(player) {
        return;
    }
    let mut payment = crate::action::Payment::default();
    if query.optional_cost {
        payment
            .additional
            .push(crate::action::AdditionalCost::OptionalCost);
    }
    let card = crate::engine::text::as_cast(state, card);
    let needed = |targets: &[Target]| {
        let x = query.x.unwrap_or(0);
        crate::engine::casting::needs_targets_for_flash(
            state, player, id, &card, x, &payment, targets,
        )
    };
    let Some((last, before)) = options.split_last_mut() else {
        return;
    };
    if before.len() != query.chosen.len()
        || (last.any_number && last.max_count != Some(1))
        || !needed(&query.chosen)
    {
        return;
    }
    last.legal.retain(|t| {
        let mut targets = query.chosen.clone();
        targets.push(*t);
        !needed(&targets)
    });
    if last.legal.is_empty() && !last.optional {
        last.warning = Some(tr!("targets-no-legal"));
    }
}

/// Rule 601.2c: marks in `options` what an effect says `player` must choose
/// at least one of as a target if able (`StaticAbility::MustTargetIfAble`),
/// given the targets `chosen` so far.
fn require_targets(
    state: &GameState,
    player: PlayerId,
    chosen: &[Target],
    options: &mut [TargetOptions],
) {
    let required = crate::engine::targets::required_targets(state, player);
    let Some(unmet) = required
        .iter()
        .find(|r| !chosen.iter().any(|t| r.met_by(state, t)))
    else {
        return;
    };
    for o in options.iter_mut() {
        o.must_include = o
            .legal
            .iter()
            .copied()
            .filter(|t| unmet.met_by(state, t))
            .collect();
        if !o.must_include.is_empty() {
            o.must_include_label = Some(tr!(
                "targets-must-include",
                what = super::describe::describe_filter(&unmet.what)
            ));
        }
    }
    // The targets not chosen yet that can be one: the only one must be.
    let mut open = options
        .iter_mut()
        .enumerate()
        .filter(|(i, o)| *i >= chosen.len() && !o.must_include.is_empty())
        .map(|(_, o)| o);
    if let (Some(only), None) = (open.next(), open.next())
        && (!only.any_number || only.max_count == Some(1))
    {
        only.legal = only.must_include.clone();
    }
}

/// The targets the pending `decision` asks for, with the object whose
/// ability or spell they're for: a trigger's (rule 603.3d), or a spell's or
/// ability's new targets (115.7); none for any other decision. Every
/// decision and effect choice is listed (no `_` arm), so a new one fails to
/// compile here until someone decides whether it chooses targets.
fn decision_target_specs(
    state: &GameState,
    decision: &Decision,
) -> (Vec<TargetSpec>, Option<ObjectId>) {
    use EffectChoice as C;
    match decision {
        Decision::TriggerTargets { specs, spell, .. } => {
            let src = spell.or_else(|| state.pending_triggers.first().map(|t| t.source));
            (specs.clone(), src)
        }
        Decision::EffectChoice { choice, .. }
        | Decision::ReplacementEffectChoice { choice, .. } => match choice {
            C::NewTargets { entry, specs, .. } => (
                specs.clone(),
                state.stack.get(*entry).map(|e| e.source_object()),
            ),
            // Objects, players, cards, numbers or words chosen among what
            // the choice lists itself; no targets.
            C::Discard { .. }
            | C::DiscardToLibrary { .. }
            | C::SacrificeOrDiscard { .. }
            | C::Behold { .. }
            | C::Blight { .. }
            | C::Sacrifice { .. }
            | C::TopOrBottom { .. }
            | C::MutateOver { .. }
            | C::TapAnyNumber { .. }
            | C::CastCopy { .. }
            | C::CastOneOfCopies { .. }
            | C::CastAnyOf { .. }
            | C::CastIfAble { .. }
            | C::Untap { .. }
            | C::SeparatePiles { .. }
            | C::ChoosePile { .. }
            | C::GrantPlay { .. }
            | C::ChooseObjects { .. }
            | C::Scry { .. }
            | C::Fateseal { .. }
            | C::Surveil { .. }
            | C::ChooseCards { .. }
            | C::FromOutsideGame { .. }
            | C::RevealFromOutsideGame { .. }
            | C::ChooseRevealedFromOutsideGame { .. }
            | C::SearchWithOutsideGame { .. }
            | C::ChooseFoundCards { .. }
            | C::RemoveCounters { .. }
            | C::CounterKind { .. }
            | C::AttackTarget { .. }
            | C::Fight { .. }
            | C::DamageRecipient { .. }
            | C::ChangeText { .. }
            | C::ChangeCreatureType { .. }
            | C::CreatureType
            | C::CreatureTypeAmong { .. }
            | C::CreatureTypeOtherThan { .. }
            | C::CardName { .. }
            | C::Color
            | C::CardType
            | C::PermanentType
            | C::CardTypeAmong { .. }
            | C::FriendOrFoe { .. }
            | C::Colors
            | C::Number { .. }
            | C::NumberAmong { .. }
            | C::Vote { .. }
            | C::BidLife { .. }
            | C::ActivateManaAbilities { .. }
            | C::ChooseDungeon { .. }
            | C::ChooseRoom { .. }
            | C::BasicLandType
            | C::LandType
            | C::PlaneswalkerType
            | C::NonbasicLandType
            | C::SecondBasicLandType
            | C::DivideDamage { .. }
            | C::DistributeCounters { .. }
            | C::HybridMana { .. }
            | C::OrderTimestamps { .. }
            | C::OrderCards { .. }
            | C::ArrangeGraveyard { .. }
            | C::LibraryPositions { .. }
            | C::ChoiceOf { .. }
            | C::ApplyReplacement { .. }
            | C::AssignItsDamageYourself { .. }
            | C::Optional { .. }
            | C::Proliferate { .. }
            | C::ChooseCost { .. }
            | C::PayCost { .. } => (vec![], None),
        },
        // Choices made among what the decision lists, or declarations with
        // their own actions; no targets.
        Decision::Mulligan { .. }
        | Decision::PutOnBottom { .. }
        | Decision::DeclareAttackers { .. }
        | Decision::DeclareBlockers { .. }
        | Decision::AssignCombatDamage { .. }
        | Decision::Discard { .. }
        | Decision::LegendRule { .. }
        | Decision::ChooseAttackers { .. }
        | Decision::DivideBlockers { .. }
        | Decision::TriggerMode { .. }
        | Decision::EnterChoice { .. }
        | Decision::EnterAsCopy { .. }
        | Decision::MaySkipStep { .. }
        | Decision::UntapStep { .. }
        | Decision::MaySkipTurn { .. }
        | Decision::EnterChooseObject { .. }
        | Decision::EnterExiling { .. }
        | Decision::EnterSacrificing { .. }
        | Decision::EnterRevealing { .. }
        | Decision::EnterOnlyIf { .. }
        | Decision::ChoosePlayer { .. }
        | Decision::ChooseEnchanted { .. }
        | Decision::Miracle { .. }
        | Decision::RevealDrawn { .. }
        | Decision::ChooseSpellMode { .. }
        | Decision::Assist { .. }
        | Decision::PayAssisted { .. }
        | Decision::ChooseTargetOfOpponentsChoice { .. }
        | Decision::ChooseManaForChosenPlayer { .. }
        | Decision::DiceRolled { .. }
        | Decision::ChooseSector { .. }
        | Decision::OpeningHand { .. }
        | Decision::PreventionShieldChoice { .. }
        | Decision::ShieldRecipientChoice { .. }
        | Decision::OptionalReplacement { .. }
        | Decision::OptionalRedirection { .. }
        | Decision::OrderLibraryCards { .. }
        | Decision::OrderGraveyardCards { .. }
        | Decision::PreventionDivisionChoice { .. }
        | Decision::OptionalPreventionChoice { .. } => (vec![], None),
    }
}

/// What casting `card` targets (rule 601.2c), kicked or not; nothing for
/// an invalid mode.
pub(crate) fn spell_specs(
    card: &CardDefinition,
    mode: Option<usize>,
    kicked: bool,
) -> Vec<TargetSpec> {
    card.cast_target_specs_kicked(mode, kicked)
        .unwrap_or_default()
}

/// What casting `card` with several chosen `modes` targets (rule 700.2d),
/// kicked or not; nothing for an invalid choice of modes.
pub(crate) fn multi_mode_specs(
    card: &CardDefinition,
    modes: &[usize],
    kicked: bool,
) -> Vec<TargetSpec> {
    // Rule 700.2d: as many as "choose [N] instead" allows, if this many is
    // more than the spell otherwise chooses (the engine checks the
    // condition as it's cast).
    let base = card.spell_ability().map_or(1, |s| s.choose.max(1)) as usize;
    let more = card.more_modes().is_some_and(|(_, min, max)| {
        (min as usize..=max as usize).contains(&modes.len()) && modes.len() > base
    });
    card.cast_target_specs_for_modes(modes, more)
        .unwrap_or_default()
        .into_iter()
        .filter(|spec| spec.kicked.is_none_or(|k| k == kicked))
        .collect()
}

/// Rule 107.3a: whether `spec` names X: its number of targets, the total
/// it divides or a restriction on its targets.
pub(crate) fn names_x(spec: &TargetSpec) -> bool {
    let has_x = |a: &Amount| {
        let mut fixed = a.clone();
        fixed.fix_x(0);
        fixed != *a
    };
    spec.max_count.as_ref().is_some_and(has_x)
        || spec.divided_total().as_ref().is_some_and(has_x)
        || matches!(&spec.filter, TargetFilter::Object(f) if f.names_x())
}

/// How many choices of targets `first_legal_targets` tries.
const TARGET_BUDGET: usize = 500;

/// A legal choice of targets for `specs` of `player`'s spell or ability
/// `source` (rule 601.2c), `None` if there is none (within the budget):
/// each required target among its legal choices, tried together so targets
/// bound to each other ("controlled by the same opponent", "controlled by
/// different players", rule 115.3's different objects for one "target")
/// are found; an optional one ("up to one", the second of "one or two")
/// left unchosen; a divided spec's units (601.2d) all on one target. With
/// `cast`, what that spell can't target as it's cast is left out.
pub fn first_legal_targets(
    state: &GameState,
    specs: &[TargetSpec],
    player: PlayerId,
    source: ObjectId,
    x: Option<u32>,
    cast: Option<&CardDefinition>,
) -> Option<Vec<Target>> {
    first_legal_targets_preferring(state, specs, player, source, x, cast, None)
}

/// Which targets [`first_legal_targets_preferring`] tries first.
pub(crate) struct Preference<'a> {
    /// How a target does for the spec with this index (of those its
    /// controller chooses): lower first. One below 0 is tried before leaving
    /// a target that may be unchosen so.
    pub rank: &'a dyn Fn(usize, &Target) -> i64,
    /// Of "any number of targets", as many as there are below 0, instead of
    /// one.
    pub most: bool,
}

/// The legal targets for `specs` (as [`first_legal_targets`] has them) the
/// spell or ability costs least with, when that's less than with `targets`
/// (rules 601.2c / 601.2f: "this spell costs {3} less to cast if it targets
/// a tapped creature"). `mana` is what it costs with some targets.
#[allow(clippy::too_many_arguments)]
pub(crate) fn targets_it_costs_less_with(
    state: &GameState,
    specs: &[TargetSpec],
    player: PlayerId,
    source: ObjectId,
    x: Option<u32>,
    cast: Option<&CardDefinition>,
    targets: &[Target],
    mana: &dyn Fn(&[Target]) -> Option<u32>,
) -> Option<Vec<Target>> {
    // (More than anything when it can't be said.)
    let mana = |targets: &[Target]| mana(targets).map_or(i64::from(u32::MAX) + 1, i64::from);
    let now = mana(targets);
    // Each target in turn beside the others as they are.
    let rank = |spec: usize, t: &Target| {
        let mut with = targets.to_vec();
        if with.len() <= spec {
            with.resize(spec + 1, Target::Unchosen);
        }
        with[spec] = *t;
        mana(&with) - now
    };
    let preference = Preference {
        rank: &rank,
        most: true,
    };
    first_legal_targets_preferring(state, specs, player, source, x, cast, Some(preference))
        .filter(|found| mana(found) < now)
}

/// [`first_legal_targets`], those of a [`Preference`] first: targets that
/// change what casting costs, or when it may be cast.
pub(crate) fn first_legal_targets_preferring(
    state: &GameState,
    specs: &[TargetSpec],
    player: PlayerId,
    source: ObjectId,
    x: Option<u32>,
    cast: Option<&CardDefinition>,
    prefer: Option<Preference>,
) -> Option<Vec<Target>> {
    // Rules 601.2c / 602.2b: a target of an opponent's choice isn't named
    // by the caster (the opponent is asked as the action is taken).
    let own: Vec<TargetSpec>;
    let specs = if specs.iter().any(|spec| spec.chosen_by_opponent) {
        own = specs
            .iter()
            .filter(|spec| !spec.chosen_by_opponent)
            .cloned()
            .collect();
        &own[..]
    } else {
        specs
    };
    // Rule 115.1: targets chosen at random are named by nobody: none, if
    // each required one has a legal target for the game to pick.
    if specs.iter().any(|spec| spec.at_random) {
        let has = |spec: &TargetSpec| !state.legal_targets(spec, player, Some(source)).is_empty();
        return specs
            .iter()
            .all(|spec| spec.optional || spec.if_able || has(spec))
            .then(Vec::new);
    }
    // Rule 601.2c: "must choose at least one [filter] if able": tried first.
    let required = crate::engine::targets::required_targets(state, player);
    let mut ctx = crate::state::ResolutionContext::new(player, source);
    ctx.x = x.unwrap_or_default();
    // Each spec's choices, each the entries it puts in the target list.
    let choices: Vec<Vec<Vec<Target>>> = specs
        .iter()
        .enumerate()
        .map(|(index, spec)| {
            let units = divided_units(state, spec, player, Some(source), x).filter(|n| *n > 0);
            let legal = || {
                let mut legal = state.legal_targets(spec, player, Some(source));
                // Rule 601.2c: what can't be chosen as the spell is cast.
                if let Some(card) = cast {
                    legal.retain(|t| state.allowed_as_cast_target(card, t, player, source));
                }
                if let Some(prefer) = &prefer {
                    legal.sort_by_cached_key(|t| (prefer.rank)(index, t));
                }
                if !required.is_empty() {
                    legal.sort_by_key(|t| !required.iter().any(|r| r.met_by(state, t)));
                }
                legal
            };
            // Rule 601.2c: "exactly N target ...": N different ones.
            let exactly = match (&spec.max_count, spec.exact_count && spec.any_number) {
                (Some(n), true) => Some(state.evaluate_amount(n, player, Some(source)).max(0)),
                _ => None,
            };
            match units {
                Some(n) if spec.is_divided() && !legal().is_empty() => {
                    legal().into_iter().map(|t| vec![t; n as usize]).collect()
                }
                _ if exactly.is_some_and(|n| n > 0) => {
                    let legal = legal();
                    each_combination(legal.len(), exactly.unwrap_or(0) as usize)
                        .take(TARGET_BUDGET)
                        .map(|c| c.into_iter().map(|i| legal[i]).collect())
                        .collect()
                }
                _ if spec.any_number || spec.optional => match &prefer {
                    Some(prefer) => {
                        let mut better = legal();
                        better.retain(|t| (prefer.rank)(index, t) < 0);
                        let most = match spec.any_number && prefer.most {
                            true => better.len(),
                            false => 1,
                        };
                        (2..=most)
                            .rev()
                            .map(|n| better[..n].to_vec())
                            .chain(better.iter().map(|t| vec![*t]))
                            .chain(std::iter::once(vec![Target::Unchosen]))
                            .collect()
                    }
                    None => vec![vec![Target::Unchosen]],
                },
                _ => legal().into_iter().map(|t| vec![t]).collect(),
            }
        })
        .collect();
    if choices.iter().any(|c| c.is_empty()) {
        return None;
    }
    // Every combination (an odometer over the specs' choices).
    let mut at = vec![0; choices.len()];
    for _ in 0..TARGET_BUDGET {
        let mut targets: Vec<Target> = at
            .iter()
            .zip(&choices)
            .flat_map(|(&i, c)| c[i].iter().copied())
            .collect();
        while targets.last() == Some(&Target::Unchosen) {
            targets.pop();
        }
        if state.targets_legal(specs, &targets, player, Some(source))
            && crate::engine::targets::check_required_targets(
                state, specs, &targets, source, cast, &ctx,
            )
            .is_ok()
        {
            return Some(targets);
        }
        let mut j = 0;
        while j < at.len() {
            at[j] += 1;
            if at[j] < choices[j].len() {
                break;
            }
            at[j] = 0;
            j += 1;
        }
        if j == at.len() {
            return None;
        }
    }
    None
}
