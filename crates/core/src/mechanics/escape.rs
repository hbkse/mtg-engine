//! Escape (rule 702.138): "Escape—[cost]" means "You may cast this card
//! from your graveyard by paying [cost] rather than paying its mana cost"
//! (702.138a). An escape cost is a mana cost and "exile [N] other cards
//! from your graveyard".
//!
//! - The keyword is `Ability::Escape { cost, additional }`: `cost` the mana
//!   part (`KeywordCost`, so a granted escape whose cost "is equal to the
//!   card's mana cost" is `KeywordCost::ItsManaCost`, 613.1f), `additional`
//!   the rest, paid only with it (`Cost::exile_cards` of other cards in its
//!   owner's graveyard, or `Cost::ExileAnyNumber` of them: "other" is the
//!   card being cast, 601.2a).
//! - Casting it: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]) with `AlternativeCost::Escape`, from its owner's
//!   graveyard only; its cost replaces the mana cost (118.9a, extension
//!   point `mechanics::alternative_cost`, [`cost`]). Any card may escape,
//!   whatever its type (a land can't be cast, 305.9), and unlike flashback
//!   an escaped instant or sorcery isn't exiled as it resolves.
//! - "Escaped" (702.138b): the spell, and the permanent it becomes (400.7d),
//!   remember the alternative cost paid, read as
//!   `Condition::AlternativeCostPaid(AlternativeCost::Escape)`
//!   ([`Condition::escaped`]).
//! - "[This] escapes with [counters]" (702.138c) is an "enters with
//!   counters" replacement conditioned on having escaped
//!   ([`Ability::escapes_with_counters`]); "escapes with [ability]"
//!   (702.138d) is that ability while it escaped
//!   ([`Ability::escapes_with_ability`]); "when it enters this way" is a
//!   trigger with that condition (603.11).

use crate::ability::{Ability, Cost, KeywordCost, StaticAbility};
use crate::action::{AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, Condition};
use crate::error::InvalidAction;
use crate::ids::PlayerId;
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::{CounterKind, GameObject};
use crate::state::GameState;
use crate::target::{ObjectFilter, Together};

/// "Exile [n] other cards from your graveyard" (rule 702.138a).
fn exile_others(n: u32) -> Cost {
    Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own().other(), n)
}

impl Ability {
    /// "Escape—[cost], Exile [n] other cards from your graveyard" (rule
    /// 702.138a).
    pub fn escape(cost: &str, exile: u32) -> Ability {
        Ability::Escape {
            cost: KeywordCost::Mana(ManaCost::parse(cost).expect("bad escape cost")),
            additional: vec![exile_others(exile)],
        }
    }

    /// "Escape—[cost], Exile any number of other cards from your graveyard
    /// [with ...]" (rule 702.138a): any number of them, none included,
    /// meeting `together` as a whole ("with four or more card types among
    /// them": `Together::CardTypesAtLeast`).
    pub fn escape_exiling_any_number(cost: &str, together: Vec<Together>) -> Ability {
        Ability::Escape {
            cost: KeywordCost::Mana(ManaCost::parse(cost).expect("bad escape cost")),
            additional: vec![Cost::ExileAnyNumber {
                filter: ObjectFilter::card_in_graveyard().you_own().other(),
                together,
            }],
        }
    }

    /// "[Cards] have escape. The escape cost is equal to the card's mana
    /// cost plus exile [n] other cards from your graveyard" (rules
    /// 702.138a, 613.1f: a granted escape; 118.6: a card with no mana cost
    /// can't be cast this way).
    pub fn escape_equal_to_mana_cost(exile: u32) -> Ability {
        Ability::Escape {
            cost: KeywordCost::ItsManaCost,
            additional: vec![exile_others(exile)],
        }
    }

    /// "[This permanent] escapes with [n] [kind] counters on it" (rule
    /// 702.138c): "If this permanent escaped, it enters with [those
    /// counters]" (614.1c).
    pub fn escapes_with_counters(counter: CounterKind, n: u32) -> Ability {
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter,
            count: Amount::Fixed(n.min(i32::MAX as u32) as i32),
            condition: Some(Condition::escaped()),
        })
    }
}

impl Ability {
    /// "[This permanent] escapes with [ability]" (rule 702.138d): "If this
    /// permanent escaped, it has [ability]."
    pub fn escapes_with_ability(ability: Ability) -> Ability {
        Ability::as_long_as(
            Condition::escaped(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    }
}

impl Condition {
    /// "If it escaped" (rule 702.138b): the spell, or the spell the
    /// permanent was, was cast from a graveyard with an escape ability.
    pub fn escaped() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Escape)
    }
}

/// Rule 702.138a: escape lets the card be cast from its owner's graveyard,
/// and only from there.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Escape) {
        return Ok(None);
    }
    if !s.in_graveyard_to_play_from(player, card.zone) {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    // Rule 305.9: a land card can't be cast.
    if card.card.has_type(CardType::Land)
        || !s
            .ability_list(card.id)
            .iter()
            .any(|a| matches!(a, Ability::Escape { .. }))
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-escape",
                card = crate::i18n::Arg::name(&card.card.name)
            ),
        });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rule 702.138a: the escape cost replaces the mana cost (118.9a), with
/// its part that isn't mana; escape may have been granted (613.1f), so
/// `abilities` are the card's current abilities (its own first). With
/// several escape abilities, the caster announces which one
/// (`Payment::alternative_instance`, 118.9a / 601.2b).
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let (cost, additional) = abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Escape { cost, additional } => Some((cost, additional)),
            _ => None,
        })
        .nth(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-escape", card = crate::i18n::Arg::name(&def.name)),
        })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    let mana = cost
        .for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    Ok((mana, additional.clone()))
}
