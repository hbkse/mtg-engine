//! Activated abilities (rule 602).

use super::{Ability, Cost, SpellMode};
use crate::effect::{Amount, Condition, Effect};
use crate::mana::ManaCost;
use crate::target::{ObjectFilter, TargetSpec};
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
#[walk(node = activated)]
pub struct ActivatedAbility {
    pub costs: Vec<Cost>,
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rules 605.1 / 605.1a: a mana ability resolves immediately without
    /// using the stack; 605.5: nothing else is a mana ability.
    pub mana_ability: bool,
    /// Rule 602.5d: "Activate only as a sorcery" (also all loyalty
    /// abilities, rule 606.3).
    pub sorcery_speed: bool,
    /// Rule 602.5b: "Activate only once each turn".
    pub once_per_turn: bool,
    /// Rule 113.6: the zone this ability works from (battlefield unless a
    /// card says otherwise, e.g. "Return this card from your graveyard").
    pub from_graveyard: bool,
    /// Rule 113.6b: the ability works while the card is face up in exile
    /// (its text says so: "activate only if this card is exiled"), for the
    /// card's owner; written with [`ActivatedAbility::in_exile`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_exile: bool,
    /// Rule 113.6b: the ability works while the card is in the command zone
    /// ("put [this] onto the battlefield from the command zone"), for the
    /// card's owner; written with [`ActivatedAbility::in_command_zone`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_command: bool,
    /// Rule 113.6g: the ability works while its source is a spell on the
    /// stack ("activate only if [this spell] is on the stack"); written
    /// with [`ActivatedAbility::on_stack`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_stack: bool,
    /// "Activate only if ..." / "Activate only during your turn". This and
    /// the restrictions above are activation instructions (rule 602.1b),
    /// not part of the effect; an ability without any may be activated any
    /// time its controller has priority, which is what "activate only as
    /// an instant" says (602.5e).
    pub condition: Option<Condition>,
    /// The ability's oracle text, for display on the stack: written on the
    /// card with `Ability::with_text`, or set by a keyword's builder.
    #[serde(default)]
    pub text: Option<String>,
    /// "Activate only once."
    pub once_ever: bool,
    /// Rule 201.5a: the object whose effect granted this ability, which
    /// the ability's text may name (`ObjectFilter::granting_source`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<crate::ids::ObjectId>,
    /// "This ability costs {1} less to activate for each [...]" (rules
    /// 602.2b / 601.2f / 118.7a: a reduction of the generic mana in its
    /// cost, determined as it's activated), for the source's controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_less: Option<Amount>,
    /// "This ability costs {4}{B} less to activate if [...]" (rules 602.2b /
    /// 601.2f / 118.7a-d: the colored mana reduces that color, then generic
    /// mana), determined as it's activated: the counterpart of a spell's
    /// `Ability::CostsLessMana`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_less_mana: Option<ManaReduction>,
    /// "This ability costs {1} more to activate for each [...]" (rules
    /// 602.2b / 601.2f: an increase, added as generic mana before any
    /// reduction), for the source's controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_more: Option<Amount>,
    /// Rule 702.193a: a power-up ability (`Ability::power_up`), which
    /// effects may refer to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub power_up: bool,
    /// A cycling or typecycling ability (rules 702.29a, 702.29e), for
    /// "players can't cycle cards" (`WhichAbilities::Cycling`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cycling: bool,
    /// Rule 702.177a: an exhaust ability (`Ability::exhaust`,
    /// `Ability::exhaust_mana`), which effects may refer to ("whenever you
    /// activate an exhaust ability", "exhaust abilities ... cost {2} less").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exhaust: bool,
    /// Rule 702.142a: a boast ability (`Ability::boast`), which effects
    /// may refer to (702.142b: "whenever you activate a boast ability",
    /// "boast abilities you activate cost {1} less").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub boast: bool,
    /// Rule 702.107a: an outlast ability (`Ability::outlast`), which
    /// effects may refer to ("whenever you activate this creature's outlast
    /// ability").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outlast: bool,
    /// Rule 702.87a: it's a level up ability ("each creature you control
    /// with level up", `KeywordAbility::LevelUp`); `Ability::level_up`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub level_up: bool,
    /// "Spend only [color] mana on X" (rules 107.3, 601.2h): what the X in
    /// its cost is paid with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_color: Option<crate::mana::XMana>,
    /// "Spend only mana of the chosen color to activate this ability"
    /// (rules 602.2b, 601.2h, 607.2d): every mana paid for its cost is of
    /// the color its source chose; while there's none, no mana pays for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_chosen_color: bool,
    /// "X is [amount]" (rule 107.3c: X defined by the text; its controller
    /// doesn't choose it): computed as it's activated, before its costs
    /// are paid, and that's X while it's on the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_is: Option<Amount>,
    /// Who may activate it (rules 602.2, 602.1b): its controller unless an
    /// activation instruction says otherwise.
    #[serde(default, skip_serializing_if = "Activator::is_controller")]
    pub activator: Activator,
    /// A modal activated ability's modes ("Choose one —", rule 700.2): the
    /// mode is chosen as it's activated (700.2a,
    /// `GameAction::activate(..).mode(..)`), and its targets and effect
    /// become the ability's. Empty for an ability that isn't modal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<SpellMode>,
    /// "Choose one that hasn't been chosen —" (rule 700.2): a mode chosen
    /// for this object's ability before (as it was activated, 700.2a) can't
    /// be chosen again; a new object (400.7) starts again. Written with
    /// `Ability::modes_once`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once: bool,
    /// "Choose one that hasn't been chosen this turn —" (rule 700.2): like
    /// `modes_once`, but only this turn's choices count. Written with
    /// `Ability::modes_once_each_turn`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "This ability can't be copied" (rule 113.6g: it functions on the
    /// stack): the ability on the stack carries it
    /// (`StackEntry::cant_be_copied`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cant_be_copied: bool,
    /// "Activate only as an instant" (rules 602.5e, 304.5): only while its
    /// player has priority, so a mana ability with it can't be activated
    /// while paying a cost (605.3a). Any other ability already works so.
    /// Written with `Ability::activate_only_as_instant`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_as_instant: bool,
    /// "You may spend mana as though it were mana of any color to activate"
    /// it (rule 609.4b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color_mana: bool,
    /// "You may spend [blue] mana as though it were mana of any color to
    /// activate" it (rule 609.4b): only mana of this color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any_color_from: Option<crate::mana::Color>,
}

/// "Costs [mana] less to activate [for each ...]"
/// (`ActivatedAbility::costs_less_mana`, rules 118.7a-d): the symbols `times`
/// times over ("if [condition]": once or not at all, `Amount::IfElse`).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct ManaReduction {
    pub mana: ManaCost,
    pub times: Amount,
}

/// A keyword whose activated abilities effects may refer to as a class
/// ("exhaust abilities", "power-up abilities", "ninjutsu abilities"): one
/// that adds rules to the activated ability that follows it, or a keyword
/// that is an activated ability.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ActivatedKeyword {
    /// Power-up (rule 702.193a): `ActivatedAbility::power_up`.
    #[default]
    PowerUp,
    /// Exhaust (rule 702.177a): `ActivatedAbility::exhaust`.
    Exhaust,
    /// Ninjutsu (rule 702.49a), and its variant commander ninjutsu
    /// (702.49d): the activated ability `Ability::Ninjutsu` or
    /// `Ability::CommanderNinjutsu` stands for ("ninjutsu abilities you activate cost {1} less",
    /// "whenever you activate a ninjutsu ability").
    Ninjutsu,
    /// Boast (rule 702.142a): `ActivatedAbility::boast`.
    Boast,
    /// Outlast (rule 702.107a): `ActivatedAbility::outlast`.
    Outlast,
    /// Embalm (rule 702.128a): the activated ability `Ability::Embalm`
    /// stands for ("whenever you activate an embalm ability").
    Embalm,
    /// Eternalize (rule 702.129a): the activated ability
    /// `Ability::Eternalize` stands for.
    Eternalize,
}

impl ActivatedKeyword {
    /// Whether `form` is one of this keyword's abilities: an activated
    /// ability, or the activated form of the keyword ability `keyword`
    /// (`None` when it's printed as an activated ability).
    pub fn marks(self, keyword: Option<&Ability>, form: &ActivatedAbility) -> bool {
        match self {
            ActivatedKeyword::PowerUp => form.power_up,
            ActivatedKeyword::Exhaust => form.exhaust,
            ActivatedKeyword::Ninjutsu => matches!(
                keyword,
                Some(Ability::Ninjutsu(_) | Ability::CommanderNinjutsu(_))
            ),
            ActivatedKeyword::Boast => form.boast,
            ActivatedKeyword::Outlast => form.outlast,
            ActivatedKeyword::Embalm => matches!(keyword, Some(Ability::Embalm(_))),
            ActivatedKeyword::Eternalize => matches!(keyword, Some(Ability::Eternalize { .. })),
        }
    }

    /// The keyword `form` is an ability of, if any (see [`Self::marks`]).
    pub fn of(keyword: Option<&Ability>, form: &ActivatedAbility) -> Option<ActivatedKeyword> {
        [
            ActivatedKeyword::PowerUp,
            ActivatedKeyword::Exhaust,
            ActivatedKeyword::Ninjutsu,
            ActivatedKeyword::Boast,
            ActivatedKeyword::Outlast,
            ActivatedKeyword::Embalm,
            ActivatedKeyword::Eternalize,
        ]
        .into_iter()
        .find(|k| k.marks(keyword, form))
    }
}

/// Who may activate an activated ability (rules 602.2, 602.1b).
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Activator {
    /// Rule 602.2: only its controller.
    #[default]
    Controller,
    /// "Any player may activate this ability" (rule 602.1b): the player who
    /// activates it controls it on the stack and pays its costs (602.2a).
    AnyPlayer,
    /// "Only this creature's owner may activate this ability" (602.1b).
    Owner,
    /// "Only your opponents may activate this ability" (602.1b): an
    /// opponent of its controller, who then controls it on the stack and
    /// pays its costs (602.2a).
    Opponents,
    /// "Only [player] may activate this ability" (602.1b), a player the
    /// text names: "the controller of the enchanted creature"
    /// (`ControllerOfAttached`) or, on a granted ability, "you"
    /// (`ControllerOfGranter`: a resolving spell or ability that grants it
    /// fixes the player then, 611.2c).
    Player(crate::effect::PlayerRef),
}

impl Activator {
    pub fn is_controller(&self) -> bool {
        *self == Activator::Controller
    }
}

impl ActivatedAbility {
    /// Rule 606.1: a loyalty ability, one with a loyalty symbol in its cost
    /// ("[−X]" too, 107.7).
    pub fn is_loyalty(&self) -> bool {
        self.costs
            .iter()
            .any(|c| matches!(c, Cost::Loyalty(_) | Cost::LoyaltyMinusX))
    }

    /// Rules 113.6j / 113.6m: an ability whose cost ("discard this card",
    /// "exile this card from your hand") or effect ("put this card from
    /// your hand onto the battlefield") moves the card out of its owner's
    /// hand functions only there; so does one whose cost is "reveal this
    /// card from your hand" (113.6j: it can't be paid on the battlefield;
    /// 701.20a).
    pub fn functions_only_from_hand(&self) -> bool {
        fn moves_this_card_from_hand(effect: &Effect) -> bool {
            match effect {
                Effect::Sequence(effects) => effects.iter().any(moves_this_card_from_hand),
                Effect::PutOntoBattlefield {
                    what: crate::effect::Objects::Matching(filter),
                    ..
                } => *filter == ObjectFilter::this_card_in_hand(),
                _ => false,
            }
        }
        self.costs.contains(&Cost::DiscardThis)
            || self.costs.contains(&Cost::ExileThisFromHand)
            || self.costs.contains(&Cost::RevealThis)
            || moves_this_card_from_hand(&self.effect)
    }

    /// "[Costs]: [effect]" with no restrictions; builders adjust the rest.
    pub fn new(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        ActivatedAbility {
            granted_by: None,
            costs,
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            mana_ability: false,
            sorcery_speed: false,
            once_per_turn: false,
            from_graveyard: false,
            from_exile: false,
            from_command: false,
            from_stack: false,
            condition: None,
            text: None,
            once_ever: false,
            costs_less: None,
            costs_less_mana: None,
            costs_more: None,
            power_up: false,
            cycling: false,
            exhaust: false,
            boast: false,
            outlast: false,
            level_up: false,
            x_color: None,
            only_chosen_color: false,
            x_is: None,
            activator: Activator::Controller,
            modes: vec![],
            modes_once: false,
            modes_once_each_turn: false,
            cant_be_copied: false,
            only_as_instant: false,
            any_color_mana: false,
            any_color_from: None,
        }
    }

    /// "This ability costs [mana] less to activate if [condition]" (rules
    /// 601.2f, 118.7a-d): `costs_less_mana`.
    pub fn costing_mana_less_if(self, mana: &str, condition: Condition) -> Self {
        ActivatedAbility {
            costs_less_mana: Some(ManaReduction {
                mana: ManaCost::parse(mana).expect("bad cost reduction"),
                times: Amount::IfElse {
                    condition: Box::new(condition),
                    then: Box::new(Amount::Fixed(1)),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
            }),
            ..self
        }
    }

    /// Rule 113.6b: "activate only if this card is exiled": the ability
    /// works only while the card is face up in exile.
    pub fn in_exile(self) -> Self {
        ActivatedAbility {
            from_exile: true,
            ..self
        }
    }

    /// Rule 113.6b: the ability works only while the card is in the command
    /// zone.
    pub fn in_command_zone(self) -> Self {
        ActivatedAbility {
            from_command: true,
            ..self
        }
    }

    /// Rule 113.6g: "activate only if this spell is on the stack".
    pub fn on_stack(self) -> Self {
        ActivatedAbility {
            from_stack: true,
            ..self
        }
    }
}
