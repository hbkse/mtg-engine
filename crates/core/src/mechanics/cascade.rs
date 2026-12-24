//! Cascade (rule 702.85): a triggered ability of a spell, built from "when
//! you cast this spell" (it functions only on the stack, 113.6k), exiling
//! from the top of the library (`Effect::ExileFromTopUntil`), casting the
//! hit during the resolution (`Effect::CastIfAble`, 608.2g) and putting the
//! rest on the bottom in a random order; nothing in the engine knows about
//! it. Rule 702.85b: between the exiling and the cast, the controller takes
//! the actions effects allow "as you cascade" (`Effect::AsYouCascade`, from
//! `StaticAbility::AsYouCascade`). Rule 702.85c: each instance triggers
//! separately. "[Spells] you cast
//! have cascade" grants it as the spell is cast
//! (`StaticAbility::SpellsYouCastHave`, rule 610.5), in time to trigger.
//! "A spell with cascade" is `KeywordAbility::Cascade`.

use crate::ability::{Ability, Trigger};
use crate::card::CardType;
use crate::effect::{Amount, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef, Quantity};
use crate::target::{FilterZone, ObjectFilter};

impl Ability {
    /// Cascade (rule 702.85a): "When you cast this spell, exile cards from
    /// the top of your library until you exile a nonland card whose mana
    /// value is less than this spell's mana value. You may cast that card
    /// without paying its mana cost if the resulting spell's mana value is
    /// less than this spell's mana value. Then put all cards exiled this way
    /// that weren't cast on the bottom of your library in a random order."
    /// This spell's mana value is as it is on the stack (X included,
    /// 202.3e), or as it last existed there (608.2h).
    pub fn cascade() -> Ability {
        let costs_less = || {
            ObjectFilter::in_zone(FilterZone::Any)
                .not_type(CardType::Land)
                .max_mana_value_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaValue,
                    }),
                    -1,
                ))
        };
        let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
        Self::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(costs_less()),
                with_source: false,
                }.named("exiled"),
                Effect::AsYouCascade,
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(exiled().any_of(vec![costs_less()])),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)")
    }
}

/// `KeywordAbility::Cascade`: whether the ability is cascade, whatever its
/// text says: the one ability that lets effects act "as you cascade"
/// (rule 702.85b).
pub(crate) fn is_cascade(ability: &Ability) -> bool {
    matches!(ability, Ability::Triggered(t)
        if matches!(&t.effect, Effect::Sequence(steps) if steps.contains(&Effect::AsYouCascade)))
}
