//! Keyword abilities (rule 702) and what they cost.

use super::{Ability, ActivatedAbility, Cost, TriggeredAbility};
use crate::mana::ManaCost;
use serde::{Deserialize, Serialize};

/// Keyword abilities (rule 702) that are pure rules-engine flags.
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
pub enum Keyword {
    Deathtouch,
    Defender,
    DoubleStrike,
    FirstStrike,
    Flash,
    Flying,
    Haste,
    Hexproof,
    Indestructible,
    Lifelink,
    Menace,
    Reach,
    Trample,
    /// Trample over planeswalkers (rule 702.19c): trample, and against a
    /// planeswalker, once damage equal to its loyalty is assigned to it, the
    /// rest may be assigned to its controller too; 702.19e: to the defending
    /// player if that planeswalker was removed from combat.
    TrampleOverPlaneswalkers,
    Vigilance,
    /// Rule 702.73a: this object is every creature type.
    Changeling,
    /// Rule 702.18a: can't be the target of spells or abilities.
    Shroud,
    /// Rule 702.13b: can't be blocked except by artifact creatures and/or
    /// creatures that share a color with it.
    Intimidate,
    /// Rule 702.36b: can't be blocked except by artifact and/or black
    /// creatures.
    Fear,
    /// Rule 702.80a: damage this deals to creatures is -1/-1 counters.
    Wither,
    /// Rules 702.90b-c: damage this deals to players is poison counters,
    /// to creatures -1/-1 counters.
    Infect,
    /// Rule 702.51a: creatures tapped while casting this spell pay for {1}
    /// or one mana of their color (`AdditionalCost::Convoke`).
    Convoke,
    /// Rule 702.66a: cards exiled from the graveyard while casting this
    /// spell pay for {1} each (`AdditionalCost::Delve`).
    Delve,
    /// Rule 702.126a: artifacts tapped while casting this spell pay for {1}
    /// each (`AdditionalCost::Improvise`), once its total cost is
    /// determined (702.126b).
    Improvise,
    /// Rule 702.132a: another player may pay for the generic mana in this
    /// spell's total cost (`mechanics::assist`).
    Assist,
    /// Landwalk (rule 702.14c): can't be blocked as long as the defending
    /// player controls a land of that basic land type.
    Plainswalk,
    Islandwalk,
    Swampwalk,
    Mountainwalk,
    Forestwalk,
    /// Rule 702.61a: as long as this spell is on the stack, players can't
    /// cast other spells or activate abilities that aren't mana abilities.
    SplitSecond,
    /// Paradigm (rule 702.192a): two spell abilities of an instant or
    /// sorcery, followed as it resolves after its other instructions: the
    /// first time a spell its controller controls with its name resolves
    /// this game, a delayed triggered ability that creates a copy of it in
    /// exile at each of their precombat main phases, which they may cast
    /// without paying its mana cost; and "Exile this spell"
    /// (`mechanics::paradigm`).
    Paradigm,
    /// Epic (rule 702.50a): two spell abilities of an instant or sorcery,
    /// followed as it resolves after its other instructions: "For the rest
    /// of the game, you can't cast spells", and a delayed triggered ability
    /// that copies the spell, except for its epic ability, at the beginning
    /// of each of their upkeeps (`mechanics::epic`).
    Epic,
    /// Banding (rule 702.22a): attacks in a band, and its controller
    /// assigns the combat damage of what it blocks or is blocked by
    /// (`mechanics::banding`).
    Banding,
    /// Decayed (rule 702.147a): "This creature can't block" and "When this
    /// creature attacks, sacrifice it at end of combat" (`mechanics::decayed`:
    /// the layer system gives an object with it the triggered ability).
    Decayed,
    /// Start your engines! (rule 702.179a): a player who controls a
    /// permanent with it and has no speed gets speed 1, a state-based
    /// action (704.5aa; `mechanics::speed`).
    StartYourEngines,
    /// Compleated (rule 702.150a): if this permanent would enter with one
    /// or more loyalty counters and the player who cast it paid life for
    /// any of its Phyrexian mana symbols, it enters with two fewer for each
    /// of those symbols (`mechanics::compleated`).
    Compleated,
    /// Rebound (rule 702.88a): an instant or sorcery spell with it, cast
    /// from its controller's hand, is exiled as it resolves, and they may
    /// cast it from exile without paying its mana cost at the beginning of
    /// their next upkeep (`mechanics::rebound`).
    Rebound,
    /// Jump-start (rule 702.133a): its owner may cast this instant or
    /// sorcery card from their graveyard by discarding a card in addition
    /// to its other costs; cast that way, it's exiled whenever it would
    /// leave the stack (`mechanics::jump_start`).
    JumpStart,
    /// Aftermath (rule 702.127a), on a split card's half: that half may be
    /// cast from its owner's graveyard and from no other zone, and cast
    /// from a graveyard it's exiled whenever it would leave the stack
    /// (`mechanics::aftermath`).
    Aftermath,
    /// Enlist (rule 702.154a): an optional cost to attack (702.154b,
    /// 508.1g), tapping a nonattacking creature, and the linked "when you
    /// do" triggered ability that adds its power to this creature's
    /// (`mechanics::enlist`). Each instance works on its own (702.154d).
    Enlist,
    /// Read ahead (rule 702.155a): as this Saga enters, its controller
    /// chooses a number from one to its final chapter number and it enters
    /// with that many lore counters (702.155b, 715.3b); the turn it entered,
    /// a chapter ability triggers only if it has exactly that chapter's
    /// number of lore counters (`mechanics::read_ahead`).
    ReadAhead,
    /// Daybound (rule 702.145b): on a transforming card's front face; it
    /// transforms as it becomes night, enters transformed at night, and
    /// can't transform otherwise (`mechanics::day_night`).
    Daybound,
    /// Nightbound (rule 702.145e): on the back face; it transforms as it
    /// becomes day, and can't transform otherwise (`mechanics::day_night`).
    Nightbound,
    /// Phasing (rule 702.26a): during its controller's untap step, before
    /// they untap anything, it phases out if it's phased in (what phased
    /// out under their control phases in at the same time,
    /// `mechanics::phasing`).
    Phasing,
    /// Devoid (rule 702.114a): a characteristic-defining ability, "This
    /// object is colorless", which functions everywhere, even outside the
    /// game (`mechanics::devoid`: the definition has no colors).
    Devoid,
    /// Fuse (rule 702.102a), on a split card: cast from its owner's hand,
    /// both halves may be cast as one fused split spell
    /// (`CastSpell.fused`, `mechanics::fuse`).
    Fuse,
    /// Cipher (rule 702.99a): an instant or sorcery whose card may be
    /// exiled encoded on a creature its controller controls as it resolves
    /// (`mechanics::cipher`).
    Cipher,
    /// Shadow (rule 702.28a), an evasion ability: a creature with shadow
    /// can't be blocked by creatures without shadow, and a creature without
    /// shadow can't be blocked by creatures with shadow (702.28b; checked as
    /// blockers are declared, 509.1b; `mechanics::shadow`).
    Shadow,
    /// Horsemanship (rule 702.31a), an evasion ability: a creature with
    /// horsemanship can't be blocked by creatures without horsemanship
    /// (702.31b; checked as blockers are declared, 509.1b;
    /// `mechanics::horsemanship`).
    Horsemanship,
    /// Partner and partner—[text] (rules 702.124h-i): only Commander deck
    /// construction uses it (702.124a), but an effect may ask whether an
    /// object has it (702.124n; `mechanics::partner`).
    Partner,
    /// Choose a Background (rule 702.124k), likewise. Not "partner"
    /// (702.124n).
    ChooseABackground,
    /// Doctor's companion (rule 702.124m), likewise.
    DoctorsCompanion,
}

impl Keyword {
    /// Rule 122.1b: the keyword a keyword counter ("a flying counter")
    /// grants, by the counter's name. The rule's others, exalted and the variants
    /// of hexproof, are abilities of their own
    /// ([`Ability::from_counter_name`]).
    pub fn from_counter_name(name: &str) -> Option<Keyword> {
        Some(match name {
            "flying" => Keyword::Flying,
            "first strike" => Keyword::FirstStrike,
            "double strike" => Keyword::DoubleStrike,
            "deathtouch" => Keyword::Deathtouch,
            "phasing" => Keyword::Phasing,
            "decayed" => Keyword::Decayed,
            "haste" => Keyword::Haste,
            "hexproof" => Keyword::Hexproof,
            "indestructible" => Keyword::Indestructible,
            "lifelink" => Keyword::Lifelink,
            "menace" => Keyword::Menace,
            "reach" => Keyword::Reach,
            "shadow" => Keyword::Shadow,
            "trample" => Keyword::Trample,
            "vigilance" => Keyword::Vigilance,
            _ => return None,
        })
    }

    /// Rule 702.14a: the land type a landwalk ability names.
    pub fn landwalk_type(self) -> Option<&'static str> {
        Some(match self {
            Keyword::Plainswalk => "Plains",
            Keyword::Islandwalk => "Island",
            Keyword::Swampwalk => "Swamp",
            Keyword::Mountainwalk => "Mountain",
            Keyword::Forestwalk => "Forest",
            _ => return None,
        })
    }
}

/// A keyword ability that isn't a `Keyword` flag, as a filter asks about it
/// ("a card with flashback", "if it has unearth"): rule 702.1, an object
/// has it whether printed or granted by an effect (613.1f), so its current
/// abilities count.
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
pub enum KeywordAbility {
    /// Flashback (rule 702.34a).
    Flashback,
    /// Warp (rule 702.185a).
    Warp,
    /// Disguise (rule 702.168a), with or without a cost reduction.
    Disguise,
    /// Unearth (rule 702.84a).
    Unearth,
    /// Encore (rule 702.141a).
    Encore,
    /// Foretell (rule 702.143a): "spells that have foretell", "card with
    /// foretell".
    Foretell,
    /// Disturb (rule 702.146a).
    Disturb,
    /// Evoke (rule 702.74a).
    Evoke,
    /// Mutate (rule 702.140a): "creature card with mutate".
    Mutate,
    /// Kicker (rule 702.33a), of any cost.
    Kicker,
    /// Cascade (rule 702.85a): "a spell with cascade", printed or granted.
    Cascade,
    /// Skulk (rule 702.118): "if a creature you control has skulk".
    Skulk,
    /// Escape (rule 702.138a).
    Escape,
    /// Cycling (rule 702.29a), typecycling included (702.29f: "cards with
    /// cycling" includes cards with typecycling).
    Cycling,
    /// Equip (rule 702.6a), in any of its forms.
    Equip,
    /// Embalm (rule 702.128a): "a creature card with eternalize or embalm".
    Embalm,
    /// Eternalize (rule 702.129a).
    Eternalize,
    /// Awaken (rule 702.113a): its spell ability has the target chosen
    /// only when its awaken cost is paid (`CardDefinition::awaken`).
    Awaken,
    /// Soulbond (rule 702.95a): "a creature with soulbond".
    Soulbond,
    /// Suspend (rule 702.62a): "a card with suspend"; with a time counter
    /// on it in exile, it's suspended (702.62b, `ObjectFilter::suspended`).
    Suspend,
    /// Umbra armor (rule 702.89a): "Auras ... have umbra armor".
    UmbraArmor,
    /// Flanking (rule 702.25a): "a creature without flanking".
    Flanking,
    /// Rampage (rule 702.23a), of any number.
    Rampage,
    /// Morph (rule 702.37a), megamorph included (702.37b).
    Morph,
    /// Frenzy (rule 702.68a), of any N.
    Frenzy,
    /// Poisonous (rule 702.70a), of any N.
    Poisonous,
    /// Absorb (rule 702.64a), of any N.
    Absorb,
    /// Landwalk (rule 702.14a), of any kind: the five basic landwalk
    /// keywords and `Ability::Landwalk`.
    Landwalk,
    /// "Bands with other" of any quality (rule 702.22b), which banding
    /// itself isn't: "loses all 'bands with other' abilities".
    BandsWithOther,
    /// Level up (rule 702.87a): "each creature you control with level up".
    LevelUp,
    /// Madness (rule 702.35a), of any cost: "if it has madness".
    Madness,
    /// Fading (rule 702.32a), of any N: "each permanent with fading".
    Fading,
    /// Vanishing (rule 702.63a), with an N or without: "if that creature
    /// doesn't have vanishing".
    Vanishing,
    /// Modular (rule 702.43a), of any N: "each creature you control with
    /// modular".
    Modular,
    /// Cumulative upkeep (rule 702.24a), of any cost: "target enchantment
    /// that doesn't have cumulative upkeep".
    CumulativeUpkeep,
    /// Power-up (rule 702.193a): "the power-up cost of the first power-up
    /// ability you activate".
    PowerUp,
    /// Freerunning (rule 702.173a), of any cost: "a spell that has
    /// freerunning", "card with freerunning".
    Freerunning,
    /// Ward (rule 702.21a), of any cost: "permanents ... lose ward".
    Ward,
    /// Protection (rule 702.16a), from anything: "permanents ... lose
    /// protection".
    Protection,
}

impl KeywordAbility {
    /// The serde default of `StaticAbility::AlternativeActivationCost`'s
    /// keyword (saved before it covered cycling).
    pub fn equip() -> KeywordAbility {
        KeywordAbility::Equip
    }
}

impl KeywordAbility {
    /// Whether `ability` is an instance of this keyword.
    pub fn is(self, ability: &Ability) -> bool {
        // One granted by another object is the same keyword (702.1): who
        // granted it is only for its text to name (201.5a).
        if let Ability::Triggered(TriggeredAbility {
            granted_by: Some(_),
            ..
        })
        | Ability::Activated(ActivatedAbility {
            granted_by: Some(_),
            ..
        }) = ability
        {
            return self.is(&ability.without_granter());
        }
        match self {
            KeywordAbility::Flashback => matches!(ability, Ability::Flashback(_)),
            KeywordAbility::Warp => matches!(ability, Ability::Warp { .. }),
            KeywordAbility::Disguise => ability.is_disguise(),
            KeywordAbility::Unearth => {
                matches!(ability, Ability::Unearth(_) | Ability::UnearthWith(_))
            }
            KeywordAbility::Encore => matches!(ability, Ability::Encore(_)),
            KeywordAbility::Foretell => matches!(ability, Ability::Foretell(_)),
            KeywordAbility::Disturb => matches!(ability, Ability::Disturb(_)),
            KeywordAbility::Evoke => matches!(ability, Ability::Evoke(_)),
            KeywordAbility::Freerunning => matches!(ability, Ability::Freerunning { .. }),
            // Rule 702.21a: the triggered ability `Ability::ward` marks.
            KeywordAbility::Ward => matches!(ability, Ability::Triggered(t) if t.ward),
            KeywordAbility::Protection => matches!(
                ability,
                Ability::ProtectionFrom(_)
                    | Ability::ProtectionKeepingAuras { .. }
                    | Ability::ProtectionKeepingAttached { .. }
            ),
            KeywordAbility::Cascade => crate::mechanics::cascade::is_cascade(ability),
            KeywordAbility::Mutate => matches!(ability, Ability::Mutate(_)),
            KeywordAbility::Escape => matches!(ability, Ability::Escape { .. }),
            KeywordAbility::Cycling => matches!(ability, Ability::Cycling { .. }),
            KeywordAbility::Equip => crate::mechanics::equip::is_equip(ability),
            KeywordAbility::Embalm => matches!(ability, Ability::Embalm(_)),
            KeywordAbility::Eternalize => matches!(ability, Ability::Eternalize { .. }),
            KeywordAbility::Awaken => {
                matches!(ability, Ability::Spell(sa) if sa.targets.iter().any(|t| t.awaken))
            }
            KeywordAbility::Kicker => {
                matches!(
                    ability,
                    Ability::Kicker(_) | Ability::Multikicker(_) | Ability::KickerCost(_)
                )
            }
            // Rule 702.118b: skulk's restriction, as `Ability::skulk` builds it.
            KeywordAbility::Skulk => *ability == Ability::skulk(),
            // Rule 702.95a: either of its two triggered abilities.
            KeywordAbility::Soulbond => crate::mechanics::soulbond::is_soulbond(ability),
            KeywordAbility::Suspend => matches!(ability, Ability::Suspend(_)),
            // Rule 702.89a: the replacement as `Ability::umbra_armor` builds it.
            KeywordAbility::UmbraArmor => *ability == Ability::umbra_armor(),
            KeywordAbility::Flanking => crate::mechanics::flanking::is_flanking(ability),
            KeywordAbility::Rampage => crate::mechanics::rampage::is_rampage(ability),
            KeywordAbility::Morph => matches!(ability, Ability::Morph { .. }),
            KeywordAbility::Frenzy => crate::mechanics::frenzy::is_frenzy(ability),
            KeywordAbility::Poisonous => crate::mechanics::poisonous::is_poisonous(ability),
            KeywordAbility::Absorb => crate::mechanics::absorb::is_absorb(ability),
            KeywordAbility::Landwalk => crate::mechanics::landwalk::is_landwalk(ability),
            KeywordAbility::BandsWithOther => matches!(ability, Ability::BandsWithOther(_)),
            KeywordAbility::LevelUp => matches!(ability, Ability::Activated(a) if a.level_up),
            KeywordAbility::Madness => matches!(ability, Ability::Madness(_)),
            KeywordAbility::Fading => crate::mechanics::fading::is_fading(ability),
            KeywordAbility::Vanishing => crate::mechanics::vanishing::is_vanishing(ability),
            KeywordAbility::Modular => crate::mechanics::modular::is_modular(ability),
            KeywordAbility::CumulativeUpkeep => {
                crate::mechanics::cumulative_upkeep::is_cumulative_upkeep(ability)
            }
            KeywordAbility::PowerUp => matches!(ability, Ability::Activated(a) if a.power_up),
        }
    }
}

/// "Suspend N—[cost]" (rule 702.62a): how many time counters the card is
/// exiled with, and what suspending it costs.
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
pub struct SuspendCost {
    /// N; `None` is "Suspend X—[cost with {X}]. X can't be 0": N is the X
    /// chosen as the card is suspended (107.3), at least 1.
    pub count: Option<u32>,
    pub cost: crate::mana::ManaCost,
}

/// "Evoke [cost]" (rule 702.74a): its mana, and the parts that aren't mana
/// ("Evoke—Exile a white card from your hand"), named in the payment like an
/// additional cost's and paid only with it.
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
pub struct EvokeCost {
    pub cost: crate::mana::ManaCost,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional: Vec<Cost>,
}

/// A keyword's cost (rule 118.9: an alternative cost may be listed in a
/// keyword or applied by another effect).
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
pub enum KeywordCost {
    /// The cost printed after the keyword ("Flashback {2}{R}").
    Mana(ManaCost),
    /// "The [keyword] cost is equal to its mana cost" (a keyword a static
    /// ability grants, 613.1f); rule 118.6: a card with no mana cost has an
    /// unpayable one.
    ItsManaCost,
    /// "Its [keyword] cost is equal to its mana cost reduced by {N}" (rule
    /// 118.7a: only generic mana is reduced; 118.6: a card with no mana
    /// cost has an unpayable one).
    ItsManaCostLess(u32),
    /// "[Keyword] {X}, where X is its mana value" (rule 202.3): that much
    /// generic mana, {0} for a card with no mana cost.
    ItsManaValue,
}

impl KeywordCost {
    /// The cost for a card with these characteristics; `None` if it can't
    /// be paid (118.6).
    pub fn for_card(&self, card: &crate::card::CardDefinition) -> Option<ManaCost> {
        match self {
            KeywordCost::Mana(cost) => Some(cost.clone()),
            KeywordCost::ItsManaCost => card.mana_cost.clone(),
            KeywordCost::ItsManaCostLess(n) => card.mana_cost.clone().map(|mut c| {
                crate::engine::casting::reduce_generic(&mut c, *n);
                c
            }),
            KeywordCost::ItsManaValue => {
                let mana = crate::mana::ManaSymbol::Generic(card.mana_value());
                Some(ManaCost::from(vec![mana]))
            }
        }
    }
}

impl std::fmt::Display for KeywordCost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeywordCost::Mana(cost) => write!(f, "{cost}"),
            KeywordCost::ItsManaCost => {
                f.write_str(&crate::i18n::tr!("keyword-cost-its-mana-cost"))
            }
            KeywordCost::ItsManaCostLess(n) => f.write_str(&crate::i18n::tr!(
                "keyword-cost-its-mana-cost-less",
                count = *n
            )),
            KeywordCost::ItsManaValue => {
                f.write_str(&crate::i18n::tr!("keyword-cost-its-mana-value"))
            }
        }
    }
}

#[allow(clippy::large_enum_variant)]
/// A replicate cost (rule 702.56a).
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
pub enum ReplicateCost {
    /// "Replicate [cost]".
    Mana(ManaCost),
    /// "The replicate cost is equal to its mana cost" (an {X} in it is the
    /// X chosen for the spell).
    ItsManaCost,
    /// "Replicate—[costs]" (rule 118.8), not all of it mana ("Tap an
    /// untapped Horror you control", "Pay {E}{E}{E}").
    Costs(Vec<Cost>),
}

/// `Ability::Bestow`'s fields, or the mana cost alone it was saved as before
/// its cost had other parts.
pub(super) fn bestow_or_mana<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(ManaCost, Vec<Cost>), D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Fields {
            cost: ManaCost,
            #[serde(default)]
            additional: Vec<Cost>,
        },
        Mana(ManaCost),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Fields { cost, additional } => (cost, additional),
        Saved::Mana(cost) => (cost, vec![]),
    })
}

/// `Ability::Foretell`'s, `Ability::Madness`'s, `Ability::Miracle`'s, `Ability::Blitz`'s or `Ability::Emerge`'s cost, or the mana cost
/// alone it was saved as before it could be derived (`KeywordCost::Mana`).
pub(super) fn keyword_cost_or_mana<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<KeywordCost, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Cost(KeywordCost),
        Mana(ManaCost),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Cost(c) => c,
        Saved::Mana(m) => KeywordCost::Mana(m),
    })
}
