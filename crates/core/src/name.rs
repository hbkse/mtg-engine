//! Names a card gives to what its instructions do (rule 608.2c: later text
//! refers to what earlier text did, "that creature", "the exiled cards",
//! "that many"): `Effect::named` gives one, `Objects::Called`,
//! `Amount::Called` and `Amount::ExcessNamed` read it.

use crate::ability::{StaticAbility, TriggeredAbility};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects, That};
use crate::state::Outcome;
use crate::walk::{Visitor, Walk};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

/// The name of what an instruction did. It means something only within the
/// ability that gives it, and in what that ability creates.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(&'static str);

impl Name {
    /// "Them", "one of them": the objects of the events a "one or more"
    /// ability triggered on (rule 603.2c). This and the names below are
    /// given by the engine; a card writes them as it writes its own.
    pub const GROUP: Name = Name("them");
    /// "The chosen creature", to what an "as this enters, choose" does.
    pub const CHOSEN: Name = Name("chosen");
    /// "The exiled card", to the "if you do" of an instruction that exiled
    /// it: as this entered, as a spell resolved, as you cascade.
    pub const EXILED: Name = Name("exiled");
    /// What was sacrificed, discarded, exiled, ... for the cost a player just
    /// paid while the effect is followed (`Effect::PayOrElse` and the like,
    /// rule 118.12), to its `then`.
    pub const PAID: Name = Name("paid");
    /// "The blighted creature" (rule 701.68c), to `Effect::Blight`'s `then`.
    pub const BLIGHTED: Name = Name("blighted");
    /// "All cards revealed this way": every card a "reveal cards until"
    /// left where it was.
    pub const ALL_REVEALED: Name = Name("all revealed");
    /// "Those cards", left in exile as the game restarted (rule 728.4).
    pub const KEPT: Name = Name("kept");
    /// "The exiled card" and the like, where there may be several: the one
    /// `Effect::OneByOne` is doing now.
    pub const IN_TURN: Name = Name("in turn");

    /// The names the engine gives.
    pub const GIVEN: [Name; 8] = [
        Name::GROUP,
        Name::CHOSEN,
        Name::EXILED,
        Name::PAID,
        Name::BLIGHTED,
        Name::ALL_REVEALED,
        Name::KEPT,
        Name::IN_TURN,
    ];

    pub const fn new(name: &'static str) -> Name {
        Name(name)
    }

    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl From<&'static str> for Name {
    fn from(name: &'static str) -> Name {
        Name(name)
    }
}

impl Serialize for Name {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.0)
    }
}

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Name, D::Error> {
        /// The names read so far, each kept once: there are only as many as
        /// the cards give.
        static READ: OnceLock<Mutex<BTreeSet<&'static str>>> = OnceLock::new();
        let name = String::deserialize(d)?;
        let mut read = READ
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(known) = read.get(name.as_str()) {
            return Ok(Name(known));
        }
        let kept: &'static str = Box::leak(name.into_boxed_str());
        read.insert(kept);
        Ok(Name(kept))
    }
}

impl schemars::JsonSchema for Name {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Name".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        String::json_schema(generator)
    }
}

/// The names a "roll two dice and choose one result" gives (rule 706.4).
fn results_named(effect: &Effect) -> Vec<Name> {
    match effect {
        Effect::RollDie(die) => die
            .choose
            .map(|names| vec![names.that, names.other])
            .unwrap_or_default(),
        _ => vec![],
    }
}

/// `effect` as one pass of an instruction followed several times ("repeat
/// this process", "for each player"): "this way" is what this pass did
/// (rule 608.2c), so each name it gives starts as nothing done, in case
/// this pass doesn't come to the instruction that gives it. A name it only
/// adds to (`Effect::joining`) goes on from pass to pass.
pub(crate) fn one_pass(effect: &Effect) -> Effect {
    struct Given(BTreeSet<Name>);
    impl Visitor for Given {
        fn effect(&mut self, e: &mut Effect) -> bool {
            if let Effect::Name(name) = e {
                self.0.insert(*name);
            }
            self.0.extend(results_named(e));
            true
        }
    }
    let mut effect = effect.clone();
    let mut given = Given(BTreeSet::new());
    effect.walk(&mut given);
    if given.0.is_empty() {
        return effect;
    }
    let nothing = given.0.into_iter().map(|name| (name, Outcome::default()));
    Effect::Sequence(vec![Effect::Known(nothing.collect()), effect])
}

/// The names `card`'s abilities read that nothing gives them by then:
/// neither an earlier instruction of the same ability (`Effect::named`,
/// `joining`, `call`) nor the engine (`Name::GIVEN`, only where it does give
/// them). Such a name would read as nothing done; and the names its
/// instructions give that nothing reads. A card's definition has neither.
pub fn misused_names(card: &CardDefinition) -> Vec<Name> {
    let mut misused = vec![];
    for ability in card.abilities.iter() {
        let mut names = Names::default();
        ability.clone().walk(&mut names);
        misused.extend(names.nothing_gives);
        misused.extend(names.written.difference(&names.read));
    }
    let other_face = card.double_faced.as_ref().map(|faces| &faces.other_face);
    let spells = [&card.prepare_spell, &card.inset_spell];
    let spells = spells.into_iter().flatten().map(|spell| &**spell);
    for part in spells.chain(other_face) {
        misused.extend(misused_names(part));
    }
    misused
}

/// The names `quoted`, an ability in quotes in another's text, reads that
/// nothing in it gives: they mean what the quoting ability's instructions
/// did.
pub(crate) fn given_outside<T: Walk + Clone>(quoted: &T) -> BTreeSet<Name> {
    let mut names = Names::default();
    quoted.clone().walk(&mut names);
    names.nothing_gives
}

/// The names given so far, as an ability is walked in the order it's
/// followed.
#[derive(Default)]
struct Names {
    /// By the card's own instructions.
    written: BTreeSet<Name>,
    given: BTreeSet<Name>,
    read: BTreeSet<Name>,
    nothing_gives: BTreeSet<Name>,
}

impl Names {
    fn read(&mut self, name: Name) {
        self.read.insert(name);
        if !self.given.contains(&name) {
            self.nothing_gives.insert(name);
        }
    }
}

/// The names one pass of a repeated instruction leaves to the next.
struct Kept(Vec<Name>);

impl Visitor for Kept {
    fn effect(&mut self, e: &mut Effect) -> bool {
        if let Effect::JoinName(name)
        | Effect::Call { name, .. }
        | Effect::CallAmount { name, .. } = e
        {
            self.0.push(*name);
        }
        true
    }
}

impl Visitor for Names {
    fn effect(&mut self, e: &mut Effect) -> bool {
        if matches!(
            e,
            Effect::MayRepeat { .. }
                | Effect::RepeatWhile { .. }
                | Effect::Process(_)
                | Effect::Repeat { .. }
                | Effect::ForEachPlayer { .. }
                | Effect::ForEachObject { .. }
                | Effect::OneByOne { .. }
        ) {
            // A pass after the first goes on with what it adds to
            // (`one_pass`).
            let mut kept = Kept(vec![]);
            e.clone().walk(&mut kept);
            self.given.extend(kept.0);
        }
        if let Effect::Name(name)
        | Effect::JoinName(name)
        | Effect::Call { name, .. }
        | Effect::CallAmount { name, .. } = e
        {
            self.written.insert(*name);
        }
        self.written.extend(results_named(e));
        self.given.extend(results_named(e));
        self.given.extend(match e {
            Effect::Name(name)
            | Effect::JoinName(name)
            | Effect::Call { name, .. }
            | Effect::CallAmount { name, .. } => Some(*name),
            Effect::PayOrElse { .. } => Some(Name::PAID),
            Effect::Blight { .. } => Some(Name::BLIGHTED),
            Effect::ExileAsItResolves { .. } => Some(Name::EXILED),
            Effect::RevealUntil { .. } => Some(Name::ALL_REVEALED),
            Effect::RestartGame { .. } => Some(Name::KEPT),
            Effect::OneByOne { .. } => Some(Name::IN_TURN),
            // "Whenever one or more [objects] ... this turn" (603.7a).
            Effect::Delayed { .. } => Some(Name::GROUP),
            _ => None,
        });
        true
    }
    fn static_ability(&mut self, st: &mut StaticAbility) -> bool {
        self.given.extend(match st {
            StaticAbility::AsEntersChooseObject { .. } => Some(Name::CHOSEN),
            StaticAbility::AsEntersExile { .. } | StaticAbility::AsYouCascade(_) => {
                Some(Name::EXILED)
            }
            _ => None,
        });
        true
    }
    fn triggered(&mut self, _: &mut TriggeredAbility) -> bool {
        self.given.insert(Name::GROUP);
        true
    }
    fn objects(&mut self, o: &mut Objects) -> bool {
        if let Objects::Called(name) = o {
            self.read(*name);
        }
        true
    }
    fn that(&mut self, that: &mut That) -> bool {
        if let That::Called(name) = that {
            self.read(*name);
        }
        true
    }
    fn amount(&mut self, a: &mut Amount) -> bool {
        if let Amount::Called(name) | Amount::ExcessNamed(name) = a {
            self.read(*name);
        }
        true
    }
}
