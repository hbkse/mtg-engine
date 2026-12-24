//! Cipher (rule 702.99): two abilities. A spell ability, "If this spell
//! is represented by a card, you may exile this card encoded on a
//! creature you control", and a static ability that functions while the
//! card is in exile: "For as long as this card is encoded on that
//! creature, that creature has 'Whenever this creature deals combat
//! damage to a player, you may copy the encoded card and you may cast the
//! copy without paying its mana cost'" (702.99a).
//!
//! How it's built:
//! - `CardDefinition::cipher()` marks the spell with `Keyword::Cipher`.
//! - The spell ability is an instruction the spell follows last as it
//!   resolves (608.2c; `instructions_after`, through the extension point
//!   `mechanics::spell_resolution_instructions`): its controller chooses
//!   up to one creature they control (the creature isn't a target; the
//!   choice is made on resolution), then `Effect::Encode` exiles the card
//!   encoded on it. A copy of the spell isn't represented by a card, so it
//!   has no such choice (and `Effect::Encode` ignores one). The card goes
//!   straight from the stack to exile; a spell that doesn't resolve is
//!   never encoded.
//! - The encoding is recorded on the permanent (`GameObject::encoded`,
//!   702.99b); it lasts while that object stays on the battlefield (a new
//!   object has none, 400.7) and the card stays in exile, whoever controls
//!   the permanent and whether or not it's still a creature (702.99c).
//! - The static ability gives the permanent the trigger in layer 6
//!   (613.1f) with the exiled card's timestamp (`encoded_trigger`, applied
//!   by `layers`), so an effect removing its abilities later removes it
//!   too. Its controller copies the encoded card and may cast the copy
//!   without paying its mana cost while it resolves (707.12,
//!   `Effect::CastCopyOf`).

use crate::ability::{Ability, Keyword, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects, PlayerRef};
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::state::GameState;
use crate::target::{ObjectFilter, Predicate};
use crate::zone::Zone;

/// Cipher's trigger's oracle text (rule 702.99a).
pub const TRIGGER_TEXT: &str = "Whenever this creature deals combat damage to a player, you may copy the encoded card and you may cast the copy without paying its mana cost.";

impl CardDefinition {
    /// Cipher (rule 702.99a), on an instant or sorcery.
    pub fn cipher(self) -> Self {
        self.with_keywords(&[Keyword::Cipher])
    }
}

/// Rule 702.99a: the instructions a spell with cipher follows after its
/// own, `spell` the resolving object with characteristics `card`: choose
/// up to one creature you control and exile this card encoded on it. None
/// for a copy (not represented by a card).
pub(crate) fn instructions_after(
    s: &GameState,
    spell: ObjectId,
    card: &CardDefinition,
) -> Vec<Effect> {
    let is_card = s
        .object(spell)
        .is_some_and(|o| !o.is_copy && !o.card.is_token);
    if !is_card || !card.has_printed_keyword(Keyword::Cipher) {
        return vec![];
    }
    let mut choose = Effect::choose_objects(
        PlayerRef::Controller,
        ObjectFilter::creature().you_control(),
        1,
    );
    if let Effect::ChooseObjects { up_to, .. } = &mut choose {
        *up_to = true;
    }
    vec![
        choose.named("chosen"),
        Effect::Encode {
            on: Objects::named("chosen"),
        },
    ]
}

/// Rules 702.99a-b: exiles the spell `spell` (a card on the stack, not a
/// copy) encoded on the permanent `on`.
pub(crate) fn encode(s: &mut GameState, spell: ObjectId, on: ObjectId) {
    let Some(obj) = s.object(spell) else { return };
    if obj.zone != Zone::Stack || obj.is_copy || obj.card.is_token {
        return;
    }
    s.log(msg!(
        "log-encoded",
        card = s.name_arg(spell),
        creature = s.name_arg(on)
    ));
    let Some(card) = crate::engine::zones::move_object(s, spell, Zone::Exile) else {
        return;
    };
    if s.object(card).is_some_and(|o| o.zone == Zone::Exile)
        && let Some(permanent) = s.object_mut(on)
    {
        permanent.encoded.push(card);
    }
}

/// Rule 702.99a: the cards encoded on `permanent` now: those still in
/// exile (702.99c).
pub(crate) fn encoded_cards(s: &GameState, permanent: ObjectId) -> Vec<ObjectId> {
    let Some(obj) = s.object(permanent) else {
        return vec![];
    };
    if obj.encoded.is_empty() || !obj.is_on_battlefield() {
        return vec![];
    }
    obj.encoded
        .iter()
        .copied()
        .filter(|c| s.object(*c).is_some_and(|o| o.zone == Zone::Exile))
        .collect()
}

/// Rule 702.99a: the trigger the card `encoded` gives the permanent it's
/// encoded on.
pub(crate) fn encoded_trigger(encoded: ObjectId) -> Ability {
    Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::cast_copy_of(
            Objects::Matching(
                ObjectFilter::card_in_exile().with(Predicate::ObjectIn(vec![encoded])),
            ),
            true,
        ),
    )
    .with_text(TRIGGER_TEXT)
}
