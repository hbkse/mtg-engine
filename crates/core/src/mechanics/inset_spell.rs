//! Cards with a spell printed in an inset frame: adventurer cards (rule
//! 716, the inset spell is an Adventure) and omen cards (rule 721, an
//! Omen). Both are cast the same way; only what happens as the spell
//! resolves differs (`mechanics::adventure`, `mechanics::omen`). Which kind
//! a card is comes from the inset spell's spell type (205.3k: Adventure or
//! Omen).
//!
//! Rules implemented here:
//! - 716.2 / 721.2: the inset spell is a set of alternative characteristics
//!   kept on the card (`CardDefinition::inset_spell`); 716.2b / 721.2b: part
//!   of the copiable values, so a copy of the card has them too; 716.2c /
//!   721.2c: it's still one card (same oracle id).
//! - 716.3 / 721.3: as a player casts the card, they choose whether to cast
//!   it normally or as its inset spell (`GameAction::CastSpell::adventure`).
//! - 716.3a / 721.3a / 601.3e: cast as its inset spell, only the
//!   alternative characteristics are evaluated to see if it can be cast:
//!   the card takes them as the casting is proposed (`begin_casting`,
//!   before anything is checked), so timing, permissions, restrictions,
//!   costs and targets all see them, with the continuous effects that would
//!   apply to it.
//! - 716.3b / 721.3b: on the stack it has only the inset spell's
//!   characteristics (it keeps them as it moves there,
//!   `zones::move_object`); the card it really is is kept in
//!   `original_card`, which it is again in any other zone (716.4 / 721.4).
//! - 716.3c / 721.3c: a copy of it copies those characteristics, so it's an
//!   Adventure or an Omen too (`CardDefinition::is_adventure`, `is_omen`); a
//!   copy ceases to exist as it leaves the stack (707.10a).
//! - 716.5 / 721.5: a player choosing a card name may choose the inset
//!   spell's name (`registry::card_name`).

use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::ObjectId;
use crate::state::GameState;
use std::sync::Arc;

/// Rule 205.3k: the spell type of an adventurer card's inset spell.
const ADVENTURE: &str = "Adventure";
/// Rule 205.3k: the spell type of an omen card's inset spell.
const OMEN: &str = "Omen";

impl CardDefinition {
    /// Rules 716.3b-c: these are an Adventure's characteristics: the spell
    /// (or a copy of it) was cast as an Adventure.
    pub fn is_adventure(&self) -> bool {
        self.is_inset_spell && self.subtypes.iter().any(|t| t == ADVENTURE)
    }

    /// Rules 721.3b-c: these are an Omen's characteristics: the spell (or a
    /// copy of it) was cast as an Omen.
    pub fn is_omen(&self) -> bool {
        self.is_inset_spell && self.subtypes.iter().any(|t| t == OMEN)
    }

    /// Rule 716.2a: the card "has an Adventure" (it may not be using it).
    pub fn has_adventure(&self) -> bool {
        self.inset_spell
            .as_deref()
            .is_some_and(|s| s.subtypes.iter().any(|t| t == ADVENTURE))
    }

    /// Rule 721.2a: the card "has an Omen" (it may not be using it).
    pub fn has_omen(&self) -> bool {
        self.inset_spell
            .as_deref()
            .is_some_and(|s| s.subtypes.iter().any(|t| t == OMEN))
    }

    /// Rules 716.2 / 721.2: the inset spell, its oracle id the card's (it's
    /// the same card, 716.2c / 721.2c) and marked as an inset spell.
    pub(crate) fn with_inset_spell(mut self, mut spell: CardDefinition) -> Self {
        spell.oracle_id = self.oracle_id.clone();
        spell.is_inset_spell = true;
        self.inset_spell = Some(Box::new(spell));
        self
    }
}

/// The card's two sets of characteristics while it's being cast as its
/// inset spell: the inset spell's, and the card's own.
pub(crate) struct InsetFaces {
    spell: Arc<CardDefinition>,
    card: Arc<CardDefinition>,
}

/// Rules 716.3 / 716.3a / 721.3 / 721.3a / 601.3e: `card` is being cast as
/// its inset spell (an Adventure or an Omen); from the proposal on (601.2a)
/// it has only those characteristics, so everything that decides whether
/// and how it can be cast sees them. Fails if it has no inset spell.
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
) -> Result<InsetFaces, InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    // A face-down spell or permanent (708.2) has no inset spell; a card
    // exiled face down (406.3a) that may be cast is cast as either (716.3).
    let Some(spell) = own
        .inset_spell
        .as_deref()
        .filter(|_| obj.face_down_as.is_none())
    else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-inset-spell",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    };
    let mut spell = spell.clone();
    spell.printing = own.printing.clone();
    let faces = InsetFaces {
        spell: Arc::new(spell),
        card: own,
    };
    if let Some(o) = s.object_mut(card) {
        o.card = faces.spell.clone();
        o.original_card = Some(faces.card.clone());
    }
    Ok(faces)
}

/// Rules 716.3b / 721.3b: the spell on the stack has only the inset
/// spell's characteristics (it moved there with them,
/// `zones::move_object`); the card keeps its own for when it leaves (716.4
/// / 721.4).
pub(crate) fn on_stack(s: &mut GameState, faces: &InsetFaces) {
    let kind = if faces.spell.is_omen() {
        OMEN
    } else {
        ADVENTURE
    };
    s.log(msg!(
        "log-cast-as-inset",
        spell = Arg::name(faces.spell.name.clone()),
        kind = Arg::subtype(kind),
        card = Arg::name(faces.card.name.clone())
    ));
}
