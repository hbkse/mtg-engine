//! What is paid as a spell or ability resolves (rule 608.2g), and costs offered for casting.

use super::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// A cost a player may pay as an effect resolves (rule 118.12: "you may
/// pay ... if you do" / "unless ... pays").
#[allow(clippy::large_enum_variant)]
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
pub enum ResolutionCost {
    /// Mana and/or life (rule 119.4: life is paid from the life total).
    Mana { mana: ManaCost, life: i32 },
    /// Pay life equal to a computed amount (rule 119.4: only with at least
    /// that much life; 119.4b: 0 life can always be paid): "pay life equal
    /// to its power", computed as the cost is asked for.
    Life { amount: Amount },
    /// Discard `count` cards (rule 701.9).
    Discard { count: u32 },
    /// "Pay {X}, where X is [amount]" / "unless its controller pays {X}"
    /// with this spell's X / "pay {4} for each creature chosen this way"
    /// (rule 118.12): that much generic mana, computed as the cost is
    /// asked for (608.2h).
    ManaAmount { amount: Amount },
    /// "Pay any amount of {R}" (rules 107.1c, 107.3, 118.12): the payer
    /// chooses how much, like an X, paying it only with mana of this color;
    /// the amount paid is `Amount::X` for what follows.
    AnyAmountOf(crate::mana::Color),
    /// "You may pay [cost] any number of times" (rule 118.12): the payer
    /// names how many times (`Payment::times`), and that many is `Amount::X`
    /// for what follows ("when you pay this cost one or more times", 603.12a).
    ManaAnyNumberOfTimes(crate::mana::ManaCost),
    /// "Pay [its] mana cost [reduced by {N}]" (rules 118.12, 118.7a: the
    /// reduction takes generic mana only): the mana cost of the first object
    /// `of` denotes, as it is or last existed (202.1; an X in it is 0,
    /// 107.3); an object with no mana cost has a cost that can't be paid
    /// (118.6).
    ManaCostOf {
        of: Objects,
        #[serde(default, skip_serializing_if = "is_zero")]
        reduced_by: u32,
    },
    /// "Discard a [filter] card" (rules 118.12, 701.9a): the payer chooses
    /// one matching card in their hand; with none, it can't be paid.
    DiscardMatching { filter: ObjectFilter },
    /// Discard `count` cards at random (rule 701.9b: nobody chooses which);
    /// with fewer cards in hand, it can't be paid (118.3).
    DiscardAtRandom { count: u32 },
    /// Get `count` poison counters (rule 122.1f; "Ward—Get five poison
    /// counters"): a player can always get them.
    Poison { count: u32 },
    /// "Pay {E}{E}" / "pay an amount of {E} equal to ..." (rule 107.14:
    /// remove that many energy counters from yourself), the amount computed
    /// as the cost is asked for (608.2h); 118.3: a player with fewer can't
    /// pay it.
    Energy { amount: Amount },
    /// "Pay any amount of {E}" (rules 107.14, 118.12): the payer chooses
    /// how many of their energy counters to pay, one or more (not paying is
    /// paying none); the amount paid is `Amount::X` for what follows.
    AnyAmountOfEnergy,
    /// "Pay any amount of life" (rules 119.4, 107.1c, 118.12): the payer
    /// chooses how much, one or more up to their life total (not paying is
    /// paying none; 119.8: none while their life total can't change).
    AnyAmountOfLife,
    /// "[Cost A] or [cost B]" (rule 118.12a: "unless that player [does A
    /// or B]"): the payer chooses one of them and pays it, or neither.
    OneOf(Vec<ResolutionCost>),
    /// "[Cost A] and [cost B]" (rule 118.12: "you may pay {1} and discard
    /// a card"): every part paid together, or none; 118.3: if a part can't
    /// be paid, the whole cost can't. The parts paid together are mana and
    /// life (`Mana`, `ManaAmount`), `Discard`, one `Sacrifice` or
    /// `SacrificeSeveral`, and `Perform` (done once the rest is paid); any
    /// other part makes the cost one that can't be paid.
    All(Vec<ResolutionCost>),
    /// Sacrifice a permanent matching the filter (rule 701.21).
    Sacrifice { filter: ObjectFilter },
    /// Sacrifice `count` permanents matching the filter (rule 701.21a);
    /// with fewer than that, the cost can't be paid (rule 118.3).
    SacrificeSeveral { filter: ObjectFilter, count: u32 },
    /// "Waterbend [cost]" (rule 701.67a): the mana, some of whose generic
    /// mana tapped artifacts and creatures may pay ("unless you waterbend
    /// {2}", "ward—waterbend {4}").
    Waterbend { mana: ManaCost },
    /// "Sacrifice a [filter] or discard a [filter] card" (rules 701.21a,
    /// 701.9a): the payer chooses one permanent or card in hand.
    SacrificeOrDiscard {
        sacrifice: ObjectFilter,
        discard: ObjectFilter,
    },
    /// "Behold a [quality]" (rule 701.4a): reveal a matching card from your
    /// hand or choose a matching permanent you control ("You may behold an
    /// Elf. If you do, ..."); nothing moves.
    Behold { filter: ObjectFilter },
    /// "Pay [mana] and exile N cards from your graveyard" (rule 118.12: both
    /// are paid, together, or neither; 118.3: with fewer than N cards in
    /// the payer's graveyard it can't be paid): the cards are named in the
    /// payment (`EffectChoice::PayCost::exile_from_graveyard`).
    ManaAndExileFromGraveyard { mana: ManaCost, count: u32 },
    /// "Pay [mana] and sacrifice a [filter]" (rule 118.12: both are paid,
    /// together, or neither; 118.3: with no such permanent it can't be
    /// paid): the permanent is named in the payment
    /// (`EffectChoice::PayCost::sacrifice`).
    ManaAndSacrifice {
        mana: ManaCost,
        filter: ObjectFilter,
    },
    /// "You may forage" (rules 701.61a, 118.12a): the payer chooses whether
    /// to exile three cards from their graveyard (named in the payment,
    /// `EffectChoice::PayCost::exile_from_graveyard`) or sacrifice a Food,
    /// among the ways they can pay (118.3); paying is foraging
    /// (`GameEvent::Foraged`).
    Forage,
    /// "You may collect evidence N" (rules 701.59a, 118.12): the payer
    /// exiles cards from their graveyard with total mana value N or greater
    /// (named in the payment, `AdditionalCost::CollectEvidence`); 701.59b:
    /// without enough mana value there it can't be paid. N is computed as
    /// the cost is asked for (608.2h). With `and_exile`, "exile it and
    /// collect evidence N": those objects are exiled too, both or neither
    /// (118.12), they can't be among the evidence, and if one of them is
    /// gone it can't be paid; 400.7j: the rest of the effect finds them in
    /// exile. Paying it is collecting evidence (`GameEvent::CollectedEvidence`).
    CollectEvidence {
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        and_exile: Option<Objects>,
    },
    /// "Pay [cost] for each [N]" (rule 702.24a: cumulative upkeep's cost,
    /// once for each age counter): `cost` paid `times` times, computed as
    /// it's asked for (608.2h); each instance's choices are made
    /// separately (a hybrid symbol paid either way each time, a different
    /// card discarded each time), then all of it is paid or none
    /// (partial payments aren't allowed). Zero times is paid by doing
    /// nothing. The forms it multiplies: `Mana`, `ManaAmount`, `Life`,
    /// `Discard`, `Sacrifice`, `SacrificeSeveral` and `Perform`; another
    /// form is a cost that can't be paid (118.3).
    Times {
        cost: Box<ResolutionCost>,
        times: Amount,
    },
    /// A cost that is an action (rules 118.1, 118.12: "an opponent gains 1
    /// life", "add {R}", "flip a coin", "gain control of a land you don't
    /// control", "discard your hand", "return a land you control to its
    /// owner's hand"): paying it is doing `effect`, as this ability's
    /// effect, with the payer as `PlayerRef::ThatPlayer` ("unless its
    /// controller discards their hand"); it can be paid unless `payable`
    /// says otherwise (118.3: "a land you don't control" needs one; a hand
    /// can always be discarded, even an empty one).
    Perform {
        effect: Box<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        payable: Option<Condition>,
    },
}

impl ResolutionCost {
    /// "Unless [the payer] returns a [filter] to its owner's hand" (rules
    /// 118.12, 118.3): the payer chooses one matching permanent (the
    /// filter judged for the payer: "a land you control") and returns it;
    /// with none, it can't be paid. An action as a cost (`Perform`, the
    /// payer as "that player").
    pub fn return_to_hand(filter: crate::target::ObjectFilter) -> ResolutionCost {
        ResolutionCost::Perform {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::ThatPlayer, filter.clone(), 1).named("returned"),
                Effect::ReturnToHand(Objects::named("returned")),
            ])),
            payable: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter),
                    what: Aggregate::Count,
                },
                n: 1,
            }),
        }
    }
}

pub(crate) fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Rule 118.9: an alternative cost a resolving effect lets a card be cast
/// for, rather than its mana cost (`Effect::CastIfAble::cost`): "by paying
/// [cost] rather than its mana cost" (miracle, 702.94a), "by discarding a
/// card rather than paying its mana cost".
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
pub struct OfferedCost {
    /// The alternative cost the spell is cast with (`Payment::alternative`):
    /// `Miracle` for a miracle trigger's, `Offered` for any other.
    pub alternative: crate::action::AlternativeCost,
    /// The mana paid rather than the mana cost ({0} for none).
    #[serde(default)]
    pub mana: ManaCost,
    /// Its parts that aren't mana, paid like additional costs, the objects
    /// they need named in the payment ("discard a card":
    /// `Cost::DiscardCard`, `AdditionalCost::Discard`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other: Vec<crate::ability::Cost>,
    /// "Its suspend cost": the card's own cost for that keyword, in place of
    /// `mana` and `other`, read as the card is offered; a card without one
    /// isn't. (`Suspend` is the only keyword read so far: any other finds no
    /// cost.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub its: Option<crate::ability::KeywordAbility>,
    /// Rule 107.3a: the least X that may be chosen for it ("Suspend
    /// X—{X}{R}. X can't be 0").
    #[serde(default, skip_serializing_if = "is_zero")]
    pub min_x: u32,
    /// "By paying [mana] in addition to its other costs" (rule 118.8): not
    /// an alternative cost; the mana is added to whatever it costs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition: bool,
    /// The mana, when it's derived from the mana cost of the half or face
    /// that is cast (rules 709.3a, 712.11b); `mana` is then the first's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_face: Option<crate::ability::KeywordCost>,
}

impl OfferedCost {
    /// "By paying its [keyword] cost" (miracle 702.94a, madness 702.35a).
    pub fn keyword(alternative: crate::action::AlternativeCost, mana: ManaCost) -> OfferedCost {
        OfferedCost {
            alternative,
            mana,
            other: vec![],
            its: None,
            min_x: 0,
            in_addition: false,
            by_face: None,
        }
    }

    /// "Pay its suspend cost rather than its mana cost" (rules 118.9,
    /// 702.62a).
    pub fn its_suspend_cost() -> OfferedCost {
        OfferedCost {
            its: Some(crate::ability::KeywordAbility::Suspend),
            ..OfferedCost::rather_than_mana_cost(vec![])
        }
    }

    /// The cost as it's offered for `card`: a keyword's (`its`) read from
    /// the card's abilities now; `None` if it has none.
    pub(crate) fn offered_for(
        &self,
        s: &crate::state::GameState,
        card: crate::ids::ObjectId,
    ) -> Option<OfferedCost> {
        match self.its {
            None => Some(self.clone()),
            Some(crate::ability::KeywordAbility::Suspend) => {
                let cost = crate::mechanics::suspend::suspend_cost(s, card)?;
                Some(OfferedCost {
                    mana: cost.cost,
                    other: vec![],
                    its: None,
                    min_x: u32::from(cost.count.is_none()),
                    alternative: self.alternative,
                    in_addition: false,
                    by_face: None,
                })
            }
            Some(_) => None,
        }
    }

    /// Whether it's the same whichever card is cast for it, with nothing to
    /// choose: not the card's own cost, nor one that names objects (a card
    /// can't be discarded to cast itself, rule 601.2a).
    pub(crate) fn asks_the_same_of_each(&self) -> bool {
        self.its.is_none()
            && self.by_face.is_none()
            && self.other.iter().all(|c| {
                matches!(
                    c,
                    crate::ability::Cost::PayLife(_) | crate::ability::Cost::PayLifeAmount(_)
                )
            })
    }

    /// "You may cast it by paying [mana] in addition to its other costs"
    /// (rule 118.8).
    pub fn in_addition(mana: &str) -> OfferedCost {
        OfferedCost {
            alternative: crate::action::AlternativeCost::Offered,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            other: vec![],
            its: None,
            min_x: 0,
            in_addition: true,
            by_face: None,
        }
    }

    /// "You may cast it by [costs] rather than paying its mana cost" (rule
    /// 118.9): the costs, mana among them.
    pub fn rather_than_mana_cost(costs: Vec<crate::ability::Cost>) -> OfferedCost {
        let mut mana = ManaCost::default();
        let mut other = vec![];
        for c in costs {
            match c {
                crate::ability::Cost::Mana(m) => mana.symbols.extend(m.symbols),
                c => other.push(c),
            }
        }
        OfferedCost {
            alternative: crate::action::AlternativeCost::Offered,
            mana,
            other,
            its: None,
            min_x: 0,
            in_addition: false,
            by_face: None,
        }
    }
}

/// An `OfferedCost`, or the plain miracle `ManaCost` saved states had there
/// before it was one.
#[derive(Deserialize)]
#[serde(untagged)]
enum OfferedOrManaCost {
    Offered(OfferedCost),
    Mana(ManaCost),
}

pub(crate) fn offered_or_mana_cost<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<OfferedCost>, D::Error> {
    Ok(
        Option::<OfferedOrManaCost>::deserialize(d)?.map(|c| match c {
            OfferedOrManaCost::Offered(c) => c,
            OfferedOrManaCost::Mana(mana) => {
                OfferedCost::keyword(crate::action::AlternativeCost::Miracle, mana)
            }
        }),
    )
}
