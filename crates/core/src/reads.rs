//! Which parts of the state the effects of the layer system read (rules
//! 611.3a, 613), so its results are kept until one of those parts changes
//! (`layers::Carried`).
//!
//! `Parts` divides the state, and the characteristics the layers change; `static_reads`, `condition_reads`,
//! `predicate_reads` and `amount_reads` say which parts working out each
//! piece of a static ability's effect looks at, beyond the object it's
//! applied to and its source (a change of either discards what depends on
//! them anyway). None of their matches has a `_` arm: a new variant fails to
//! compile until someone looks at what evaluating it reads. When in doubt
//! it's `Parts::ANY`, which any change discards: slower, never wrong. In
//! tests every kept result is compared with a fresh one
//! (`layers::check_memo`).

use crate::ability::{Ability, StaticAbility};
use crate::effect::{
    Aggregate, Amount, CharacteristicChanges, Condition, Objects, PlayerRef, Quantity,
};
use crate::event::{EventFilter, EventKind, EventPredicate, History, Window};
use crate::lookups::Kinds;
use crate::object::GameObject;
use crate::player::Player;
use crate::state::{ContinuousEffectKind, GameState};
use crate::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, SourceRelation};
use crate::zone::Zone;
use std::ops::{BitOr, BitOrAssign};

/// A set of parts of the state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Parts {
    parts: u32,
    /// The kinds of event of which it's each one there was this turn, last
    /// turn or before.
    events: Kinds,
}

impl Parts {
    pub(crate) const NONE: Parts = Parts::numbered(0);
    /// The objects in a zone: which they are, and everything about them but
    /// `STATUS` and `RECORDS`.
    const BATTLEFIELD: Parts = Parts::numbered(1);
    const GRAVEYARD: Parts = Parts::numbered(1 << 1);
    const HAND: Parts = Parts::numbered(1 << 2);
    const LIBRARY: Parts = Parts::numbered(1 << 3);
    const EXILE: Parts = Parts::numbered(1 << 4);
    /// The spells and abilities on the stack, too.
    const STACK: Parts = Parts::numbered(1 << 5);
    const COMMAND: Parts = Parts::numbered(1 << 6);
    /// Cards outside the game being cast from there (400.11).
    const OUTSIDE: Parts = Parts::numbered(1 << 15);
    /// Objects' tapped status, damage, and part in combat.
    pub(crate) const STATUS: Parts = Parts::numbered(1 << 7);
    /// What objects keep count of for their own abilities, and who has seen
    /// them.
    pub(crate) const RECORDS: Parts = Parts::numbered(1 << 8);
    /// Life, counters and designations of players.
    const PLAYERS: Parts = Parts::numbered(1 << 9);
    const MANA: Parts = Parts::numbered(1 << 10);
    /// Whose turn it is and the step, with day and night (732).
    const TURN: Parts = Parts::numbered(1 << 11);
    /// Every event, and which of them happened at once.
    const HISTORY: Parts = Parts {
        parts: 1 << 12,
        events: Kinds::ALL,
    };
    /// How objects last existed (608.2h).
    const LAST_KNOWN: Parts = Parts::numbered(1 << 13);
    /// Everything else.
    const OTHER: Parts = Parts::numbered(1 << 14);
    /// Not parts of the state, but of what the layers make of an object
    /// (613.1d-g): its types, subtypes, supertypes and name.
    pub(crate) const TYPES: Parts = Parts::numbered(1 << 16);
    pub(crate) const COLORS: Parts = Parts::numbered(1 << 17);
    /// The abilities it gains, and those it loses.
    pub(crate) const GAINS: Parts = Parts::numbered(1 << 18);
    pub(crate) const LOSSES: Parts = Parts::numbered(1 << 19);
    const ABILITIES: Parts = Parts::numbered(1 << 18 | 1 << 19);
    /// Its power and toughness, which only a creature has.
    pub(crate) const POWER: Parts = Parts::numbered(1 << 20);
    /// All of it.
    pub(crate) const ANY: Parts = Parts {
        parts: (1 << 21) - 1,
        events: Kinds::ALL,
    };
    pub(crate) const ALL_ZONES: Parts = Parts::numbered(((1 << 7) - 1) | (1 << 15));

    const fn numbered(parts: u32) -> Parts {
        Parts {
            parts,
            events: Kinds::NONE,
        }
    }

    /// The events of these kinds.
    fn events(events: Kinds) -> Parts {
        Parts { parts: 0, events }
    }

    pub(crate) fn meets(self, other: Parts) -> bool {
        self.parts & other.parts != 0 || self.events.meets(other.events)
    }

    pub(crate) fn of_zone(zone: Zone) -> Parts {
        match zone {
            Zone::Battlefield | Zone::PhasedOut => Parts::BATTLEFIELD,
            Zone::Graveyard(_) => Parts::GRAVEYARD,
            Zone::Hand(_) => Parts::HAND,
            Zone::Library(_) => Parts::LIBRARY,
            Zone::Exile => Parts::EXILE,
            Zone::Stack => Parts::STACK,
            Zone::Command => Parts::COMMAND,
            Zone::Outside(_) => Parts::OUTSIDE,
        }
    }

    /// Where objects a filter looks for are.
    fn of_filter_zone(zone: FilterZone) -> Parts {
        match zone {
            FilterZone::Battlefield => Parts::BATTLEFIELD,
            FilterZone::Stack => Parts::STACK,
            FilterZone::Graveyard => Parts::GRAVEYARD,
            FilterZone::Library => Parts::LIBRARY,
            FilterZone::Hand => Parts::HAND,
            FilterZone::Exile => Parts::EXILE,
            FilterZone::Command => Parts::COMMAND,
            FilterZone::Any => Parts::ALL_ZONES,
            FilterZone::Outside => Parts::PLAYERS | Parts::OUTSIDE,
        }
    }
}

impl BitOr for Parts {
    type Output = Parts;
    fn bitor(self, other: Parts) -> Parts {
        Parts {
            parts: self.parts | other.parts,
            events: self.events.with(other.events),
        }
    }
}

impl BitOrAssign for Parts {
    fn bitor_assign(&mut self, other: Parts) {
        *self = *self | other;
    }
}

fn union(parts: impl IntoIterator<Item = Parts>) -> Parts {
    parts.into_iter().fold(Parts::NONE, |a, b| a | b)
}

/// What an ability of an object makes the layers read: a static ability
/// that applies there.
pub(crate) fn ability_reads(a: &Ability) -> Parts {
    match a {
        Ability::Static(st) => static_reads(st),
        Ability::Keyword(..)
        | Ability::Kicker(..)
        | Ability::Multikicker(..)
        | Ability::Replicate(..)
        | Ability::RepeatableAdditionalCost(..)
        | Ability::Squad(..)
        | Ability::Buyback(..)
        | Ability::Splice { .. }
        | Ability::Spliced { .. }
        | Ability::Entwine(..)
        | Ability::Offering(..)
        | Ability::KickerCost(..)
        | Ability::Offspring(..)
        | Ability::Activated(..)
        | Ability::Triggered(..)
        | Ability::Spell(..)
        | Ability::Enchant(..)
        | Ability::EnchantPlayer(..)
        | Ability::Equip(..)
        | Ability::AdditionalCost(..)
        | Ability::Flashback(..)
        | Ability::FlashbackAdditionalCost(..)
        | Ability::Miracle(..)
        | Ability::Madness(..)
        | Ability::MadnessAdditionalCost(..)
        | Ability::Affinity(..)
        | Ability::CostsLess { .. }
        | Ability::HexproofFrom(..)
        | Ability::HexproofFromAbilities
        | Ability::CostsLessBy(..)
        | Ability::CostsMoreBy(..)
        | Ability::CostsLessMana { .. }
        | Ability::CostsMoreMana { .. }
        | Ability::AlternativeCost { .. }
        | Ability::FlashIfPaying(..)
        | Ability::SpendOnlyColorOnX(..)
        | Ability::SpendOnlyManaFrom(..)
        | Ability::ProtectionFrom(..)
        | Ability::ProtectionKeepingAuras { .. }
        | Ability::ProtectionKeepingAttached { .. }
        | Ability::CastFromGraveyardWithCosts(..)
        | Ability::CastFromGraveyardIf(..)
        | Ability::MayCastThisFrom(..)
        | Ability::FlashIf(..)
        | Ability::CastOnly(..)
        | Ability::Plot(..)
        | Ability::Warp { .. }
        | Ability::Blitz { .. }
        | Ability::Freerunning { .. }
        | Ability::Dash(..)
        | Ability::Mayhem(..)
        | Ability::Harmonize(..)
        | Ability::BeamMeUp { .. }
        | Ability::Companion(..)
        | Ability::Escape { .. }
        | Ability::Disturb(..)
        | Ability::MoreThanMeetsTheEye(..)
        | Ability::Cleave { .. }
        | Ability::Overload { .. }
        | Ability::Foretell(..)
        | Ability::Suspend(..)
        | Ability::CastFromGraveyardUsing(..)
        | Ability::EquipQuality { .. }
        | Ability::EquipPlaneswalker(..)
        | Ability::EquipCostsLess { .. }
        | Ability::Casualty(..)
        | Ability::CasualtyX { .. }
        | Ability::Teamwork(..)
        | Ability::Station
        | Ability::Reconfigure { .. }
        | Ability::Embalm(..)
        | Ability::Eternalize { .. }
        | Ability::Encore(..)
        | Ability::Unearth(..)
        | Ability::UnearthWith(..)
        | Ability::Scavenge(..)
        | Ability::Craft(..)
        | Ability::Conspire
        | Ability::EquipWith(..)
        | Ability::Cycling { .. }
        | Ability::Sneak(..)
        | Ability::OptionalAdditionalCost(..)
        | Ability::WebSlinging(..)
        | Ability::Gift { .. }
        | Ability::Evoke(..)
        | Ability::Escalate(..)
        | Ability::Emerge { .. }
        | Ability::Ninjutsu(..)
        | Ability::CommanderNinjutsu(..)
        | Ability::Impending { .. }
        | Ability::Bestow { .. }
        | Ability::Mutate(..)
        | Ability::Morph { .. }
        | Ability::Disguise(..)
        | Ability::DisguiseCostsLess { .. }
        | Ability::Toxic(..)
        | Ability::Landwalk(..)
        | Ability::BandsWithOther(..) => Parts::NONE,
    }
}

/// What working out the effect of `st` in the layers reads. Static
/// abilities that don't apply there read nothing for them.
pub(crate) fn static_reads(st: &StaticAbility) -> Parts {
    use StaticAbility as S;
    match st {
        S::ModifyPowerToughness {
            filter,
            power,
            toughness,
        } => filter_reads(filter) | amount_reads(power) | amount_reads(toughness),
        S::GrantAbility { filter, ability } => filter_reads(filter) | ability_reads(ability),
        S::CharacteristicPowerToughness { power, toughness } => {
            amount_reads(power) | amount_reads(toughness)
        }
        S::SetCharacteristics { filter, changes } => filter_reads(filter) | changes_reads(changes),
        // "As long as ..." matters where the ability it's on does.
        S::Conditional { condition, ability } => {
            if applies_in_layers(ability) {
                condition_reads(condition) | static_reads(ability)
            } else {
                Parts::NONE
            }
        }
        S::HasFullTextOfTopGraveyardCard { filter, with } => {
            Parts::of_filter_zone(FilterZone::Graveyard)
                | filter_reads(filter)
                | union(with.iter().map(ability_reads))
        }
        S::HasAbilitiesOf { from, to, .. } => {
            matching_reads(from) | to.as_ref().map_or(Parts::NONE, filter_reads)
        }
        S::SetsBasePowerToughness { power, toughness } => {
            union(power.iter().chain(toughness).map(amount_reads))
        }
        S::EntersTapped { .. }
        | S::EntersUntapped { .. }
        | S::EntersPrepared { .. }
        | S::EntersTappedAndAttacking { .. }
        | S::BeholdOrEntersTapped { .. }
        | S::MayEnterTapped { .. }
        | S::EntersWithCounters { .. }
        | S::EntersWithCountersOfKinds { .. }
        | S::EntersWithEachKindOfCounter { .. }
        | S::EntersAs { .. }
        | S::CharacteristicSubtypes(..)
        | S::Restriction { .. }
        | S::Replace { .. }
        | S::Prevent { .. }
        | S::CostToAttack { .. }
        | S::MaxAttackersEachCombat { .. }
        | S::MaxBlockersEachCombat { .. }
        | S::AttackWithAtLeastOneIfAble { .. }
        | S::CostToBlock { .. }
        | S::CantCast { .. }
        | S::CantPlayLands { .. }
        | S::CastOnlyAsSorcery
        | S::CantCauseYouTo { .. }
        | S::PayLifeForMana(_)
        | S::IgnoresEffectOf { .. }
        | S::CantPlayFromHand
        | S::AdditionalLoyaltyCost(..)
        | S::SpendAsThoughAnyColor { .. }
        | S::SpendManaAsThough { .. }
        | S::SpendManaOnlyAsColorless { .. }
        | S::TargetingThisCostsLife { .. }
        | S::TargetingThisCostsMore { .. }
        | S::TargetingCostsLess { .. }
        | S::SpellsYouCastHave { .. }
        | S::CantBeCopied
        | S::AsYouCascade(..)
        | S::AdditionalLand
        | S::PlayersPlayAdditionalLand { .. }
        | S::AnyNumberOfLands
        | S::PlotCostReduction { .. }
        | S::MayPlot { .. }
        | S::CostReduction { .. }
        | S::CostReductionBy { .. }
        | S::CostReductionMana { .. }
        | S::ActivationCostReduction { .. }
        | S::MaximumHandSize(..)
        | S::MaximumHandSizeChange(..)
        | S::ForPlayers { .. }
        | S::CostIncrease { .. }
        | S::CostIncreaseBy { .. }
        | S::CostIncreaseMana { .. }
        | S::SpellCostsAlso { .. }
        | S::ColorlessDamageSources { .. }
        | S::ActivationCostIncrease { .. }
        | S::DevotionModifier(..)
        | S::CastAsThoughFlash { .. }
        | S::CastWithoutPayingManaCost { .. }
        | S::MayPlay { .. }
        | S::AnyManaForSpells { .. }
        | S::AnyColorForSpells { .. }
        | S::AnyTypeForOneManaCost
        | S::AsEntersBecomes { .. }
        | S::AsEntersPayLife { .. }
        | S::AlsoAsTurnedFaceUp(..)
        | S::PlayWithTopCardRevealed
        | S::RevealFirstDrawEachTurn
        | S::RevealEachCardDrawn
        | S::DrawFromBottom
        | S::CountersRemain { .. }
        | S::MayLookAt(..)
        | S::PlayWithHandRevealed
        | S::Controlled
        | S::ControlledWhileSearching
        | S::IfCommander(..)
        | S::NotesManaValuesOfExiledCards
        | S::FoundCardsExiled
        | S::AdditionalVote { .. }
        | S::VotesChosen
        | S::MayRevealFirstDrawEachTurn
        | S::CantBeCast { .. }
        | S::GainControlOfAttached
        | S::MonarchControlsAttached
        | S::MayBeginGameOnBattlefield { .. }
        | S::GrantToPlayedThisWay(..)
        | S::PlayedThisWayIs(..)
        | S::PlayedThisWayCostsLess(..)
        | S::CastThisWayAsThoughFlash
        | S::AsEntersChooseObject { .. }
        | S::AsEntersEffect { .. }
        | S::AlternativeEchoCost { .. }
        | S::AsTransformsInto { .. }
        | S::AsTurnedFaceUp { .. }
        | S::AttachedIsCopyOfChosen
        | S::AsBecomesAttachedChooseObject { .. }
        | S::ColorWordsBecomeChosen
        | S::DelayedIfCastWithoutSorceryTiming { .. }
        | S::AsEntersExile { .. }
        | S::MayRevealFromOpeningHand { .. }
        | S::MayLookAtTopOfLibrary
        | S::AsEntersChoose { .. }
        | S::AsEntersChooseSharedCardType { .. }
        | S::AsBecomesAttachedChoose { .. }
        | S::EntersAsCopy { .. }
        | S::MayExertAsItAttacks
        | S::EntersUnderChosenPlayersControl
        | S::NoLossForZeroLife
        | S::ChoosesOpponentsBlocks
        | S::ChoosesOpponentsAttackers
        | S::BlockersInRandomPiles
        | S::CastWhileSearchingLibrary
        | S::AttackingPlayerChoosesBlocks
        | S::MorphCostIncrease(..)
        | S::MayIgnore { .. }
        | S::PermanentsCantPhaseIn
        | S::OptionalLifeForReduction { .. }
        | S::OptionalManaForCounters { .. }
        | S::PlayersCantPayForCosts { .. }
        | S::CantCastFrom { .. }
        | S::PlayFromOtherGraveyardsAsYours
        | S::CountedAsNamed { .. }
        | S::RefersToTheDraft
        | S::NoMaximumHandSize
        | S::SurveilLooksAtAdditional { .. }
        | S::YouHave(..)
        | S::TargetAsThoughNoHexproof { .. }
        | S::TargetAsThoughNoShroud { .. }
        | S::MustTargetIfAble { .. }
        | S::CantBeTargeted { .. }
        | S::CantBeTargetedByWhatTargetsOnly { .. }
        | S::AttackingDoesntTap { .. }
        | S::ContinuesUntilEndOfTurn { .. }
        | S::NotTargetedBySpellsOrActivatedAbilities { .. }
        | S::CantBeEnchanted { .. }
        | S::CantGainControl { .. }
        | S::PlayWithCardsRevealed(..)
        | S::CastTargetRestriction { .. }
        | S::MaxCounters { .. }
        | S::CantHaveKeyword { .. }
        | S::NotPutIntoGraveyardForZeroLoyalty { .. }
        | S::AssignsCombatDamageAsThoughPowerPositive
        | S::SkipStep { .. }
        | S::MayChooseNotToUntap
        | S::UntapLimit { .. }
        | S::UntapOnlyChosenType { .. }
        | S::MaySkipTurn { .. }
        | S::AttachOnlyTo(..)
        | S::SkipExtraTurns
        | S::ToHandAsItResolves
        | S::MaySkipStep { .. }
        | S::LoyaltyAbilitiesAtInstantSpeed { .. }
        | S::LoyaltyActivationsEachTurn { .. }
        | S::AdditionalLoyaltyActivation { .. }
        | S::AttackAsThoughNoDefender { .. }
        | S::AttackPlayersAsThoughNoDefender { .. }
        | S::BlockAsThoughUntapped { .. }
        | S::ActivateAsThoughHaste { .. }
        | S::AttackAsThoughHaste { .. }
        | S::AssignCombatDamageByToughness { .. }
        | S::LethalDamageByPower { .. }
        | S::AssignCombatDamageAsThoughUnblocked { .. }
        | S::DivideCombatDamageAmongDefenders { .. }
        | S::AssignUnblockedDamageToACreature { .. }
        | S::TapForMana { .. }
        | S::AssignCombatDamageOfYourAttackers
        | S::CountsForTapCosts { .. }
        | S::KeepUnspentMana { .. }
        | S::UnspentManaCostsLife { .. }
        | S::Cant(..)
        | S::DamageCantBePrevented { .. }
        | S::DamageDealtAsThoughSourceHad { .. }
        | S::LegendRuleDoesntApply { .. }
        | S::PowerUpAdditionalActivation
        | S::UnlockCostReduction { .. }
        | S::BuybackCostReduction { .. }
        | S::AlternativeCostReduction { .. }
        | S::KeywordAbilitiesCostLess { .. }
        | S::KeywordAbilitiesMoreTimesEachTurn { .. }
        | S::ActivateAsThoughNotActivated { .. }
        | S::Foretelling { .. }
        | S::Storied
        | S::Ascend
        | S::SpaceSculptor
        | S::Tribute(..)
        | S::Riot
        | S::Unleash
        | S::EntersWithCounterChoice { .. }
        | S::Amplify(..)
        | S::EntersOnlyIf { .. }
        | S::AsEntersSacrifice { .. }
        | S::Devour { .. }
        | S::EnteringDoesntTrigger { .. }
        | S::DyingDoesntTrigger { .. }
        | S::WardDoesntTrigger { .. }
        | S::CoinsComeUpHeads { .. }
        | S::CoinsFlippedTwice { .. }
        | S::MinimumTotalMana { .. }
        | S::EquipAtInstantSpeed
        | S::MayExileHandWhenDecidingToMulligan
        | S::SkipCombatPhases { .. }
        | S::RollExtraDie { .. }
        | S::ChangesRolls { .. }
        | S::CantVentureMoreThanOnceEachTurn
        | S::DamageNotRemovedDuringCleanup { .. }
        | S::UntapDuringOtherPlayersUntapSteps { .. }
        | S::ReturnsToHandAsYouUntap { .. }
        | S::MayDiscardThis
        | S::DrawsDuringOpponentsDrawSteps
        | S::TriggersAdditionalTime { .. }
        | S::AlternativeActivationCost { .. }
        | S::SpellAlternativeCost { .. }
        | S::EquipCostReduction { .. } => Parts::NONE,
    }
}

/// Whether the layers work out an effect of `st` (rules 613.1c-g).
pub(crate) fn applies_in_layers(st: &StaticAbility) -> bool {
    match st {
        StaticAbility::Conditional { ability, .. } => applies_in_layers(ability),
        StaticAbility::ModifyPowerToughness { .. }
        | StaticAbility::GrantAbility { .. }
        | StaticAbility::CharacteristicPowerToughness { .. }
        | StaticAbility::SetCharacteristics { .. }
        | StaticAbility::HasAbilitiesOf { .. }
        | StaticAbility::SetsBasePowerToughness { .. } => true,
        _ => false,
    }
}

/// What working out changes of characteristics reads.
fn changes_reads(c: &CharacteristicChanges) -> Parts {
    union(c.add_abilities.iter().map(ability_reads))
        | c.set_base_pt_amounts
            .as_ref()
            .map_or(Parts::NONE, |(p, t)| amount_reads(p) | amount_reads(t))
        | c.add_creature_types_of
            .as_ref()
            .map_or(Parts::NONE, |f| filter_reads(f) | Parts::TYPES)
}

/// What a resolved effect makes the layers read (611.2c); `None` if it has
/// no part in them.
pub(crate) fn effect_reads(kind: &ContinuousEffectKind) -> Option<Parts> {
    use ContinuousEffectKind as K;
    match kind {
        K::ModifyPowerToughness { .. } | K::SwitchPowerToughness | K::ChangeText { .. } => {
            Some(Parts::NONE)
        }
        K::GainAbility(a) => Some(ability_reads(a)),
        K::RulesText { abilities, .. } => Some(union(abilities.iter().map(ability_reads))),
        K::Characteristics(c) => Some(changes_reads(c)),
        K::PreventionShield(..)
        | K::RegenerationShield
        | K::RegenerationShieldThen(..)
        | K::ControlChange { .. }
        | K::PlayerAbilities { .. }
        | K::ExileAsItResolves { .. }
        | K::CopyEnds { .. } => None,
    }
}

/// What judging one object by `filter` reads, beyond that object and the
/// source.
pub(crate) fn filter_reads(filter: &ObjectFilter) -> Parts {
    union(filter.all.iter().map(predicate_reads))
}

/// What finding the objects matching `filter` reads.
fn matching_reads(filter: &ObjectFilter) -> Parts {
    Parts::of_filter_zone(filter.zone) | filter_reads(filter)
}

/// What judging another object, one the first is attached to or the like,
/// by `filter` reads: only the source if that's what the filter names.
fn other_reads(filter: &ObjectFilter) -> Parts {
    let source = filter.all.iter().any(|p| {
        matches!(
            p,
            Predicate::Source(SourceRelation::Itself | SourceRelation::Granter)
        )
    });
    let others = if source {
        Parts::NONE
    } else {
        Parts::ALL_ZONES | Parts::LAST_KNOWN
    };
    others | filter_reads(filter)
}

fn predicate_reads(p: &Predicate) -> Parts {
    use Predicate as P;
    let bounds = |min: &Option<Box<Amount>>, max: &Option<Box<Amount>>| {
        union(min.iter().chain(max).map(|a| amount_reads(a)))
    };
    match p {
        P::Not(inner) => predicate_reads(inner),
        P::AnyOf(filters) => union(filters.iter().map(filter_reads)),
        P::Type(_)
        | P::TypeFaceUp(_)
        | P::Subtype(_)
        | P::Supertype(_)
        | P::Name(_)
        | P::NonlegendaryCreatureName
        | P::Nameless => Parts::TYPES,
        P::Color(_) | P::Multicolored | P::ColorCount { .. } => Parts::COLORS,
        P::Keyword(_)
        | P::Toxic
        | P::Modal
        | P::NoAbilities
        | P::HasManaAbility
        | P::ActivatedAbilities { .. }
        | P::WithKeywordAbility(_)
        | P::ProtectionFromColor(_)
        | P::HasWhatCounterGives(_)
        | P::WithEnchant(_) => Parts::ABILITIES,
        P::Power { .. }
        | P::Toughness { .. }
        | P::BasePowerToughness { .. }
        | P::PowerAboveBase
        | P::PowerEqualsToughness
        | P::ToughnessAbovePower => Parts::POWER | Parts::TYPES,
        P::ColorCountAmount { min, max } => Parts::COLORS | bounds(min, max),
        P::ManaValueAmount { min, max } => bounds(min, max),
        P::PowerAmount { min, max }
        | P::ToughnessAmount { min, max }
        | P::PowerPlusToughness { min, max } => Parts::POWER | Parts::TYPES | bounds(min, max),
        P::AmountForItAtLeast { amount, .. } => amount_reads(amount),
        P::Controller(who)
        | P::Owner(who)
        | P::AttachedToPlayer(who)
        | P::PlayedBy(who)
        | P::CastBy(who)
        | P::ProtectedBy(who) => controller_reads(*who),
        P::AttachedTo(other) | P::HasAttached(other) | P::PairedWith(other) => other_reads(other),
        P::GreatestPowerAmongItsControllers => Parts::BATTLEFIELD | Parts::POWER | Parts::TYPES,
        P::Equipped | P::Modified => Parts::BATTLEFIELD | Parts::TYPES,
        P::GreatestManaValueAmong(among)
        | P::SameManaValueAs(among)
        | P::ControllerControls(among) => matching_reads(among),
        P::Tapped
        | P::ControlledSinceTurnBegan
        | P::Saddled
        | P::Attacking
        | P::InCombat
        | P::Blocked
        | P::AttackingBattle => Parts::STATUS,
        P::AttackingAlone | P::BlockingAlone => Parts::STATUS | Parts::BATTLEFIELD,
        P::AttackingPlayer { player, .. } => {
            Parts::STATUS | Parts::BATTLEFIELD | controller_reads(*player)
        }
        P::Unblocked => Parts::STATUS | Parts::TURN,
        P::EnteredZoneThisTurn => Parts::TURN,
        P::ExiledByYourAbility => Parts::EXILE,
        P::TopOfLibrary | P::BottomOfLibrary => Parts::LIBRARY,
        P::DealtCombatDamage | P::DealtDamage => Parts::RECORDS,
        P::Source(relation) => source_reads(*relation),
        // Only the object judged itself.
        P::CopiableType(..)
        | P::CardItIs(..)
        | P::DoubleFaced
        | P::ManaValue { .. }
        | P::ManaValueParity(..)
        | P::XInManaCost
        | P::ManaCost(..)
        | P::ManaCostPayableByManaSpentOnX
        | P::PhyrexianManaInCost
        | P::HasAdventure
        | P::ManaSymbolOf(..)
        | P::Token
        | P::Transformed
        | P::Card
        | P::Emblem
        | P::Counter(..)
        | P::CountersAtLeast { .. }
        | P::AnyCounter
        | P::FaceDown
        | P::Prepared
        | P::Suspected
        | P::InSector(_)
        | P::Harnessed
        | P::Renowned
        | P::Monstrous
        | P::RingBearer
        | P::TributePaid
        | P::Solved
        | P::AttachedToPermanent
        | P::WasCast
        | P::Kicked
        | P::CastUsingTeamwork
        | P::AnotherPlayerSpentMana
        | P::CastFromHand
        | P::CastFrom(..)
        | P::EnteredFrom(..)
        | P::AlternativeCostPaid(..)
        | P::Warped
        | P::Foretold
        | P::WasForetold
        | P::ObjectIn(..)
        | P::Affected
        | P::Commander => Parts::NONE,
        P::LegalTargetOf(..)
        | P::ChoosableDamageSource
        | P::LastControlledBy(..)
        | P::CouldEnterBattlefield(..)
        | P::LastDrawnThisTurn
        | P::NthSpellThisTurn { .. }
        | P::NthSpellThisTurnAmount { .. }
        | P::DifferentNameFrom(..)
        | P::Goaded(..)
        | P::Shares { .. }
        | P::SharesWithEvents { .. }
        | P::CouldEnchant(..)
        | P::WasAttachedTo(..)
        | P::UntappedAtTurnStart
        | P::ExcessDamageThisTurn
        | P::EventsThisTurn { .. }
        | P::BandedWith(..)
        | P::Blocking(..)
        | P::BeingBlockedBy(..)
        | P::BlockedBy(..)
        | P::BlockedByThisTurn(..)
        | P::BlockedThisTurn(..)
        | P::BlockedOrBlockedByThisTurn(..)
        | P::BlockedOrBlockedByThisCombat(..)
        | P::DeclaredThisCombat(..)
        | P::AttackedThisTurn
        | P::PutOntoBattlefieldBy(..)
        | P::AttackedBattleThisTurn
        | P::Targeting(..)
        | P::TargetOfAbilityFrom(..)
        | P::TargetingPlayer(..)
        | P::TargetsOnly(..)
        | P::TargetsOnlyPlayer(..)
        | P::SingleTarget
        | P::WithSingleTarget
        | P::WithTargets
        | P::IsTarget(..)
        | P::AttachableBy(..)
        | P::AttachableByAll(..)
        | P::CouldProduceTypeOf(..)
        | P::CouldProduce(..)
        | P::AmongTargets
        | P::SameNameAsTarget(..)
        | P::SameNameAsSplicedOnto(..)
        | P::TargetedBy(..)
        | P::SameNameAs(..)
        | P::SameCardAs(..)
        | P::Is(..)
        | P::Became(..)
        | P::Last(..)
        | P::ForAnyPlayer
        | P::BeingCycled => Parts::ANY,
    }
}

fn source_reads(relation: SourceRelation) -> Parts {
    use SourceRelation as R;
    match relation {
        R::Itself
        | R::Granter
        | R::EnchantedOrEquipped
        | R::EnchantedOrEquippedThen(_)
        | R::AttachedToIt
        | R::AttachedToSameObject
        | R::ConvokedIt
        | R::CreatedIt
        | R::Named(_)
        | R::LinkedToIt
        | R::WhatItsAbout
        | R::HauntedByIt
        | R::ExiledWithIt
        | R::LastCreatureCardExiledWithIt
        | R::UsedToCraftIt
        | R::ExiledWithDelve
        | R::ExiledWithEscape
        | R::RememberedByIt
        | R::ChosenParity => Parts::NONE,
        R::ChosenType
        | R::TypeChosenThisWay
        | R::ChosenCardType
        | R::ChosenName
        | R::AnyNameChosen => Parts::TYPES,
        R::ChosenColor | R::SecondChosenColor | R::ColorOfEventMana => Parts::COLORS,
        R::CrewedIt | R::CrewedByIt | R::SaddledIt => Parts::STATUS,
        R::InCombatWithIt | R::AttackingWhatItAttacks => Parts::STATUS | Parts::LAST_KNOWN,
        R::WasAttachedToIt => Parts::LAST_KNOWN,
        R::TargetsIt => Parts::STACK,
        R::DamagedByIt => Parts::HISTORY | Parts::LAST_KNOWN,
    }
}

fn controller_reads(who: ControllerFilter) -> Parts {
    use ControllerFilter as C;
    match who {
        C::Any
        | C::You
        | C::Opponent
        | C::Specific(_)
        | C::EnchantedPlayer
        | C::OtherThanEnchantedPlayer
        | C::ChosenPlayer
        | C::ChoseWord(_) => Parts::NONE,
        C::ActivePlayer => Parts::TURN,
        C::Monarch | C::MostLife => Parts::PLAYERS,
        C::ControllerOfAttached => Parts::BATTLEFIELD | Parts::LAST_KNOWN,
        C::TargetPlayer(_)
        | C::TargetPlayerOrController(_)
        | C::TriggeringPlayer
        | C::ControllerOf(_)
        | C::DealtCombatDamageBySource
        | C::ThatPlayer
        | C::DefendingPlayer
        | C::ItsController => Parts::ANY,
    }
}

fn player_reads(who: PlayerRef) -> Parts {
    use PlayerRef as R;
    match who {
        R::Controller
        | R::OwnerOfThis
        | R::Specific(_)
        | R::ChosenPlayer
        | R::EnchantedPlayer
        | R::ItsController => Parts::NONE,
        // In turn order, among those still in the game.
        R::EachOpponent | R::EachPlayer | R::EachPlayerStartingWithYou => {
            Parts::PLAYERS | Parts::TURN
        }
        R::ActivePlayer => Parts::TURN,
        R::Monarch => Parts::PLAYERS,
        R::WithInitiative => Parts::PLAYERS,
        R::OpponentsVoting { .. } => Parts::PLAYERS | Parts::TURN,
        R::ControllerOfAttached | R::OwnerOfAttached => Parts::ALL_ZONES | Parts::LAST_KNOWN,
        // Bound by the condition or amount asking about each player.
        R::ThatPlayer => Parts::NONE,
        R::EachOtherThanThatPlayer => Parts::PLAYERS | Parts::TURN,
        R::Target(_)
        | R::ControllerOfTarget(_)
        | R::OwnerOfTarget(_)
        | R::DefendingPlayer
        | R::GiftRecipient
        | R::EachTargetPlayer
        | R::ChosenForManaAbility
        | R::TargetOrItsController(_)
        | R::EachOtherThanTarget(_)
        | R::Triggering
        | R::ControllerOf(_)
        | R::OwnerOf(_)
        | R::EachOtherThanTriggering
        | R::ControllerOfGranter
        | R::CasterOfGranter
        | R::CoinCameUpTails
        | R::EachWhoDoes
        | R::EachFriend
        | R::EachFoe
        | R::LastTargeted => Parts::ANY,
    }
}

/// What finding the objects `what` denotes, and their characteristics,
/// reads.
fn objects_reads(what: &Objects) -> Parts {
    use Objects as O;
    match what {
        O::This | O::Affected => Parts::NONE,
        O::Attached => Parts::ALL_ZONES | Parts::LAST_KNOWN,
        O::Matching(filter) => matching_reads(filter),
        O::InEvents { .. } | O::OnStack { .. } => Parts::ANY,
        O::LinkedToThis => Parts::ALL_ZONES | Parts::LAST_KNOWN,
        O::TopOfLibrary { of, count } | O::BottomOfLibrary { of, count } => {
            Parts::LIBRARY | player_reads(*of) | amount_reads(count)
        }
        O::Target(_)
        | O::EachTarget
        | O::TargetsOfInstance(_)
        | O::ExiledWithThis
        | O::Called(_)
        | O::LastMoved
        | O::MostVoted
        | O::VotedFor
        | O::LastSacrificed
        | O::PaidForCost
        | O::PermanentsPaidForCost
        | O::ConvokedThis
        | O::LastChosen
        | O::Tracked
        | O::LastTapped
        | O::DamageSource
        | O::ReturnedForCost
        | O::DiscardedForCost
        | O::SacrificedForCost
        | O::ChosenForCost
        | O::ExiledForCost
        | O::CastThisWay
        | O::CounteredAbilitySources
        | O::CopiedBy(_)
        | O::TargetsOf(_)
        | O::TargetAsChosen(_)
        | O::Triggering
        | O::TriggeringOther => Parts::ANY,
    }
}

fn quantity_reads(what: &Quantity) -> Parts {
    use Quantity as Q;
    match what {
        Q::Power | Q::Toughness | Q::BasePower | Q::BaseToughness => Parts::POWER | Parts::TYPES,
        Q::ColorCount | Q::SnowManaOfItsColorsSpentToCast => Parts::COLORS,
        Q::CreatureTypes | Q::SupertypesTypesAndSubtypes => Parts::TYPES,
        Q::TotalToxicValue => Parts::ABILITIES,
        Q::ManaValue
        | Q::CardManaValue
        | Q::Counters(_)
        | Q::ManaSpentToCast
        | Q::ManaOfTypeSpentOnX(_)
        | Q::SnowManaSpentToCast
        | Q::ValueOfX
        | Q::TotalCounters
        | Q::NotedCreatureTypes
        | Q::MostStoredResultsAlike
        | Q::Level
        | Q::ManaSymbols(_)
        | Q::CreaturesThatConvokedIt
        | Q::ColoredManaSymbols
        | Q::TimesKicked
        | Q::TimesPaid(_)
        | Q::TimesMutated => Parts::NONE,
        Q::CardsAboveItInLibrary => Parts::ANY,
        Q::CreaturesThatCrewedIt => Parts::STATUS,
        Q::ModesChosen => Parts::STACK,
        Q::CardsAboveIt(filter) | Q::CardsBelowIt(filter) => {
            Parts::GRAVEYARD | filter_reads(filter)
        }
        Q::AttachedWhenItLeft(filter) => {
            Parts::BATTLEFIELD | Parts::LAST_KNOWN | filter_reads(filter)
        }
        Q::Devoured(filter) => Parts::LAST_KNOWN | filter_reads(filter),
        Q::ColorsOfManaSpentToCast
        | Q::ManaOfTypeSpentToCast(_)
        | Q::ManaFromSourcesSpentToCast(_)
        | Q::SpellsCastBeforeItThisTurn
        | Q::SpellsItsCasterCastBeforeItThisGame
        | Q::StationAmount
        | Q::TotalBushido => Parts::ANY,
    }
}

fn aggregate_reads(what: &Aggregate) -> Parts {
    use Aggregate as A;
    match what {
        A::TotalPowerAsLastExisted => Parts::LAST_KNOWN | Parts::POWER | Parts::TYPES,
        A::TotalManaSpentToCast => Parts::LAST_KNOWN,
        A::TotalPower
        | A::TotalToughness
        | A::GreatestPower
        | A::GreatestToughness
        | A::LeastPower
        | A::LeastToughness
        | A::DistinctPowers => Parts::POWER | Parts::TYPES,
        A::BasicLandTypes
        | A::DistinctSubtypes(_)
        | A::PartySize
        | A::DistinctNames
        | A::DistinctCardTypes
        | A::DistinctPermanentTypes
        | A::GreatestNumberSharingACreatureType
        | A::GreatestNumberSharingACardType
        | A::GreatestNumberSharingAllCardTypes
        | A::GreatestNumberSharingAName => Parts::TYPES,
        A::DistinctColors | A::DistinctColorPairs | A::GreatestNumberSharingAColor => Parts::COLORS,
        A::KeywordsAmong(_) => Parts::ABILITIES,
        A::Count
        | A::TotalManaValue
        | A::GreatestManaValue
        | A::LeastManaValue
        | A::DistinctManaValues
        | A::UnlockedDoors
        | A::TotalCounters(_)
        | A::TotalCountersOfAllKinds
        | A::ManaSymbols(_)
        | A::DistinctManaCosts
        | A::DistinctCounterKinds => Parts::NONE,
    }
}

/// What looking back at the window's events that match `filter` reads
/// (`engine::history`): those of its kind, and what it judges them by.
fn events_reads(filter: &EventFilter, window: Window) -> Parts {
    match window {
        // Rule 500.1: those of the turns before change only as a turn
        // begins, when every kind does (`event_changes`).
        Window::ThisTurn
        | Window::LastTurn
        | Window::YourLastTurn
        | Window::SinceYourLastTurn
        | Window::ThisGame => {
            Parts::events(Kinds::of(filter.kind))
                | union(
                    filter
                        .when
                        .iter()
                        .map(|p| event_predicate_reads(filter.kind, p)),
                )
        }
        // Where they begin or end is told by other events, or by what asks.
        Window::ThisStep
        | Window::ThisResolution
        | Window::ThisProcess
        | Window::ItsControllersLastTurn
        | Window::ThatPlayersLastTurn
        | Window::ThisCombat
        | Window::YourLastCombat
        | Window::SinceYourLastUpkeep => Parts::ANY,
    }
}

/// What judging an event of this kind that happened by `p` reads, beyond the
/// event.
fn event_predicate_reads(kind: EventKind, p: &EventPredicate) -> Parts {
    use EventPredicate as P;
    // Its object as it recorded it, as it is now or as it last existed. One
    // that entered the battlefield is nowhere else (rule 400.7).
    let object = Parts::LAST_KNOWN
        | match kind {
            EventKind::Entered => Parts::BATTLEFIELD,
            // Or as the zone change that made it recorded it.
            _ => Parts::ALL_ZONES | Parts::events(Kinds::of(EventKind::ZoneChange)),
        };
    let judged = |filter: &ObjectFilter| object | filter_reads(filter);
    match p {
        P::Not(inner) => event_predicate_reads(kind, inner),
        P::Object(filter)
        | P::Source(filter)
        | P::ObjectsAtLeast { filter, .. }
        | P::ExploitedCreature(filter)
        | P::BlockedCreature(filter) => judged(filter),
        P::PlayerIs(who) => player_reads(*who),
        // (A game saved before the event said it: as it is now or last was.)
        P::ControlledThen(_) | P::SourceControlledThen(_) => object,
        // Recorded in the event.
        P::Player(_)
        | P::From(_)
        | P::To(_)
        | P::Combat(_)
        | P::AmountAtLeast(_)
        | P::AmountAtMost(_)
        | P::AmountEven
        | P::Counter(_)
        | P::NthCounter(_)
        | P::LastCounter
        | P::NaturalResult(_)
        | P::HighestNaturalResult
        | P::FlipWon(_)
        | P::Room(_)
        | P::Step(_)
        | P::LoyaltyAbility
        | P::TapInCost(_)
        | P::XInCost
        | P::ManaSpentAtLeast(_)
        | P::SacrificedToActivate
        | P::LifePaidToActivate
        | P::FinalChapter
        | P::KeywordAbility(_)
        | P::ExhaustAbility
        | P::IncludingManaAbilities
        | P::ManaAbility
        | P::Excess
        | P::DealtExactly { .. }
        | P::OwnLibrary
        | P::TargetedByAbility(_)
        | P::TargetedByActivatedAbility
        | P::BackupAbility
        | P::TargetIsPlayer
        | P::TargetPlayer(_)
        | P::CountersOnPlayer(_)
        | P::CauseControlledBy(_)
        | P::Bending(_)
        | P::TappedToPay(_)
        | P::TappedAttacking
        | P::ExertedAsItAttacks
        | P::LifePaid
        | P::WhileCrafting(_)
        | P::PreviousController(_)
        | P::CausedBy { .. }
        | P::AlternativeCostPaid(_)
        | P::EnteredFaceDown
        | P::PutBy(_)
        | P::Door(_)
        | P::ExploredLand(_)
        | P::ExtraTurn
        | P::Resolved
        | P::BySacrifice
        | P::BySurveil => Parts::NONE,
        // By the other events, or by more than the object.
        P::TargetsChangedBy(_)
        | P::ManaSpentFrom(_)
        | P::ThisAbility
        | P::TargetedCreatureOf(_)
        | P::AbilitySource(_)
        | P::TargetsOnlyIt
        | P::TappedForCostOf(_)
        | P::AttackedPlayerOrTheirPlaneswalker(_)
        | P::AttackedObject(_)
        | P::BecameBlocked(_)
        | P::BecameBlockedByAtLeast(..)
        | P::ObjectAttackedPlayer(_)
        | P::HadToAttack
        | P::PlayedExiledWithSource
        | P::PlayedBySourcesPermission
        | P::Nth(_)
        | P::FirstGroupThisTurn
        | P::NthAboutObject(_)
        | P::Latest
        | P::Expend(_)
        | P::FirstInDrawStep
        | P::ThisDoor
        | P::Targets { .. }
        | P::AmountEqualsToughness
        | P::ManaValueAtMostSources
        | P::ObjectIsSourceTarget
        | P::CastBefore(_) => Parts::ANY,
    }
}

pub(crate) fn amount_reads(a: &Amount) -> Parts {
    use Amount as A;
    match a {
        // X is the source's (107.3m).
        A::Fixed(_) | A::X => Parts::NONE,
        A::Quantity { of, what } => objects_reads(of) | quantity_reads(what),
        A::Aggregate { over, what } => objects_reads(over) | aggregate_reads(what),
        A::StartingLife | A::DifferentDungeonsCompleted | A::TimesCycledThisGame(_) => {
            Parts::PLAYERS
        }
        A::LifeOf(who)
        | A::TurnsTaken(who)
        | A::HandAsTurnBegan(who)
        | A::SpellsCastThisGame(who)
        | A::StartingDeckSize(who)
        | A::Speed(who)
        | A::RingTempted(who)
        | A::Votes(crate::mechanics::vote::VotesFor::Player(who))
        | A::PlayerCounters(who, _)
        | A::PlayerCountersOfAllKinds(who) => Parts::PLAYERS | player_reads(*who),
        A::UnspentManaOf(who) | A::UnspentManaOfType(who, _) => Parts::MANA | player_reads(*who),
        A::Votes(crate::mechanics::vote::VotesFor::Objects(what)) => objects_reads(what),
        A::Votes(_) => Parts::NONE,
        A::Quotient { of, by, .. } => amount_reads(of) | amount_reads(by),
        A::Product(a, b) | A::Minus(a, b) => amount_reads(a) | amount_reads(b),
        A::Scaled(of, _)
        | A::TwoToThePowerOf(of)
        | A::Half { of, .. }
        | A::Plus(of, _)
        | A::DividedBy { of, .. } => amount_reads(of),
        A::Min(all) => union(all.iter().map(amount_reads)),
        A::IfElse {
            condition,
            then,
            otherwise,
        } => condition_reads(condition) | amount_reads(then) | amount_reads(otherwise),
        A::CountPlayers { players, condition } => {
            Parts::PLAYERS | player_reads(*players) | condition_reads(condition)
        }
        A::GreatestForPlayers { players, amount } => {
            Parts::PLAYERS | player_reads(*players) | amount_reads(amount)
        }
        A::CountEvents { event, window }
        | A::SumEvents { event, window }
        | A::SumExcessDamage { event, window }
        | A::AttackersTotalPower { event, window }
        | A::CountDistinct { event, window, .. }
        | A::DifferentAmounts { event, window }
        | A::GreatestSumOfOne { event, window, .. } => events_reads(event, *window),
        A::EventAmount
        | A::LifePaidAsEntered
        | A::ChosenNumber
        | A::GuessedNumber
        | A::GreatestNotedThisTurn
        | A::CardTypesAmongEvents { .. }
        | A::GreatestDamageBySourceToRecipient { .. }
        | A::ThisAbilityResolutionsThisTurn
        | A::ManaSpentToActivate(_)
        | A::LifePaidToActivate
        | A::LastExcessDamage
        | A::EventExcessDamage
        | A::EventManaSpent(_)
        | A::LastCount
        | A::Called(_)
        | A::ExcessNamed(_)
        | A::Listings
        | A::TargetsChosen
        | A::Devotion(_)
        | A::PreventedThisWay
        | A::DevotionToChosenColor
        | A::WhenCast(_) => Parts::ANY,
    }
}

pub(crate) fn condition_reads(c: &Condition) -> Parts {
    use Condition as C;
    match c {
        // Facts about the source.
        C::Kicked
        | C::KickedWith(_)
        | C::CastFromGraveyard
        | C::CastByItsPermission
        | C::AnchorWordChosen(_)
        | C::ChosenTypeIs(_)
        | C::ChosenColorIs(_)
        | C::ColorChosen
        | C::NumberChosen
        | C::WasCast
        | C::YouCastIt
        | C::CastWhenSorceryCouldnt
        | C::CastFromHand
        | C::CastUsingTeamwork
        | C::AlternativeCostPaid(_)
        | C::GiftPromised
        | C::OffspringPaid(_)
        | C::CostOptionPaid(_)
        | C::AdditionalCostPaid => Parts::NONE,
        C::WhenCast(c) | C::Not(c) => condition_reads(c),
        C::All(all) | C::Any(all) => union(all.iter().map(condition_reads)),
        C::ThisIsIn(zones) => union(zones.iter().map(|z| Parts::of_filter_zone(*z))),
        C::YourTurn
        | C::DuringCombat { .. }
        | C::DuringCombatAfterBlockers
        | C::AfterUpkeep
        | C::BeforeAttackersDeclared
        | C::DuringStep(_)
        | C::DayNight(_) => Parts::TURN,
        C::BeforeCombatDamageStep => Parts::TURN | Parts::HISTORY,
        C::PermissionUnusedThisTurn => Parts::RECORDS,
        C::IsMonarch(who) => Parts::PLAYERS | player_reads(*who),
        C::WasMonarchAsTurnBegan(_) => Parts::ANY,
        C::SamePlayer(a, b) => player_reads(*a) | player_reads(*b),
        C::YouHaveEnduringStory | C::YouHaveCitysBlessing | C::CompletedDungeon(_) => {
            Parts::PLAYERS
        }
        C::AmountAtLeast { amount, .. }
        | C::AmountEquals { amount, .. }
        | C::AmountIsPrime(amount)
        | C::AmountIsOdd(amount) => amount_reads(amount),
        C::XIs(amount) => amount_reads(amount),
        C::Matches { what, filter } => objects_reads(what) | filter_reads(filter),
        C::ForAnyPlayer { players, condition } => {
            player_reads(*players) | condition_reads(condition)
        }
        C::Happened { event, window } => events_reads(event, *window),
        C::WouldResolvingCause { .. }
        | C::ResolvingCyclingAbilityOf(_)
        | C::ResolvingTriggeredAbilityOf(_)
        | C::ResolvingTargets(_)
        | C::SpellOrAbilityMatches { .. }
        | C::YouSacrificedThisWay => Parts::ANY,
    }
}

/// What working out an object's characteristics reads for its own sake:
/// the cards encoded on it (702.99a).
pub(crate) fn object_reads(o: &GameObject) -> Parts {
    if o.encoded.is_empty() {
        Parts::NONE
    } else {
        Parts::EXILE
    }
}

/// What of an object changed between `a` and `b` (the same id in two
/// states). Lists every field, so a new one has to be put somewhere.
pub(crate) fn object_changes(a: &GameObject, b: &GameObject) -> Parts {
    let GameObject {
        id,
        card,
        owner,
        controller,
        base_controller,
        zone,
        tapped,
        damage,
        damage_by_source,
        deathtouch_damage,
        counters,
        counter_timestamps,
        summoning_sick,
        attacking,
        blocking,
        blocked,
        banded_with,
        timestamp,
        kicked,
        kicked_with,
        attached_to_player,
        attached_to,
        abilities_activated_this_turn,
        permission_used_this_turn,
        permanent_types_played_this_turn,
        exiled_with,
        exiled_until_leaves,
        exiled_by_ability_of,
        linked_objects,
        life_paid_on_entry,
        chosen_parity,
        chosen_direction,
        chosen_copy_values,
        noted_mana,
        noted_amount,
        noted_types,
        stored_results,
        cast,
        cast_from_hand,
        cast_from_graveyard,
        played_enters_tapped,
        put_onto_battlefield_tapped,
        put_onto_battlefield_enchanting,
        put_onto_battlefield_with,
        put_onto_battlefield_with_if,
        crafted_with,
        delved,
        exiled_to_escape,
        cast_when_sorcery_couldnt,
        held_as_cast,
        x,
        mana_spent_to_cast,
        mana_spent_snow,
        mana_spent_on_x,
        mana_spent_sources,
        helped_by,
        triggers_fired_this_turn,
        triggers_fired_ever,
        done_once_this_turn,
        ability_resolutions_this_turn,
        zone_entered_turn,
        chosen_modes,
        chosen_modes_this_turn,
        chosen_cards,
        adapts_as_though_no_counters,
        previous_id,
        abilities_activated_ever,
        is_copy,
        being_cycled,
        embalmed,
        kept_targets,
        chosen_creature_type,
        second_chosen_type,
        chosen_color,
        second_chosen_color,
        chosen_name,
        second_chosen_name,
        earlier_chosen_names,
        chosen_secretly_by,
        chosen_anchor,
        words_chosen,
        chosen_card_type,
        chosen_player,
        player_chosen_secretly_by,
        last_targeted,
        protector,
        chosen_number,
        numbers_chosen,
        greatest_noted,
        venture_room,
        remembered,
        crewed_by,
        face_down,
        turned_up_to_play,
        face_down_as,
        flipped,
        plotted_turn,
        original_card,
        melded,
        copiable_as_it_left,
        base_power_as_it_left,
        base_toughness_as_it_left,
        gives_player_abilities,
        emblem_from,
        origin,
        prepared,
        on_adventure,
        hidden_away,
        cast_from_zone,
        cast_by_its_permission,
        cast_by,
        land_played_by,
        spell_it_was,
        entered_from,
        already_attached,
        put_by,
        alternative_cost_paid,
        warped_turn,
        airbent,
        remembered_spell,
        is_remembered_spell,
        foretold_turn,
        was_foretold,
        exiled_by_madness,
        foretell_cost,
        dealt_combat_damage,
        dealt_damage,
        suspected,
        sector,
        noted_card,
        goaded_as_it_left,
        alone_in_combat_as_it_left,
        harnessed,
        renowned,
        monstrous,
        ring_bearer_of,
        tribute_paid,
        bestowed,
        mutating,
        merged,
        solved,
        saddled,
        saddled_by,
        created_by,
        paired,
        class_level,
        unlocked,
        encoded,
        haunting,
        devoured,
        costs_paid,
        enters_attacking,
        transformations,
        attachments_when_left,
        attachment_ids_when_left,
        revealed,
        known_to,
        phased_out,
    } = a;
    let mut out = Parts::NONE;
    let same = *tapped == b.tapped
        && *damage == b.damage
        && *deathtouch_damage == b.deathtouch_damage
        && *damage_by_source == b.damage_by_source
        && *summoning_sick == b.summoning_sick
        && *attacking == b.attacking
        && *blocking == b.blocking
        && *blocked == b.blocked
        && *banded_with == b.banded_with
        && *crewed_by == b.crewed_by
        && *saddled_by == b.saddled_by
        && *saddled == b.saddled;
    if !same {
        out |= Parts::STATUS;
    }
    let same = *abilities_activated_this_turn == b.abilities_activated_this_turn
        && *permission_used_this_turn == b.permission_used_this_turn
        && *permanent_types_played_this_turn == b.permanent_types_played_this_turn
        && *triggers_fired_this_turn == b.triggers_fired_this_turn
        && *triggers_fired_ever == b.triggers_fired_ever
        && *done_once_this_turn == b.done_once_this_turn
        && *ability_resolutions_this_turn == b.ability_resolutions_this_turn
        && *chosen_modes == b.chosen_modes
        && *chosen_modes_this_turn == b.chosen_modes_this_turn
        && *chosen_cards == b.chosen_cards
        && *abilities_activated_ever == b.abilities_activated_ever
        && *dealt_combat_damage == b.dealt_combat_damage
        && *dealt_damage == b.dealt_damage
        && *revealed == b.revealed
        && *known_to == b.known_to;
    if !same {
        out |= Parts::RECORDS;
    }
    let same = *id == b.id
        && *card == b.card
        && *owner == b.owner
        && *controller == b.controller
        && *base_controller == b.base_controller
        && *zone == b.zone
        && *counters == b.counters
        && *counter_timestamps == b.counter_timestamps
        && *timestamp == b.timestamp
        && *kicked == b.kicked
        && *kicked_with == b.kicked_with
        && *attached_to_player == b.attached_to_player
        && *attached_to == b.attached_to
        && *exiled_with == b.exiled_with
        && *exiled_until_leaves == b.exiled_until_leaves
        && *exiled_by_ability_of == b.exiled_by_ability_of
        && *linked_objects == b.linked_objects
        && *life_paid_on_entry == b.life_paid_on_entry
        && *chosen_parity == b.chosen_parity
        && *chosen_direction == b.chosen_direction
        && *chosen_copy_values == b.chosen_copy_values
        && *noted_mana == b.noted_mana
        && *noted_amount == b.noted_amount
        && *noted_types == b.noted_types
        && *stored_results == b.stored_results
        && *cast == b.cast
        && *cast_from_hand == b.cast_from_hand
        && *cast_from_graveyard == b.cast_from_graveyard
        && *played_enters_tapped == b.played_enters_tapped
        && *put_onto_battlefield_tapped == b.put_onto_battlefield_tapped
        && *put_onto_battlefield_enchanting == b.put_onto_battlefield_enchanting
        && *put_onto_battlefield_with == b.put_onto_battlefield_with
        && *put_onto_battlefield_with_if == b.put_onto_battlefield_with_if
        && *crafted_with == b.crafted_with
        && *delved == b.delved
        && *exiled_to_escape == b.exiled_to_escape
        && *cast_when_sorcery_couldnt == b.cast_when_sorcery_couldnt
        && *held_as_cast == b.held_as_cast
        && *x == b.x
        && *mana_spent_to_cast == b.mana_spent_to_cast
        && *mana_spent_snow == b.mana_spent_snow
        && *mana_spent_on_x == b.mana_spent_on_x
        && *mana_spent_sources == b.mana_spent_sources
        && *helped_by == b.helped_by
        && *zone_entered_turn == b.zone_entered_turn
        && *adapts_as_though_no_counters == b.adapts_as_though_no_counters
        && *previous_id == b.previous_id
        && *is_copy == b.is_copy
        && *being_cycled == b.being_cycled
        && *embalmed == b.embalmed
        && *kept_targets == b.kept_targets
        && *chosen_creature_type == b.chosen_creature_type
        && *second_chosen_type == b.second_chosen_type
        && *chosen_color == b.chosen_color
        && *second_chosen_color == b.second_chosen_color
        && *chosen_name == b.chosen_name
        && *second_chosen_name == b.second_chosen_name
        && *earlier_chosen_names == b.earlier_chosen_names
        && *chosen_secretly_by == b.chosen_secretly_by
        && *chosen_anchor == b.chosen_anchor
        && *words_chosen == b.words_chosen
        && *chosen_card_type == b.chosen_card_type
        && *chosen_player == b.chosen_player
        && *player_chosen_secretly_by == b.player_chosen_secretly_by
        && *last_targeted == b.last_targeted
        && *protector == b.protector
        && *chosen_number == b.chosen_number
        && *numbers_chosen == b.numbers_chosen
        && *greatest_noted == b.greatest_noted
        && *venture_room == b.venture_room
        && *remembered == b.remembered
        && *face_down == b.face_down
        && *turned_up_to_play == b.turned_up_to_play
        && *face_down_as == b.face_down_as
        && *flipped == b.flipped
        && *plotted_turn == b.plotted_turn
        && *original_card == b.original_card
        && *melded == b.melded
        && *copiable_as_it_left == b.copiable_as_it_left
        && *base_power_as_it_left == b.base_power_as_it_left
        && *base_toughness_as_it_left == b.base_toughness_as_it_left
        && *gives_player_abilities == b.gives_player_abilities
        && *emblem_from == b.emblem_from
        && *origin == b.origin
        && *prepared == b.prepared
        && *on_adventure == b.on_adventure
        && *hidden_away == b.hidden_away
        && *cast_from_zone == b.cast_from_zone
        && *cast_by_its_permission == b.cast_by_its_permission
        && *cast_by == b.cast_by
        && *land_played_by == b.land_played_by
        && *spell_it_was == b.spell_it_was
        && *entered_from == b.entered_from
        && *already_attached == b.already_attached
        && *put_by == b.put_by
        && *alternative_cost_paid == b.alternative_cost_paid
        && *warped_turn == b.warped_turn
        && *airbent == b.airbent
        && *remembered_spell == b.remembered_spell
        && *is_remembered_spell == b.is_remembered_spell
        && *foretold_turn == b.foretold_turn
        && *was_foretold == b.was_foretold
        && *exiled_by_madness == b.exiled_by_madness
        && *foretell_cost == b.foretell_cost
        && *suspected == b.suspected
        && *sector == b.sector
        && *noted_card == b.noted_card
        && *goaded_as_it_left == b.goaded_as_it_left
        && *alone_in_combat_as_it_left == b.alone_in_combat_as_it_left
        && *harnessed == b.harnessed
        && *renowned == b.renowned
        && *monstrous == b.monstrous
        && *ring_bearer_of == b.ring_bearer_of
        && *tribute_paid == b.tribute_paid
        && *bestowed == b.bestowed
        && *mutating == b.mutating
        && *merged == b.merged
        && *solved == b.solved
        && *created_by == b.created_by
        && *paired == b.paired
        && *class_level == b.class_level
        && *unlocked == b.unlocked
        && *encoded == b.encoded
        && *haunting == b.haunting
        && *devoured == b.devoured
        && *costs_paid == b.costs_paid
        && *enters_attacking == b.enters_attacking
        && *transformations == b.transformations
        && *attachments_when_left == b.attachments_when_left
        && *attachment_ids_when_left == b.attachment_ids_when_left
        && *phased_out == b.phased_out;
    if !same {
        out |= Parts::of_zone(*zone) | Parts::of_zone(b.zone);
    }
    out
}

/// What of a player changed between `a` and `b`.
fn player_changes(a: &Player, b: &Player) -> Parts {
    let Player {
        id,
        name,
        life,
        counters,
        mana_pool,
        library,
        hand,
        graveyard,
        drew_from_empty_library,
        mulligans_taken,
        kept_hand,
        status,
        sideboard,
        companion,
        cycled_this_game,
        skip_next,
        turns_to_skip,
        combat_phases_to_skip,
        combat_phases_to_skip_this_turn,
        resolved_spell_names,
        enduring_story,
        citys_blessing,
        turns_taken,
        hand_as_turn_began,
        spells_cast_this_game,
        speed,
        ring_tempted,
        completed_dungeons,
        starting_deck_size,
    } = a;
    let mut out = Parts::NONE;
    if *library != b.library {
        out |= Parts::LIBRARY;
    }
    if *hand != b.hand {
        out |= Parts::HAND;
    }
    if *graveyard != b.graveyard {
        out |= Parts::GRAVEYARD;
    }
    if *mana_pool != b.mana_pool {
        out |= Parts::MANA;
    }
    let same = *id == b.id
        && *name == b.name
        && *life == b.life
        && *counters == b.counters
        && *drew_from_empty_library == b.drew_from_empty_library
        && *mulligans_taken == b.mulligans_taken
        && *kept_hand == b.kept_hand
        && *status == b.status
        && *sideboard == b.sideboard
        && *companion == b.companion
        && *cycled_this_game == b.cycled_this_game
        && *skip_next == b.skip_next
        && *turns_to_skip == b.turns_to_skip
        && *combat_phases_to_skip == b.combat_phases_to_skip
        && *combat_phases_to_skip_this_turn == b.combat_phases_to_skip_this_turn
        && *resolved_spell_names == b.resolved_spell_names
        && *enduring_story == b.enduring_story
        && *citys_blessing == b.citys_blessing
        && *turns_taken == b.turns_taken
        && *hand_as_turn_began == b.hand_as_turn_began
        && *spells_cast_this_game == b.spells_cast_this_game
        && *speed == b.speed
        && *ring_tempted == b.ring_tempted
        && *completed_dungeons == b.completed_dungeons
        && *starting_deck_size == b.starting_deck_size;
    if !same {
        out |= Parts::PLAYERS;
    }
    out
}

/// The kinds of the events that are in only one of the records of events.
fn event_changes(a: &History, b: &History) -> Parts {
    let History {
        this_turn,
        last_turn,
        last_turn_of,
        since_turn_of,
        group,
        group_start,
        earlier_turns,
        last_combat_of,
    } = a;
    // As a turn begins, the last one's events are looked for elsewhere.
    if *last_turn != b.last_turn
        || *last_turn_of != b.last_turn_of
        || *since_turn_of != b.since_turn_of
        || *earlier_turns != b.earlier_turns
        || *last_combat_of != b.last_combat_of
    {
        return Parts::HISTORY;
    }
    let events = this_turn.kinds_apart(&b.this_turn);
    if events == Kinds::NONE && *group == b.group && *group_start == b.group_start {
        return Parts::NONE;
    }
    Parts {
        events,
        ..Parts::HISTORY
    }
}

/// Which of the parts in `wanted` differ between `a` and `b`, the objects
/// themselves (`object_changes`) and the resolved effects that apply in the
/// layers aside. Lists every field, so a new one has to be put somewhere.
pub(crate) fn state_changes(a: &GameState, b: &GameState, wanted: Parts) -> Parts {
    let GameState {
        status,
        starting_life,
        players,
        // Compared one by one (`object_changes`).
        objects: _,
        battlefield,
        exile,
        stack,
        day_night,
        monarch,
        initiative,
        turn,
        priority,
        consecutive_passes,
        pending,
        // Written from `pending` and the rest of the state.
        paused_resolution: _,
        pending_triggers,
        held_triggers,
        continuous_effects,
        delayed_triggers,
        special_actions,
        play_permissions,
        command,
        entering,
        entering_with,
        last_known,
        left_stack,
        resolving_ability,
        last_known_off_battlefield,
        history,
        until_returns,
        exiled_until,
        next_spell_effects,
        simultaneous_entries,
        entering_attacking,
        searching,
        mulligan,
        next_object_id,
        next_timestamp,
        rng,
        // Output for the client.
        replacement_choices: _,
        replacement_order: _,
        resolving,
        casting_targets,
        paid_for,
        playing_by,
        // These only steer `apply` while it runs.
        crafting: _,
        sacrificing: _,
        surveilling: _,
        shield_divisions,
        // The question is `pending`.
        under_way: _,
        asked_by: _,
        asking: _,
        arrivals,
        static_preventions,
        static_prevented: _,
        prevented_at_once: _,
        before_departures: _,
        // Only a record.
        log: _,
        // Checked by the caller: the same game's definitions.
        card_table: _,
        missing_cards: _,
    } = a;
    let mut out = Parts::NONE;
    let mut differ = |part: Parts, same: &dyn Fn() -> bool| {
        if wanted.meets(part) && !out.meets(part) && !same() {
            out |= part;
        }
    };
    differ(Parts::PLAYERS, &|| {
        *status == b.status
            && *starting_life == b.starting_life
            && *monarch == b.monarch
            && *initiative == b.initiative
            && players.len() == b.players.len()
    });
    differ(Parts::BATTLEFIELD, &|| *battlefield == b.battlefield);
    differ(Parts::EXILE, &|| *exile == b.exile);
    differ(Parts::STACK, &|| *stack == b.stack);
    differ(Parts::COMMAND, &|| *command == b.command);
    differ(Parts::TURN, &|| {
        *turn == b.turn && *day_night == b.day_night
    });
    differ(Parts::OTHER, &|| {
        *next_object_id == b.next_object_id
            && *next_timestamp == b.next_timestamp
            && *consecutive_passes == b.consecutive_passes
            && *priority == b.priority
            && *rng == b.rng
            && *pending == b.pending
            && *pending_triggers == b.pending_triggers
            && *held_triggers == b.held_triggers
            && *continuous_effects == b.continuous_effects
            && *delayed_triggers == b.delayed_triggers
            && *special_actions == b.special_actions
            && *play_permissions == b.play_permissions
            && *entering == b.entering
            && *entering_with == b.entering_with
            && *until_returns == b.until_returns
            && *exiled_until == b.exiled_until
            && *next_spell_effects == b.next_spell_effects
            && *simultaneous_entries == b.simultaneous_entries
            && *entering_attacking == b.entering_attacking
            && *searching == b.searching
            && *mulligan == b.mulligan
            && *resolving == b.resolving
            && *casting_targets == b.casting_targets
            && *paid_for == b.paid_for
            && *playing_by == b.playing_by
            && *shield_divisions == b.shield_divisions
            && *arrivals == b.arrivals
            && *static_preventions == b.static_preventions
    });
    differ(Parts::LAST_KNOWN, &|| {
        *left_stack == b.left_stack
            && *resolving_ability == b.resolving_ability
            && *last_known == b.last_known
            && *last_known_off_battlefield == b.last_known_off_battlefield
    });
    if wanted.meets(Parts::HISTORY) {
        out |= event_changes(history, &b.history);
    }
    let of_players = Parts::PLAYERS | Parts::MANA | Parts::HAND | Parts::LIBRARY | Parts::GRAVEYARD;
    if wanted.meets(of_players) {
        out |= union(
            players
                .iter()
                .zip(&b.players)
                .map(|(a, b)| player_changes(a, b)),
        );
    }
    out
}
