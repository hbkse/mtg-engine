//! Space sculptor and sectors (rule 702.158).
//!
//! Space sculptor (702.158a) is a static ability,
//! `StaticAbility::SpaceSculptor` (`Ability::space_sculptor()`). While a
//! permanent has it, each creature without a sector designation gets one as
//! a state-based action (702.158c, 704.5u): its controller chooses which
//! (`Decision::ChooseSector`), the players who control no permanent with
//! space sculptor first. A permanent keeps its designation
//! (`GameObject::sector`, not copiable, 702.158b) until no player controls a
//! permanent with space sculptor or an ability whose source has it.
//!
//! Two permanents with the same designation are in the same sector
//! (702.158e). "Creatures in the alpha sector" is `ObjectFilter::in_sector(sector)`, and
//! "[do this to] each creature in the sector of your choice" (702.158d)
//! `Effect::in_sector_of_your_choice(..)`.

use serde::{Deserialize, Serialize};

use crate::ability::{Ability, Restriction, StaticAbility};
use crate::effect::{Effect, PlayerRef};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::stack::StackSource;
use crate::state::{Decision, GameState};
use crate::target::{ObjectFilter, Predicate};

/// Rule 702.158b: a sector designation.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Sector {
    Alpha,
    Beta,
    Gamma,
}

impl Sector {
    pub const ALL: [Sector; 3] = [Sector::Alpha, Sector::Beta, Sector::Gamma];

    /// How the messages select its words.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Sector::Alpha => "alpha",
            Sector::Beta => "beta",
            Sector::Gamma => "gamma",
        }
    }
}

impl Ability {
    /// Space sculptor (rule 702.158a).
    pub fn space_sculptor() -> Ability {
        Ability::Static(StaticAbility::SpaceSculptor)
    }
}

impl ObjectFilter {
    /// "In the [alpha] sector" (rule 702.158b).
    pub fn in_sector(self, sector: Sector) -> Self {
        self.with(Predicate::InSector(sector))
    }
    /// Not in that sector: in another, or in none.
    pub fn not_in_sector(self, sector: Sector) -> Self {
        self.with(Predicate::Not(Box::new(Predicate::InSector(sector))))
    }
}

impl Effect {
    /// "Creatures in each sector can be blocked this turn only by creatures
    /// in the same sector" (rule 702.158d): a rule about whichever creatures
    /// are there when blockers are declared (611.2c).
    pub fn blocked_only_in_the_same_sector() -> Effect {
        Effect::seq(
            Sector::ALL
                .into_iter()
                .map(|sector| {
                    Effect::player_gets(
                        PlayerRef::Controller,
                        StaticAbility::Restriction {
                            filter: ObjectFilter::creature().in_sector(sector),
                            restriction: Restriction::CantBeBlockedBy(
                                ObjectFilter::creature().not_in_sector(sector),
                            ),
                        },
                    )
                })
                .collect(),
        )
    }
    /// "[Do this to] each creature in the sector of your choice" (rule
    /// 702.158d): the sector is chosen as it's followed.
    pub fn in_sector_of_your_choice(to: impl Fn(ObjectFilter) -> Effect) -> Effect {
        Effect::ChoiceOf(
            Sector::ALL
                .into_iter()
                .map(|sector| {
                    let name = match sector {
                        Sector::Alpha => "Alpha",
                        Sector::Beta => "Beta",
                        Sector::Gamma => "Gamma",
                    };
                    to(ObjectFilter::creature().in_sector(sector)).worded(name)
                })
                .collect(),
        )
    }
}

fn sculpts(st: &StaticAbility) -> bool {
    matches!(st, StaticAbility::SpaceSculptor)
}

fn has_space_sculptor(s: &GameState, id: ObjectId) -> bool {
    let there = s.object(id).is_some_and(|o| o.is_on_battlefield());
    let abilities = match s.last_known_object(id) {
        Some(o) if !there => crate::state::AbilityList::of(o.card.clone()),
        _ => s.ability_list(id),
    };
    abilities
        .iter()
        .any(|a| matches!(a, Ability::Static(st) if sculpts(st)))
}

/// The players who control a permanent with space sculptor.
fn sculptors(s: &GameState) -> Vec<PlayerId> {
    if !s.could_have_static(sculpts) {
        return vec![];
    }
    s.permanents()
        .filter(|o| has_space_sculptor(s, o.id))
        .map(|o| o.controller)
        .collect()
}

/// Rule 702.158b: the designations are lost once no player controls a
/// permanent with space sculptor or an ability whose source has it (as it
/// last existed, 113.7a).
pub(crate) fn lapse(s: &mut GameState) {
    if s.objects.values().all(|o| o.sector.is_none()) || !sculptors(s).is_empty() {
        return;
    }
    let on_the_stack = s.stack.iter().any(|e| {
        let StackSource::Ability { source, .. } = &e.source else {
            return false;
        };
        has_space_sculptor(s, *source)
    });
    if on_the_stack {
        return;
    }
    let with: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.sector.is_some())
        .map(|o| o.id)
        .collect();
    for id in with {
        if let Some(o) = s.object_mut(id) {
            o.sector = None;
        }
    }
}

/// Rules 702.158c / 704.5u: the next choice of a sector, after those already
/// `chosen` in this check of state-based actions.
pub(crate) fn next_choice(s: &GameState, chosen: &[(ObjectId, Sector)]) -> Option<Decision> {
    let sculptors = sculptors(s);
    if sculptors.is_empty() {
        return None;
    }
    let (with, without): (Vec<PlayerId>, Vec<PlayerId>) = s
        .apnap_order()
        .into_iter()
        .partition(|p| sculptors.contains(p));
    without.into_iter().chain(with).find_map(|player| {
        let object = s
            .permanents()
            .filter(|o| o.controller == player && o.sector.is_none())
            .filter(|o| chosen.iter().all(|(id, _)| *id != o.id))
            .find(|o| s.characteristics_arc(o.id).is_some_and(|c| c.is_creature()))?;
        Some(Decision::ChooseSector {
            player,
            object: object.id,
            chosen: chosen.to_vec(),
        })
    })
}

/// Gives the designations chosen, all at once (rule 704.3).
pub(crate) fn assign(s: &mut GameState, chosen: Vec<(ObjectId, Sector)>) {
    for (id, sector) in chosen {
        if let Some(o) = s.object_mut(id) {
            o.sector = Some(sector);
        }
        s.log(msg!(
            "log-assigned-to-sector",
            card = s.name_arg(id),
            sector = sector.key()
        ));
    }
}
