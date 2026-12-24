//! Rebound (rule 702.88): `Keyword::Rebound`, a static ability of an
//! instant or sorcery spell (702.88a: it functions while the spell is on the
//! stack): "If this spell was cast from your hand, instead of putting it
//! into your graveyard as it resolves, exile it and, at the beginning of
//! your next upkeep, you may cast this card from exile without paying its
//! mana cost." Cards print it with `.with_keywords(&[Keyword::Rebound])`;
//! an effect gives it to a spell with `Effect::gain_keyword(..,
//! Keyword::Rebound)` ("it gains rebound"), which counts as long as it has
//! it when it finishes resolving.
//!
//! Built on the `resolved_spell_destination` extension point: as the spell
//! finishes resolving (608.2n), [`exile_on_resolution`] exiles it and
//! creates the delayed triggered ability (603.7), "at the beginning of your
//! next upkeep" (`DelayedAt::NextTime` of the controller's upkeep), whose
//! effect offers the cast (`Effect::CastIfAble`, optional and free; 702.88b:
//! an alternative cost, 601.2b, 601.2f-h). The card cast from exile isn't
//! cast from a hand, so it doesn't rebound again. Rule 702.88c: several
//! instances are redundant (it's one keyword).

use crate::ability::{Keyword, Trigger};
use crate::effect::{Effect, Objects, PlayerRef};
use crate::engine::zones;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::state::{DelayedAt, DelayedTrigger, GameState};
use crate::target::Target;
use crate::zone::Zone;

/// Rules 702.88a / 608.2n: the resolving instant or sorcery `spell` has
/// rebound and was cast from its controller's hand: it's exiled instead of
/// put into its owner's graveyard, and the delayed triggered ability is
/// created. Returns whether it was.
pub(crate) fn exile_on_resolution(s: &mut GameState, spell: ObjectId) -> bool {
    let Some(obj) = s.object(spell) else {
        return false;
    };
    let controller = obj.controller;
    // "Your hand": not that of the player who cast it, once another has
    // gained control of the spell.
    if obj.zone != Zone::Stack
        || !obj.cast_from_hand
        || obj.cast_by.is_some_and(|p| p != controller)
        || !s.has_keyword(spell, Keyword::Rebound)
    {
        return false;
    }
    s.log(msg!("log-exiled-rebound", card = s.name_arg(spell)));
    let Some(card) = zones::move_object(s, spell, Zone::Exile) else {
        return true;
    };
    // Rule 400.7: only the card that went to exile can be cast from there.
    if s.object(card).is_none_or(|o| o.zone != Zone::Exile) {
        return true;
    }
    let source_name = s.name_of(card);
    s.delayed_triggers.push(DelayedTrigger {
        outer_roles: Default::default(),
        source_found: None,
        key: None,
        origin: s.resolving_origin(),
        controller,
        source: card,
        source_name,
        at: DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
        targets: vec![Target::Object(card)],
        effect: Effect::CastIfAble {
            less: 0,
            what: Objects::Target(0),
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
        this_turn: false,
        x: 0,
        source_transformations: None,
        target_specs: vec![],
        created_turn: s.turn.number,
    });
    true
}
