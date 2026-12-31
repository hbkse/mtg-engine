//! What a card in hand or an ability would take at the least, told without
//! trying it: for a client that looks at every action of position after
//! position, to pass over what can't be done yet without asking everything
//! about it. It answers for ordinary cards and says [`Least::Unknown`]
//! for any whose cost, timing or permission to be cast something else could
//! have a say in; each kind of ability is one or the other by name, so a new
//! kind is unknown until it's added here.

use crate::ability::{Ability, ActivatedAbility, Activator, Cost, Keyword, StaticAbility};
use crate::card::{CardDefinition, CardType};
use crate::engine::casting::sorcery_timing_ok;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaPool};
use crate::state::GameState;
use crate::target::FilterZone;
use crate::zone::Zone;

/// The least an action takes, whatever is chosen for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Least {
    /// It can't be told without trying.
    Unknown,
    /// At least this much mana, of any type.
    Mana(u32),
    /// It can't be done now at any price.
    Never,
}

impl Least {
    /// The lesser of two: what doing either takes.
    fn or(self, other: Least) -> Least {
        match (self, other) {
            (Least::Unknown, _) | (_, Least::Unknown) => Least::Unknown,
            (Least::Never, least) | (least, Least::Never) => least,
            (Least::Mana(a), Least::Mana(b)) => Least::Mana(a.min(b)),
        }
    }

    /// Whether it can't be done with `mana` mana (`None`: any amount).
    pub fn is_beyond(self, mana: Option<u32>) -> bool {
        match self {
            Least::Unknown => false,
            Least::Never => true,
            Least::Mana(least) => mana.is_some_and(|mana| mana < least),
        }
    }
}

/// What `player`, who has priority, could do now, at the least.
pub struct Reach<'a> {
    state: &'a GameState,
    player: PlayerId,
    /// Nothing in effect could let a card be cast from elsewhere, at another
    /// time or for less, or an ability be activated so.
    ordinary: bool,
    sorcery_timing: bool,
}

impl<'a> Reach<'a> {
    pub fn new(state: &'a GameState, player: PlayerId) -> Reach<'a> {
        let _layers = state.layer_session();
        let ordinary = state.pending.is_none()
            && state.priority == Some(player)
            && state.play_permissions.is_empty()
            && state.next_spell_effects.is_empty()
            && state
                .static_sources()
                .all(|source| state.active_statics(source).iter().all(helps_no_cost));
        Reach {
            state,
            player,
            ordinary,
            sorcery_timing: sorcery_timing_ok(state, player),
        }
    }

    /// Casting the card, in any way it may be cast, or taking a special
    /// action with it from the hand (plotting or foretelling it).
    pub fn casting(&self, card: ObjectId) -> Least {
        let Some(object) = self.state.object(card).filter(|_| self.ordinary) else {
            return Least::Unknown;
        };
        let elsewhere = match object.zone {
            Zone::Hand(player) if player == self.player => false,
            Zone::Hand(_) | Zone::Graveyard(_) | Zone::Library(_) => true,
            _ => return Least::Unknown,
        };
        let card_now = object.copiable_values();
        // Nothing is known of it to cast.
        if card_now.unknown && !object.face_down {
            return Least::Never;
        }
        if object.face_down
            || crate::mechanics::offered(self.state, card).is_some()
            || !one_way_to_cast(&card_now)
        {
            return Least::Unknown;
        }
        // Rule 601.3: from elsewhere than the hand only if something says
        // so, and nothing does. Rule 305.9: a land isn't cast.
        if elsewhere || card_now.is_land() {
            // Rule 113.6b: what an effect gave a card there may say so.
            let given = self.state.ability_list(card);
            return match given.iter().all(says_nothing_of_casting) {
                true => Least::Never,
                false => Least::Unknown,
            };
        }
        if !self
            .state
            .ability_list(card)
            .iter()
            .all(says_nothing_of_casting)
        {
            return Least::Unknown;
        }
        // Rules 117.1a / 304.1 / 702.8a.
        let flash = Ability::Keyword(Keyword::Flash);
        let any_time = card_now.has_type(CardType::Instant)
            || card_now.has_printed_keyword(Keyword::Flash)
            || self.state.ability_list(card).contains(&flash);
        if !any_time && !self.sorcery_timing {
            return Least::Never;
        }
        card_now.mana_cost.as_ref().map_or(Least::Unknown, mana)
    }

    /// Activating any of the object's abilities but its mana abilities.
    pub fn activating(&self, object: ObjectId) -> Least {
        if !self.ordinary {
            return Least::Unknown;
        }
        let in_hand = self
            .state
            .object(object)
            .is_some_and(|o| o.zone == Zone::Hand(self.player));
        self.state
            .ability_list(object)
            .iter()
            .map(|ability| match ability {
                Ability::Activated(ability) => self.activating_this(object, ability),
                // Rule 702.6a: only as a sorcery.
                Ability::Equip(_) if !self.sorcery_timing => Least::Never,
                Ability::Equip(cost) => mana(cost),
                // Rule 702.29a: only from the hand.
                Ability::Cycling { cost, .. } if in_hand => mana(cost),
                Ability::Cycling { .. } => Least::Never,
                ability if says_nothing_of_casting(ability) => Least::Never,
                _ => Least::Unknown,
            })
            .fold(Least::Never, Least::or)
    }

    fn activating_this(&self, object: ObjectId, ability: &ActivatedAbility) -> Least {
        if ability.mana_ability {
            return Least::Never;
        }
        let ordinary = ability.activator == Activator::default()
            && ability.costs_less.is_none()
            && ability.costs_less_mana.is_none()
            && !(ability.power_up || ability.exhaust || ability.level_up || ability.cycling);
        if !ordinary {
            return Least::Unknown;
        }
        // Rules 602.5d / 606.3: a loyalty ability's timing may be loosened
        // by the planeswalker's own.
        let loyalty = ability
            .costs
            .iter()
            .any(|cost| matches!(cost, Cost::Loyalty(_) | Cost::LoyaltyMinusX));
        if ability.sorcery_speed && !loyalty && !self.sorcery_timing {
            return Least::Never;
        }
        // Rule 107.5: a tapped permanent can't be tapped for a cost.
        let tapped = self.state.object(object).is_some_and(|o| o.tapped);
        let mut least = Least::Mana(0);
        for cost in &ability.costs {
            match cost {
                Cost::Tap if tapped => return Least::Never,
                Cost::Mana(cost) => match (least, mana(cost)) {
                    (Least::Mana(a), Least::Mana(b)) => least = Least::Mana(a + b),
                    (_, other) => return other,
                },
                _ => {}
            }
        }
        least
    }
}

/// The fewest mana that pay a cost, X being 0; unknown when a symbol may be
/// paid with life (rule 107.4f).
fn mana(cost: &ManaCost) -> Least {
    if cost.life_symbols(&[]).is_empty() {
        Least::Mana(ManaPool::fewest_to_pay(cost, 0))
    } else {
        Least::Unknown
    }
}

/// Whether the card has only the one spell it could be cast as.
fn one_way_to_cast(card: &CardDefinition) -> bool {
    card.prepare_spell.is_none()
        && card.inset_spell.is_none()
        && card.double_faced.is_none()
        && card.split.is_none()
        && card.prototype.is_none()
        && card.abilities.iter().all(says_nothing_of_casting)
}

/// Whether an ability of a card has no say in where it may be cast from,
/// when, or for how little mana (rules 113.6e-f), and offers no special
/// action. (What only adds to the cost, or forbids casting it, is fine: it
/// only takes more.)
fn says_nothing_of_casting(ability: &Ability) -> bool {
    match ability {
        Ability::Keyword(keyword) => matches!(
            keyword,
            Keyword::Banding
                | Keyword::Changeling
                | Keyword::Deathtouch
                | Keyword::Decayed
                | Keyword::Defender
                | Keyword::Devoid
                | Keyword::DoubleStrike
                | Keyword::Fear
                | Keyword::FirstStrike
                | Keyword::Flash
                | Keyword::Flying
                | Keyword::Forestwalk
                | Keyword::Haste
                | Keyword::Hexproof
                | Keyword::Horsemanship
                | Keyword::Indestructible
                | Keyword::Infect
                | Keyword::Intimidate
                | Keyword::Islandwalk
                | Keyword::Lifelink
                | Keyword::Menace
                | Keyword::Mountainwalk
                | Keyword::Plainswalk
                | Keyword::Reach
                | Keyword::Shadow
                | Keyword::Shroud
                | Keyword::SplitSecond
                | Keyword::Swampwalk
                | Keyword::Trample
                | Keyword::Vigilance
                | Keyword::Wither
        ),
        // (`Reach::activating` judges those that are activated.)
        Ability::Activated(_)
        | Ability::Equip(_)
        | Ability::Cycling { .. }
        | Ability::Triggered(_)
        | Ability::Spell(_)
        | Ability::Enchant(_)
        | Ability::EnchantPlayer(_)
        | Ability::AdditionalCost(_)
        | Ability::Kicker(_)
        | Ability::KickerCost(_)
        | Ability::HexproofFrom(_)
        | Ability::ProtectionFrom(_)
        | Ability::CastOnly(_)
        | Ability::Toxic(_)
        | Ability::Landwalk(_) => true,
        Ability::Static(ability) => helps_no_cost(ability),
        _ => false,
    }
}

/// Whether a static ability in effect lets no spell be cast nor ability be
/// activated that otherwise couldn't be, or for less mana.
fn helps_no_cost(ability: &StaticAbility) -> bool {
    match ability {
        StaticAbility::Conditional { ability, .. } | StaticAbility::ForPlayers { ability, .. } => {
            helps_no_cost(ability)
        }
        // What it gives a permanent is among the permanent's own.
        StaticAbility::GrantAbility { filter, .. } => filter.zone == FilterZone::Battlefield,
        StaticAbility::EntersTapped { .. }
        | StaticAbility::EntersWithCounters { .. }
        | StaticAbility::EntersWithCountersOfKinds { .. }
        | StaticAbility::ModifyPowerToughness { .. }
        | StaticAbility::CharacteristicPowerToughness { .. }
        | StaticAbility::Restriction { .. }
        | StaticAbility::Replace { .. }
        | StaticAbility::Prevent { .. }
        | StaticAbility::CostToAttack { .. }
        | StaticAbility::CostToBlock { .. }
        | StaticAbility::CantCast { .. }
        | StaticAbility::CantPlayLands { .. }
        | StaticAbility::CastOnlyAsSorcery
        | StaticAbility::TargetingThisCostsLife { .. }
        | StaticAbility::TargetingThisCostsMore { .. }
        | StaticAbility::CantBeCopied
        | StaticAbility::AdditionalLand
        | StaticAbility::CostIncrease { .. }
        | StaticAbility::CostIncreaseMana { .. }
        | StaticAbility::CantBeTargeted { .. }
        | StaticAbility::CantBeEnchanted { .. }
        | StaticAbility::NoMaximumHandSize
        | StaticAbility::AttackAsThoughHaste { .. }
        | StaticAbility::AttackAsThoughNoDefender { .. }
        | StaticAbility::AssignCombatDamageByToughness { .. }
        | StaticAbility::Cant(_)
        | StaticAbility::DamageCantBePrevented { .. }
        | StaticAbility::LegendRuleDoesntApply { .. } => true,
        _ => false,
    }
}
