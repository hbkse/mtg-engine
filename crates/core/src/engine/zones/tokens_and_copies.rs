//! Tokens (rule 111), and the characteristics of copies (rule 707).

use super::{
    attach_entering_aura, attach_to_player, carry_to_permanent, could_enchant, enter_battlefield,
    entering_controller, entry_characteristics, forget_effects_on, instead_of_entering,
    player_candidates, push_to_zone_list, remember_the_spell, remove_object,
    shuffle_library_because,
};
use crate::ability::{Ability, CopyCountersIf, Keyword, StaticAbility};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::entering;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::Target;
use crate::zone::Zone;

/// Rule 111.2 / 111.10: creates a token on the battlefield. An Aura token
/// is attached to what its controller chooses as it enters (303.4f), and
/// isn't created with nothing it could enchant (303.4g).
/// `whose`: the player who creates it, its owner, and the one whose control
/// it enters under. `counters`: the counters it enters with (rule 122.6a).
pub(crate) fn create_token(
    s: &mut GameState,
    token: CardDefinition,
    whose: (PlayerId, PlayerId),
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
) -> Option<ObjectId> {
    create_token_carrying(s, token, whose, None, tapped, counters, None)
}

/// Rules 303.4f / 111.2: creates a token on the battlefield attached to
/// `host` ("create a [Role] token attached to [object]", or a player,
/// 702.5d): the effect names what it enchants, so nobody chooses. Rule
/// 303.4i: an Aura token that can't legally enchant `host` (or with `host`
/// gone from the battlefield) isn't created; an Equipment enters attached
/// if it can equip it (301.5e), unattached otherwise, as anything else does
/// (303.4h).
pub(crate) fn create_token_attached(
    s: &mut GameState,
    token: CardDefinition,
    whose: (PlayerId, PlayerId),
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
    host: Target,
) -> Option<ObjectId> {
    create_token_carrying(s, token, whose, None, tapped, counters, Some(host))
}

/// Creates a token; with `spell`, the token a copy of a permanent spell
/// becomes as it resolves (rule 707.10f), which that copy ceases to be:
/// effects on the spell apply to the permanent (rule 400.7a), from before
/// it enters.
pub(super) fn create_token_carrying(
    s: &mut GameState,
    token: CardDefinition,
    (owner, controller): (PlayerId, PlayerId),
    spell: Option<ObjectId>,
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
    attach: Option<Target>,
) -> Option<ObjectId> {
    // Rule 709.5d: a copy of a Room spell keeps which half was cast, and
    // enters with its door unlocked (the Rooms' rulings).
    let unlocked: Vec<_> = spell
        .and_then(|sp| s.object(sp))
        .and_then(|o| crate::mechanics::room::cast_half(&o.card))
        .into_iter()
        .collect();
    let from_spell = spell.and_then(|sp| s.object(sp)).cloned();
    let id = s.new_object(token.clone(), owner, Zone::Battlefield);
    // Rule 110.5b: "create a tapped token"; 122.6a: "a token that enters
    // with N counters on it".
    if let Some(o) = s.object_mut(id) {
        o.controller = controller;
        o.put_onto_battlefield_tapped = tapped;
        o.put_onto_battlefield_with = counters;
        o.unlocked = unlocked;
        // Rules 608.3f / 111.13: a spell's copy becomes a token as it's put
        // onto the battlefield from the stack; it isn't created.
        o.entered_from = spell.map(|_| Zone::Stack);
        if let Some(old) = &from_spell {
            // Rules 707.10 / 107.3m / 702.33d: the copy's X and the choices
            // for its costs (copied from the original spell, or made as it
            // was cast itself, 707.12) are the permanent's: "enters with X
            // counters", "if it was kicked".
            remember_the_spell(o, old);
            o.kicked = old.kicked;
            o.kicked_with = old.kicked_with;
            // Rules 702.103b-c: a copy of a bestowed Aura spell becomes a
            // bestowed Aura.
            o.bestowed = old.bestowed;
            // Rule 702.190b: one whose sneak cost was paid enters tapped and
            // attacking.
            o.enters_attacking = old.enters_attacking;
            // Rules 608.3f / 603.6a: the spell became it: it entered from
            // the stack, and wasn't created (111.13).
            o.entered_from = Some(Zone::Stack);
        }
    }
    // Rule 111.5: a token that a rule or effect says can't enter the
    // battlefield (614.17d) isn't created, nor one that would be a copy of
    // an instant or sorcery card (400.4a).
    if !token.is_permanent_card() || entering::cant_enter(s, id, controller) {
        s.objects.remove(&id);
        forget_effects_on(s, id);
        if let Some(spell) = spell {
            remove_object(s, spell);
        }
        s.log(msg!("log-cant-enter", card = Arg::name(token.name.clone())));
        return None;
    }
    // Rule 303.4i: an Aura token "attached to" something it can't legally
    // enchant (protection included, 702.16c), or to something no longer on
    // the battlefield, isn't created. Rule 303.4f: one entering without
    // being told what it enchants is attached to what its controller
    // chooses as it enters (`Decision::ChooseEnchanted`); 303.4g: with
    // nothing legal to enchant, it isn't created. Rule 301.5e: an
    // Equipment that can't equip it enters unattached.
    let named = attach.is_some();
    // Rule 702.5d: one that enchants players, to a player.
    let attach_player = match attach {
        Some(Target::Player(p)) => player_candidates(s, id, controller)
            .contains(&p)
            .then_some(p),
        _ => None,
    };
    let attach = match attach {
        Some(Target::Object(host)) => Some(host),
        _ => None,
    };
    let attach =
        attach.filter(|host| *host != id && s.object(*host).is_some_and(|o| o.is_on_battlefield()));
    let is_aura = token.enchant_filter().is_some();
    let attach = if is_aura {
        attach.filter(|host| {
            crate::engine::targets::can_enchant(s, id, *host, controller)
                && !crate::engine::targets::protected_from(s, *host, Some(id))
        })
    } else if spell.is_some() || s.object(id).is_some_and(|o| o.bestowed) {
        // Rules 702.103b-c: a copy of a spell with something to enter
        // attached to was a bestowed Aura, which has enchant creature (a
        // token copy of a bestowed creature isn't one, 303.4h).
        attach.filter(|host| {
            s.is_creature(*host) && !crate::engine::targets::protected_from(s, *host, Some(id))
        })
    } else {
        attach.filter(|host| crate::engine::targets::can_attach(s, id, *host, controller, false))
    };
    let enchants_player = token.enchant_player().is_some();
    // Rule 608.3c: a copy of an Aura spell enchants the player it targeted.
    let choose_enchanted = !named && (is_aura || (enchants_player && spell.is_none()));
    if (named && is_aura && attach.is_none())
        || (named && enchants_player && attach_player.is_none())
        || (choose_enchanted && !could_enchant(s, id, controller, &[]))
    {
        s.objects.remove(&id);
        forget_effects_on(s, id);
        if let Some(spell) = spell {
            remove_object(s, spell);
        }
        s.log(msg!(
            "log-token-nothing-to-enchant",
            card = Arg::name(token.name.clone())
        ));
        return None;
    }
    if let Some(spell) = spell {
        carry_to_permanent(s, spell, id);
        // Rule 110.2b: and so is who controls it without them.
        let base = s.object(spell).and_then(|o| o.base_controller);
        if let Some(o) = s.object_mut(id) {
            o.base_controller = base;
        }
        remove_object(s, spell);
        // Rule 608.3g: with what the spell's static abilities create as it's
        // put onto the battlefield (blitz's sacrifice).
        crate::mechanics::entered_from_stack(s, id);
    }
    // Rule 616.1b: "enters under [a player]'s control instead". (One that
    // changes whose control it's created under has applied already.)
    {
        let to = entering_controller(s, id, controller);
        s.object_mut(id).unwrap().controller = to;
    }
    // Rules 614.1a / 614.12: "if [filter] would enter, exile it instead":
    // the token is created in exile, where it ceases to exist (111.7), or
    // wherever else it goes instead.
    let entering_as = s.object(id).map_or(controller, |o| o.controller);
    if let Some((to, by)) = instead_of_entering(s, id, entering_as) {
        if let Some(o) = s.object_mut(id) {
            o.zone = to;
            o.controller = o.owner;
        }
        push_to_zone_list(s, id, to, true);
        // Rule 701.24d.
        if let Zone::Library(p) = to {
            shuffle_library_because(s, p, Some(by));
        }
        return Some(id);
    }
    s.battlefield.push(id);
    s.log(msg!(
        "log-creates-token",
        player = s.player_arg(owner),
        token = crate::i18n::token_kind(&token),
        id = id.to_string()
    ));
    if let Some(host) = attach {
        attach_entering_aura(s, id, host);
    }
    if let Some(player) = attach_player {
        attach_to_player(s, id, player);
    }
    enter_battlefield(s, id, choose_enchanted);
    Some(id)
}

/// Rules 707.2 / 707.9: turns `card` (the copied object's copiable values)
/// into the copy's, applying the copy effect's exceptions; `own` is what
/// the copying object really is. Returns the counters it enters or becomes
/// a copy with (707.9e-f). A flip card's other half gets the exceptions
/// too (110.5c's example). `types` is what `CopyCountersIf::CopyIs` looks
/// at.
pub(crate) fn copy_with_exceptions(
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
    types: TypesAs,
) -> Vec<(CounterKind, u32)> {
    if let Some(flip) = &mut card.flip {
        half_with_exceptions(&mut flip.other_half, own, except, types);
        flip.other_half.is_token = false;
    }
    half_with_exceptions(card, own, except, types)
}

/// Rule 707.9f: the card types the copy would have with these copiable
/// values, whatever applies to it included: Gideon Blackblade is a creature
/// on its controller's turn.
pub(crate) type TypesAs<'a> = &'a dyn Fn(&CardDefinition) -> Vec<crate::card::CardType>;

/// `TypesAs` for the permanent `id`, entering or already there.
pub(crate) fn permanent_types_as(
    s: &GameState,
    id: ObjectId,
    card: &CardDefinition,
) -> Vec<crate::card::CardType> {
    let mut there = s.clone();
    // Rule 708.11: it's being turned face up.
    let turning = s
        .entering
        .iter()
        .any(|e| e.object == id && e.turning_face_up.is_some());
    if let Some(o) = there.object_mut(id) {
        o.card = card.clone().into();
        if turning {
            o.face_down = false;
            o.face_down_as = None;
        }
    }
    entry_characteristics(&there, id).map_or_else(Vec::new, |c| c.types.clone())
}

/// `TypesAs` for a token `controller` creates (rule 614.12).
pub(crate) fn token_types_as(
    s: &GameState,
    controller: PlayerId,
    card: &CardDefinition,
) -> Vec<crate::card::CardType> {
    let mut there = s.clone();
    let id = there.new_object(card.clone(), controller, Zone::Battlefield);
    there.battlefield.push(id);
    there
        .characteristics_arc(id)
        .map_or_else(Vec::new, |c| c.types.clone())
}

fn half_with_exceptions(
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
    types: TypesAs,
) -> Vec<(CounterKind, u32)> {
    // Rule 707.9b: the exceptions modify the copied values.
    if let Some(name) = &except.name {
        card.name = name.clone();
    }
    card.abilities.retain(|a| {
        !matches!(a, Ability::Keyword(k) if except.without_keywords.contains(k))
            && !except.without_keyword_abilities.iter().any(|k| k.is(a))
    });
    // Rule 707.9d: nor is an ability that defines a characteristic the
    // exceptions set (changeling, devoid).
    let defines_what_is_set = |subtype: &str| {
        except
            .set_types
            .as_ref()
            .is_some_and(|types| !crate::subtypes::corresponds_to(subtype, types))
            || except
                .set_subtypes
                .iter()
                .flatten()
                .any(|set| crate::subtypes::same_kind(set, subtype))
    };
    let colors_set = except.keep_color || except.set_colors.is_some();
    card.abilities.retain(|a| match a {
        // Every creature type (702.73a).
        Ability::Keyword(Keyword::Changeling) => !defines_what_is_set("Shapeshifter"),
        Ability::Static(StaticAbility::CharacteristicSubtypes(all)) => {
            !all.iter().any(|t| defines_what_is_set(t))
        }
        Ability::Keyword(Keyword::Devoid) => !colors_set,
        _ => true,
    });
    // Rule 205.1a: "it's a [types]" (not "in addition") replaces them.
    if let Some(types) = &except.set_types {
        // The subtypes of a card type it no longer has go with it.
        card.subtypes.retain(|t| {
            crate::subtypes::corresponds_to(t, types)
                || !crate::subtypes::corresponds_to(t, &card.types)
        });
        card.types = types.clone();
    }
    // Rule 205.1a: "it's a Demon" replaces the subtypes of that kind only.
    if let Some(subtypes) = &except.set_subtypes {
        crate::subtypes::set_subtypes(&mut card.subtypes, subtypes);
    }
    // Rule 208.3: only a creature, or a card with them printed (a Vehicle),
    // has a power and toughness: "except it's 4/3" gives them to no other
    // (rulings).
    let had_power_toughness = card.power.is_some() || card.toughness.is_some();
    for t in &except.add_types {
        if !card.types.contains(t) {
            card.types.push(*t);
        }
    }
    let own_power_toughness = except
        .own_power_toughness
        .then(|| own.power.zip(own.toughness))
        .flatten();
    if let Some((p, t)) = except.power_toughness.or(own_power_toughness)
        && (had_power_toughness || card.types.contains(&crate::card::CardType::Creature))
    {
        card.power = Some(p);
        card.toughness = Some(t);
        // Rule 707.9d: a P/T-defining ability isn't copied.
        card.abilities.retain(|a| {
            !matches!(
                a,
                Ability::Static(StaticAbility::CharacteristicPowerToughness { .. })
            )
        });
    }
    // Rule 205.1a: with a card type go its subtypes, unless a type the
    // copy still has shares them.
    if except.set_types.is_some() {
        card.subtypes
            .retain(|t| crate::subtypes::corresponds_to(t, &card.types));
    }
    // Rule 205.4b: a gained supertype leaves the others.
    for t in &except.add_supertypes {
        if !card.supertypes.contains(t) {
            card.supertypes.push(*t);
        }
    }
    // Rule 205.3d: it can't gain a subtype no card type of its goes with,
    // even if it has such a type later.
    for sub in &except.add_subtypes {
        if !card.subtypes.contains(sub)
            && (crate::subtypes::corresponds_to(sub, &card.types)
                || crate::subtypes::corresponds_to(sub, &types(card)))
        {
            card.subtypes.push(sub.clone());
        }
    }
    // "And it isn't legendary" (707.9b).
    if except.not_legendary {
        card.supertypes
            .retain(|t| *t != crate::card::Supertype::Legendary);
    }
    // Rule 707.9c: "it doesn't copy that creature's color": the copy keeps
    // its own.
    if except.keep_color {
        card.colors = own.colors.clone();
    }
    // Rule 707.9b: "except that the copy is red".
    if let Some(colors) = &except.set_colors {
        card.colors = colors.clone();
    }
    // Rules 707.9b / 105.3: "red in addition to its other colors".
    for c in &except.add_colors {
        if !card.colors.contains(c) {
            card.colors.push(*c);
        }
    }
    // Rule 707.9b: "it has no mana cost".
    if except.no_mana_cost {
        card.mana_cost = None;
    }
    // Rules 707.9b / 306.5b: "it has starting loyalty N".
    if let Some(n) = except.starting_loyalty {
        card.loyalty = Some(n);
    }
    // Rule 707.9a: abilities the copy gains as part of the copying process
    // become part of its copiable values.
    card.abilities.extend(except.add_abilities.iter().cloned());
    // Rule 707.9f: those it gains only if the copy (without them) has the
    // characteristic.
    let gained: Vec<crate::ability::Ability> = except
        .add_abilities_if
        .iter()
        .filter(|(c, _)| match c {
            CopyCountersIf::CopyIs(t) => types(card).contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Copied(_) | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, a)| a.clone())
        .collect();
    card.abilities.extend(gained);
    // Being a token isn't a copiable value (707.2, 111.1).
    card.is_token = own.is_token;
    // Rules 707.9e-f: additional counters, if the copy has the type (those
    // judged on the copied object: `copied_object_counters`).
    except
        .counters_if
        .iter()
        .filter(|(c, _, _)| match c {
            CopyCountersIf::CopyIs(t) => types(card).contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Copied(_) | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, c, n)| (c.clone(), *n))
        .collect()
}

/// Rule 707.9b: the exceptions of a copy effect that apply only when their
/// condition holds (`CopyExceptions::except_if`), applied to `card` after
/// the others: "if this creature was embalmed" (702.128b) when `embalmed`,
/// "if you control that creature" judged on `copied` for `controller`.
/// Returns the additional counters they give.
pub(crate) fn conditional_exceptions(
    s: &GameState,
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
    (copied, copy, controller): (ObjectId, ObjectId, PlayerId),
    embalmed: bool,
    types: TypesAs,
) -> Vec<(CounterKind, u32)> {
    let mut counters = vec![];
    for (condition, more) in &except.except_if {
        let holds = match condition {
            CopyCountersIf::CopyIs(t) => types(card).contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Embalmed => embalmed,
            CopyCountersIf::Copied(filter) => crate::engine::targets::matches_now_or_last_known(
                s,
                filter,
                copied,
                Asker::new(controller, Some(copy)),
            ),
        };
        if holds {
            counters.extend(copy_with_exceptions(card, own, more, types));
        }
    }
    counters
}

/// Rule 707.9e: a copy effect's additional counters whose condition is on
/// the copied object ("if you control that creature"), judged for
/// `controller` (the copy's) with the copy as "this".
pub(crate) fn copied_object_counters(
    s: &GameState,
    except: &crate::ability::CopyExceptions,
    copied: ObjectId,
    copy: ObjectId,
    controller: PlayerId,
) -> Vec<(CounterKind, u32)> {
    except
        .counters_if
        .iter()
        .filter(|(c, _, _)| match c {
            CopyCountersIf::Copied(filter) => crate::engine::targets::matches_now_or_last_known(
                s,
                filter,
                copied,
                Asker::new(controller, Some(copy)),
            ),
            CopyCountersIf::CopyIs(_) | CopyCountersIf::Always | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, c, n)| (c.clone(), *n))
        // Rule 707.9e: "additional counters equal to the same number and
        // kinds of counters the copied permanent has on it" (as it is now
        // or, gone, as it last existed, 608.2h).
        .chain(
            except
                .copied_counters
                .then(|| {
                    s.object(copied)
                        .or_else(|| s.last_known.get(&copied).map(|o| &**o))
                        .map(|o| o.counters.clone())
                })
                .flatten()
                .into_iter()
                .flatten()
                .filter(|(_, n)| *n > 0),
        )
        .collect()
}
