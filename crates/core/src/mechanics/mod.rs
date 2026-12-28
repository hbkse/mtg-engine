//! Keyword abilities, keyword actions and special card rules, one module
//! each, named after the rule concept and citing its rule.
//!
//! Most mechanics are builders over existing primitives: prowess is a
//! triggered ability, investigate a token creation, crew an activated
//! ability. Such a module only adds a builder (`impl Ability` / `impl
//! Effect` / `impl CardDefinition` in the module, so card code calls
//! `Ability::prowess()` wherever it's defined), and the engine never
//! mentions it.
//!
//! A mechanic that changes how the game works plugs into one of the named
//! extension points below. Each is a plain function the engine calls in
//! exactly one place; it asks every mechanic that uses the hook in turn.
//! Mechanic state lives on the objects it's about (`GameObject::prepared`,
//! `plotted_turn`, ...), so `GameState` stays serializable, comparable and
//! deterministic; there are no trait objects or registries.
//!
//! | Extension point | Called from | Users |
//! |---|---|---|
//! | [`activated_form`], [`functions_only_from_hand`]: a keyword that *is* an activated ability | `casting::activated_ability` | equip (702.6), cycling (702.29), station (702.184), embalm (702.128), eternalize (702.129), unearth (702.84), encore (702.141), scavenge (702.97), ninjutsu (702.49), craft (702.167), reconfigure (702.151a) |
//! | [`activation_alternative_cost`]: a keyword activated ability's cost is replaced by an alternative cost (118.9) | `casting::activate_ability` | equip, power-up and cycling (118.9 "rather than pay the equip cost") |
//! | [`activation_cost_reductions`]: a keyword activated ability costs less, depending on its targets or its source (601.2f) | `casting::reduce_activation_cost` | equip (702.6a "costs less", "equip abilities you activate [that target ...] cost less"), power-up (702.193a-b) |
//! | [`activations_allowed`]: how many times an "activate only once" ability may be activated | `casting::activate_ability` | power-up (702.193a, "an additional time"), exhaust (702.177b, "as though they haven't been activated") |
//! | [`cast_permission`]: a keyword or designation lets a card be cast from another zone (601.3) | `casting::cast_from` | flashback (702.34), plot (702.170), prepare (723.3c), adventure (716.3d), warp (702.185a), mayhem (702.187), airbend (701.65a), foretell (702.143a), harmonize (702.180a), escape (702.138a), beam me up (702.196a), jump-start (702.133a: with an additional cost, exiled as it leaves the stack), aftermath (702.127a: only that half, only from a graveyard, exiled as it leaves the stack), "using their [keyword] abilities" (601.3, sneak 702.190a), max speed's "you may cast this card from your graveyard" (702.178b), disturb (702.146a: cast transformed) |
//! | [`land_play_permission`]: a keyword lets a land card be played from another zone (305.1) | `casting::play_land` | mayhem (702.187c), adventure (716.3d, a land card on an adventure) |
//! | [`became_cast`]: something happens as a spell becomes cast through such a permission (601.2i) | `casting::cast_spell` | prepare (723.3c) |
//! | [`alternative_cost`]: a keyword's alternative cost replaces the mana cost (118.9), with its parts that aren't mana | `casting::total_cost` | flashback (702.34a), miracle (702.94a) and any alternative cost a resolving effect offers (118.9, `OfferedCost`), warp (702.185a), mayhem (702.187b), airbend (701.65a), foretell (702.143a), harmonize (702.180a), escape (702.138a: with its exile cost), beam me up (702.196a), sneak (702.190a), web-slinging (702.188a), evoke (702.74a), blitz (702.152a), impending (702.176a), bestow (702.103a), mutate (702.140a), morph (702.37c) and disguise (702.168b) casting face down, disturb (702.146a), More Than Meets the Eye (702.162a: cast converted), cleave (702.148a), overload (702.96a), emerge (702.119a: the sacrifice checked with the declared costs) |
//! | [`alternative_cost_timing`]: a keyword's alternative cost lets the spell be cast at a time it otherwise couldn't be (601.3) | `casting::cast_spell` | sneak (702.190a) |
//! | [`optional_additional_costs`]: a keyword's optional additional cost (118.8) | `casting::total_cost` | kicker (702.33), offspring (702.175a), buyback (702.27a), splice (702.47a), squad (702.157a) |
//! | [`declared_costs`], [`pay_declared_costs`], [`declared_costs_cast`]: the parts of a keyword's additional or alternative cost that aren't mana (118.8, 118.9, 601.2b / 601.2h) and what paying them does as the spell becomes cast (601.2i) | `casting::cast_spell` | casualty (702.153), conspire (702.78), offering (702.48a-b), sneak (702.190a), web-slinging (702.188a), beam me up (702.196a-b), gift (702.174a), teamwork (702.194), harmonize (702.180a-b), emerge (702.119c: the sacrifice), offspring (702.175b: which instances were paid) |
//! | [`declared_cost_reductions`]: a declared cost reduces the total cost once it's determined (601.2f) | `casting::cast_spell` | harmonize (702.180a: the tapped creature's power), emerge (702.119a: the sacrificed creature's mana value), offering (702.48c: the sacrificed permanent's mana cost) |
//! | [`discarded_instead`]: a keyword's replacement on discarding a card from a hand (614.1a: still a discard) | `zones::discard` | madness (702.35a) |
//! | [`drawn`]: a keyword's choice made as a card is drawn | `zones::draw_card` | miracle (702.94a) |
//! | [`check_optional_attack_costs`], [`pay_optional_attack_costs`]: a keyword's optional cost to attack (508.1g), checked with the declaration and paid with the total cost to attack (508.1h-j), and what paying it triggers | `combat::declare_attackers` | enlist (702.154a-d), exert (701.43d: its linked "when you do" ability triggers on `GameEvent::Exerted`) |
//! | [`left_battlefield`]: a designation tied to a permanent ends when it leaves | `zones::move_object`, `zones::remove_object` | prepare (723.3c) |
//! | [`spell_instructions_before`]: a keyword's instructions an instant or sorcery follows before its own as it resolves | `resolve::resolve` | gift (702.174j) |
//! | [`entered_from_stack`]: a spell's static ability creates a delayed triggered ability as the permanent it becomes is put onto the battlefield (608.3g) | `zones::move_object` | warp (702.185a), blitz (702.152a) |
//! | [`spell_resolution_instructions`]: a keyword's instructions an instant or sorcery follows after its own as it resolves (608.2c), and [`spell_resolved`] | `resolve::resolve` | paradigm (702.192a), cipher (702.99a: "you may exile this card encoded on a creature you control") |
//! | [`player_designations`]: a static ability gives a player a designation as soon as a condition holds | `priority::give_priority` | storied (702.195a), ascend (702.131b), day and night (702.145c-d, 702.145f-g) |
//! | [`designations_before_triggers`]: a designation given "any time" a condition holds is in place before an event's triggers are checked (702.195c) | `triggers::fire` | storied (702.195a), ascend (702.131b, 702.131d) |
//! | [`entering_face`]: a keyword decides which face a double-faced card enters the battlefield with (614.1c; otherwise 712.11) | `zones::move_object` | daybound (702.145b) |
//! | [`resolved_spell_destination`]: a special card rule puts an instant or sorcery somewhere other than its owner's graveyard as it finishes resolving (608.2n) | `resolve::finish_resolution` | adventure (716.3d), omen (721.3d), rebound (702.88a), buyback (702.27a) |
//! | [`intrinsic_entering_counters`]: a card kind's intrinsic "enters with counters" replacement (614.1c) | `zones::enters_modifiers` | sagas (715.3a), read ahead (702.155b / 715.3b), battles (310.4b) |
//! | [`own_entering_counter_modifications`]: a permanent's own keyword changes how many counters it enters with (614.1c) | `zones::enters_modifiers` | compleated (702.150a) |
//! | [`precombat_main_actions`]: a turn-based action as the precombat main phase begins (505.4, 703.4f) | `turn::begin_step` | sagas (715.3c) |
//! | [`state_based_sacrifices`]: a state-based action in which a permanent's controller sacrifices it (704.5) | `sba::check` | sagas (704.5s / 715.4) |
//! | [`untap_step_begins`]: a turn-based action as the untap step begins, before untapping (502.1) | `turn::untap_step` | phasing (702.26a), day and night (502.2, 732.2) |
//! | [`brings_in`]: the game's rules bring a card into the game for an instruction that doesn't name it (the game's card table carries it for every card with the instruction) | `card_table` (`CardDefinition::references`) | venture (701.49a / 309.2a: the dungeons), the initiative (727.2: Undercity) |
//! | [`inherent_triggers`]: triggered abilities a player has with no source (113.8's exceptions) | `triggers::fire` | speed (702.179d), the initiative (727.2), the monarch (726.2), rad counters (729.1) |
//! | [`turn_ended`]: something that lasts "until end of turn" or "until the end of [a player]'s next turn" without being a continuous effect ends in its cleanup step (514.2) | `turn::finish_cleanup` | phasing ("can't phase in"), saddle (702.171b: saddled) |
//!
//! A new extension point is justified only by a mechanic that can't be
//! expressed with the existing vocabulary or hooks; it gets one call site,
//! a row in this table and a rules test.
//!
//! A card layout that decides what an object *is* rather than adding to
//! what it does — double-faced cards (rule 712, `double_faced`) — isn't a
//! hook: the face that's up is the object's `card`, so the engine reads it
//! like any card, and zone changes, casting and copying call
//! `double_faced` where they turn a card over. Nor are flip cards (rule
//! 710, `flip`), likewise the half that applies. Nor are meld cards (rules
//! 701.42, 713.1, `meld`): a melded permanent's `card` is its combined back
//! face and `GameObject::melded` its two cards, which zone changes split
//! apart as it leaves the battlefield (713.8). Split cards with a shared
//! type line (Rooms, rule 709.5, `room`) aren't either: the object's `card`
//! holds the halves it has where it is, casting picks a half, entering
//! gives the cast half's unlocked designation, and the layer system leaves
//! out a locked half (709.5). Face-down spells and
//! permanents (rule 708, `face_down`) aren't either: the layer system gives
//! them their face-down characteristics (613.2b), and casting, moving,
//! copying and the special action that turns them face up call
//! `face_down`. Battles (rule 310, `battle`) aren't either: a card type
//! whose rules live where the engine handles their subject (entering,
//! attacking, damage, state-based actions), each calling `battle`.

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::object::{AttackTarget, GameObject};
use crate::state::GameState;
use crate::target::Target;

pub mod absorb;
pub mod adapt;
pub mod adventure;
pub mod afflict;
pub mod afterlife;
pub mod aftermath;
pub mod airbend;
pub mod amass;
pub mod amplify;
pub mod annihilator;
pub mod ascend;
pub mod assimilate;
pub mod assist;
pub mod aura_swap;
pub mod awaken;
pub mod backup;
pub mod banding;
pub mod bargain;
pub mod battle;
pub mod battle_cry;
pub mod beam_me_up;
pub mod behold;
pub mod bestow;
pub mod blight;
pub mod blitz;
pub mod bloodthirst;
pub mod boast;
pub mod bolster;
pub mod bushido;
pub mod buyback;
pub mod cascade;
pub mod case;
pub mod casualty;
pub mod champion;
pub mod cipher;
pub mod clash;
pub mod class;
pub mod cleave;
pub mod cloak;
pub mod collect_evidence;
pub mod companion;
pub mod compleated;
pub mod connive;
pub mod conspire;
pub mod craft;
pub mod crew;
pub mod crime;
pub mod cumulative_upkeep;
pub mod cycling;
pub mod dash;
pub mod day_night;
pub mod decayed;
pub mod demonstrate;
pub mod detain;
pub mod dethrone;
pub mod devoid;
pub mod devour;
pub mod dice;
pub mod dilemma;
pub mod discover;
pub mod disguise;
pub mod disturb;
pub mod double;
pub mod double_faced;
pub mod dredge;
pub mod dungeon;
pub mod earthbend;
pub mod echo;
pub mod embalm;
pub mod emerge;
pub mod empower;
pub mod encore;
pub mod endure;
pub mod enlist;
pub mod enters_only_if;
pub mod entwine;
pub mod epic;
pub mod equip;
pub mod escalate;
pub mod escape;
pub mod eternalize;
pub mod evoke;
pub mod evolve;
pub mod exalted;
pub mod exert;
pub mod exhaust;
pub mod expend;
pub mod exploit;
pub mod explore;
pub mod extort;
pub mod fabricate;
pub mod face_down;
pub mod fading;
pub mod firebending;
pub mod flanking;
pub mod flashback;
pub mod flip;
pub mod for_mirrodin;
pub mod forage;
pub mod forecast;
pub mod foretell;
pub mod fortify;
pub mod freerunning;
pub mod frenzy;
pub mod fuse;
pub mod gift;
pub mod goad;
pub mod graft;
pub mod gravestorm;
pub mod harmonize;
pub mod harness;
pub mod haunt;
pub mod hexproof;
pub mod hideaway;
pub mod horsemanship;
pub mod impending;
pub mod improvise;
pub mod increment;
pub mod incubate;
pub mod ingest;
pub mod initiative;
pub mod inset_spell;
pub mod investigate;
pub mod job_select;
pub mod jump_start;
pub mod kicker;
pub mod landwalk;
pub mod learn;
pub mod level_up;
pub mod living_metal;
pub mod living_weapon;
pub mod madness;
pub mod manifest;
pub mod mayhem;
pub mod meld;
pub mod melee;
pub mod mentor;
pub mod merge;
pub mod miracle;
pub mod mobilize;
pub mod modular;
pub mod monarch;
pub mod monstrosity;
pub mod more_than_meets_the_eye;
pub mod morph;
pub mod mutate;
pub mod myriad;
pub mod ninjutsu;
pub(crate) mod noted_mana_value;
pub mod offering;
pub mod offspring;
pub mod omen;
pub mod outlast;
pub mod overload;
pub mod paradigm;
pub mod partner;
pub mod party;
pub mod persist;
pub mod phasing;
pub mod plot;
pub mod poisonous;
pub mod populate;
pub mod power_up;
pub mod prepare;
pub mod prototype;
pub mod provoke;
pub mod prowess;
pub mod prowl;
pub mod rad_counters;
pub mod rampage;
pub mod ravenous;
pub mod read_ahead;
pub mod rebound;
pub mod reconfigure;
pub mod recover;
pub mod recruit;
pub mod regenerate;
pub mod reinforce;
pub mod remembered_spell;
pub mod renown;
pub mod repeatable_cost;
pub mod replicate;
pub mod retrace;
pub mod ring;
pub mod riot;
pub mod ripple;
pub mod role;
pub mod room;
pub mod saddle;
pub mod saga;
pub mod scavenge;
pub mod sector;
pub mod shadow;
pub mod skulk;
pub mod sneak;
pub mod soulbond;
pub mod soulshift;
pub mod spectacle;
pub mod speed;
pub mod splice;
pub mod spree;
pub mod squad;
pub mod station;
pub mod storied;
pub mod storm;
pub mod sunburst;
pub mod support;
pub mod surge;
pub mod suspect;
pub mod suspend;
pub mod teamwork;
pub mod tiered;
pub mod time_travel;
pub mod toxic;
pub mod training;
pub mod transfigure;
pub mod transmute;
pub mod tribute;
pub mod umbra_armor;
pub mod undaunted;
pub mod unearth;
pub mod unleash;
pub mod vanishing;
pub mod villainous_choice;
pub mod vote;
pub mod ward;
pub mod warp;
pub mod waterbend;
pub mod web_slinging;

/// Extension point: the cards and tokens the game's rules bring into the
/// game for an instruction or ability no card names them in (the enum
/// variant `variant` of the type `name`, as `serde` names them), which the
/// game's card table must carry for any card that has it
/// (`CardDefinition::references`). Empty for anything else.
pub(crate) fn brings_in(name: &str, variant: &str) -> &'static [crate::card::OracleId] {
    match (name, variant) {
        // Rules 309.2a / 701.49a: venturing brings in a dungeon.
        ("Effect", "Venture") => dungeon::brought_in_by_venture(),
        // Rules 701.49d / 727.2: so do venturing into Undercity, and the
        // initiative, which has its player do that.
        ("Effect", "VentureIntoUndercity" | "TakeInitiative") => dungeon::UNDERCITY_ONLY,
        // Rule 701.63a: enduring may create a Spirit token.
        ("Effect", "Endure") => endure::BROUGHT_IN,
        _ => &[],
    }
}

/// A triggered ability with no source that a player has through a rule
/// (rules 702.179d, 726.2, 727.2, 729.1), triggering now.
pub(crate) struct InherentTrigger {
    pub controller: PlayerId,
    /// Its name and text, for display.
    pub name: &'static str,
    pub text: &'static str,
    pub effect: crate::effect::Effect,
    /// The object its event was about (`Objects::Triggering`).
    pub object: Option<Target>,
    /// The player its event was about (`PlayerRef::Triggering`).
    pub player: Option<PlayerId>,
}

/// Extension point: the abilities with no source that trigger on `event`
/// (rule 113.8's exceptions), each queued by `engine::triggers::fire`.
pub(crate) fn inherent_triggers(
    s: &GameState,
    event: &crate::event::GameEvent,
) -> Vec<InherentTrigger> {
    let mut found: Vec<InherentTrigger> = speed::inherent_triggers(s, event).into_iter().collect();
    found.extend(initiative::inherent_triggers(s, event));
    found.extend(monarch::inherent_triggers(s, event));
    found.extend(rad_counters::inherent_triggers(s, event));
    found
}

/// Extension point: a keyword ability that is shorthand for an activated
/// ability ("Equip [cost]" means "[cost]: attach ...", rule 702.6a;
/// "Cycling [cost]" means "[cost], discard this card: draw a card",
/// 702.29a), on an object with characteristics `card` (a cost "equal to
/// its mana cost", embalm 702.128a). `None` for anything else. Public so
/// clients (the bindings) list these abilities' targets and costs from the
/// same forms the engine activates.
pub fn activated_form(
    ability: &Ability,
    card: &crate::card::CardDefinition,
) -> Option<ActivatedAbility> {
    equip::activated_form(ability)
        .or_else(|| cycling::activated_form(ability))
        .or_else(|| station::activated_form(ability))
        .or_else(|| embalm::activated_form(ability, card))
        .or_else(|| eternalize::activated_form(ability, card))
        .or_else(|| unearth::activated_form(ability, card))
        .or_else(|| encore::activated_form(ability, card))
        .or_else(|| scavenge::activated_form(ability, card))
        .or_else(|| ninjutsu::activated_form(ability))
        .or_else(|| craft::activated_form(ability))
        .or_else(|| reconfigure::activated_form(ability))
}

/// The activated ability `ability` is (rule 602.1: a keyword that is an
/// activated ability is one too, 602.1a), if it's one, on an object with
/// characteristics `card`.
pub(crate) fn as_activated(
    ability: &Ability,
    card: &crate::card::CardDefinition,
) -> Option<ActivatedAbility> {
    match ability {
        Ability::Activated(a) => Some(a.clone()),
        other => activated_form(other, card),
    }
}

/// Extension point: such a keyword ability functions only while the card
/// is in its owner's hand (rule 702.29a for cycling, 702.49a for ninjutsu).
/// Public for clients, like [`activated_form`].
pub fn functions_only_from_hand(ability: &Ability) -> bool {
    cycling::functions_only_from_hand(ability) || ninjutsu::functions_only_from_hand(ability)
}

/// The keyword `entry` is a triggered ability of (or a copy of one), for
/// "if a [keyword] triggered ability would ..."
/// (`Condition::ResolvingTriggeredAbilityOf`): the keywords a card names so.
pub(crate) fn triggered_keyword(
    entry: &crate::stack::StackEntry,
) -> Option<crate::ability::KeywordAbility> {
    modular::is_modular_trigger(entry).then_some(crate::ability::KeywordAbility::Modular)
}

/// Extension point: a keyword ability's cost replaced by an alternative cost
/// chosen in the payment (rule 118.9), to which additional costs and
/// reductions then apply (118.9d). Returns whether one was used.
pub(crate) fn activation_alternative_cost(
    s: &GameState,
    ability: &Ability,
    form: &mut ActivatedAbility,
    player: PlayerId,
    payment: &Payment,
) -> Result<bool, InvalidAction> {
    equip::alternative_cost(s, ability, form, player, payment)
}

/// Extension point: what reduces the activation cost of `form`, a keyword's
/// ability, depending on its targets or its source: generic mana, and mana
/// written in symbols. The increases come first (rules 602.2b / 601.2f).
pub(crate) fn activation_cost_reductions(
    s: &GameState,
    ability: &Ability,
    form: &ActivatedAbility,
    player: PlayerId,
    source: ObjectId,
    targets: &[Target],
) -> (u32, Option<ManaCost>) {
    (
        equip::activation_cost_reduction(s, ability, player, source, targets),
        power_up::activation_cost_reduction(s, form, source),
    )
}

/// Extension point: how many times `form`, an "activate only once"
/// ability of `source`, may be activated by `player` (1 unless an effect
/// allows more; any number while one lets it be activated as though it
/// hadn't been, rule 702.177b's `exhaust_begun` aside).
pub(crate) fn activations_allowed(
    s: &GameState,
    form: &ActivatedAbility,
    keyword: Option<&Ability>,
    player: PlayerId,
    source: ObjectId,
    exhaust_begun: bool,
) -> u32 {
    if exhaust::as_though_not_activated(s, form, keyword, player, exhaust_begun) {
        return u32::MAX;
    }
    1 + power_up::additional_activations(s, form, source)
}

/// How a mechanic lets a card be cast from where it is (rule 601.3).
pub(crate) struct CastPermission {
    /// Rule 118.9: it may be cast without paying its mana cost.
    pub free: bool,
    /// Rules 601.3 / 118.8: additional costs casting it this way asks for
    /// ("by discarding a card in addition to paying its other costs",
    /// jump-start 702.133a).
    pub additional_costs: Vec<Cost>,
    /// The spell cast this way is exiled instead of put anywhere else any
    /// time it would leave the stack (jump-start 702.133a, as flashback's
    /// 702.34a).
    pub exiled_leaving_stack: bool,
}

impl CastPermission {
    pub(crate) fn new(free: bool) -> CastPermission {
        CastPermission {
            free,
            additional_costs: vec![],
            exiled_leaving_stack: false,
        }
    }
}

/// Extension point: whether a keyword ability or designation lets
/// `player` cast `card` from its current zone with this payment (rule
/// 601.3). `Err` when the mechanic was chosen (flashback's alternative
/// cost) but can't be used; `Ok(None)` when no mechanic allows it.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    // Rule 702.127a: an aftermath half is cast from a graveyard or not at
    // all.
    aftermath::cast_refused(s, card)?;
    if let Some(p) = flashback::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = disturb::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = plot::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = warp::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = mayhem::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = airbend::cast_permission(player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = foretell::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = harmonize::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = escape::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = beam_me_up::cast_permission(s, player, card, payment)? {
        return Ok(Some(p));
    }
    if let Some(p) = jump_start::cast_permission(s, player, card, payment) {
        return Ok(Some(p));
    }
    if let Some(p) = aftermath::cast_permission(s, player, card) {
        return Ok(Some(p));
    }
    offered_cost_permission(s, card, payment)?;
    if let Some(p) = adventure::cast_permission(player, card) {
        return Ok(Some(p));
    }
    if let Some(p) = cast_using(s, player, card, payment) {
        return Ok(Some(p));
    }
    if let Some(p) = speed::cast_permission(s, player, card, payment) {
        return Ok(Some(p));
    }
    Ok(prepare::cast_permission(s, player, card.id))
}

/// Rule 601.3: "you may cast this card from your graveyard using its
/// [keyword] ability" (`Ability::CastFromGraveyardUsing`, e.g. granted with
/// the keyword to the cards in a graveyard): a permission to cast it from
/// there, when cast for that alternative cost. (Warp's is its own.)
fn cast_using(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Option<CastPermission> {
    let alternative = payment.alternative?;
    let allowed = s.in_graveyard_to_play_from(player, card.zone)
        && s.ability_list(card.id)
            .contains(&Ability::CastFromGraveyardUsing(alternative));
    allowed.then_some(CastPermission::new(false))
}

/// Extension point: whether a keyword lets `player` play the land card
/// `card` from its current zone (rule 305.1: from elsewhere than the hand
/// only if an effect allows it).
pub(crate) fn land_play_permission(s: &GameState, player: PlayerId, card: &GameObject) -> bool {
    mayhem::land_play_permission(s, player, card) || adventure::land_play_permission(player, card)
}

/// Extension point: `player` discards `card` from their hand, and a
/// keyword puts it somewhere other than their graveyard (rule 614.1a; it's
/// still discarded): `Some` with the object it became (or `None` if it
/// went nowhere), `None` when no keyword applies.
pub(crate) fn discarded_instead(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
) -> Option<Option<ObjectId>> {
    madness::discard_into_exile(s, player, card)
}

/// Extension point: `card` just became cast (rule 601.2i).
pub(crate) fn became_cast(s: &mut GameState, card: ObjectId) {
    prepare::unprepare_on_cast(s, card);
}

/// Extension point: the cost a keyword's alternative cost puts in place of
/// the mana cost (rule 118.9a), and the parts of it that aren't mana (paid
/// with the spell's additional costs). `abilities` are the card's abilities
/// as it's cast (a granted flashback or warp counts, 613.1f).
pub(crate) fn alternative_cost(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    def: &CardDefinition,
    alternative: AlternativeCost,
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    match alternative {
        AlternativeCost::Flashback => flashback::cost(abilities, def, instance),
        AlternativeCost::Disturb => disturb::cost(def),
        AlternativeCost::MoreThanMeetsTheEye => {
            more_than_meets_the_eye::cost(def).map(|c| (c, vec![]))
        }
        AlternativeCost::Cleave | AlternativeCost::Overload => cleave::cost(s, card, alternative),
        AlternativeCost::Miracle | AlternativeCost::Madness | AlternativeCost::Offered => {
            offered_cost(s, card, def, alternative)
        }
        AlternativeCost::Warp => warp::cost(abilities, def),
        AlternativeCost::Blitz => blitz::cost(abilities, def, instance),
        AlternativeCost::Freerunning => freerunning::cost(s, player, card, abilities, instance),
        AlternativeCost::Dash => dash::cost(abilities, def).map(|c| (c, vec![])),
        AlternativeCost::Mayhem => mayhem::cost(abilities, def),
        AlternativeCost::Airbend => Ok(airbend::cost()),
        AlternativeCost::Foretell => foretell::cost(s, card, def, instance),
        AlternativeCost::Harmonize => harmonize::cost(abilities, def),
        AlternativeCost::Escape => escape::cost(abilities, def, instance),
        // The creature returned is checked with the declared costs.
        AlternativeCost::BeamMeUp => {
            beam_me_up::cost(abilities, def, instance).map(|c| (c, vec![]))
        }
        // The creature returned is checked with the declared costs.
        AlternativeCost::Sneak => sneak::cost(s, player, abilities, instance).map(|c| (c, vec![])),
        AlternativeCost::WebSlinging => web_slinging::cost(abilities).map(|c| (c, vec![])),
        AlternativeCost::Evoke => evoke::cost(abilities, instance),
        // The permanent sacrificed is checked with the declared costs.
        AlternativeCost::Emerge => emerge::cost(abilities, def, instance).map(|c| (c, vec![])),
        AlternativeCost::Impending => impending::cost(abilities).map(|c| (c, vec![])),
        AlternativeCost::Bestow => bestow::cost(abilities),
        AlternativeCost::Mutate => mutate::cost(abilities).map(|c| (c, vec![])),
        // Rules 702.37a / 702.168a: {3}, the card cast face down
        // (`face_down::begin_casting` checked it has the ability).
        AlternativeCost::Morph | AlternativeCost::Disguise => Ok(face_down::cost()),
        _ => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-keyword-alternative-cost"),
        }),
    }
}

/// The alternative cost the resolving effect being decided offers for
/// `card` (`EffectChoice::CastIfAble::cost`), if one does.
pub(crate) fn offered(s: &GameState, card: ObjectId) -> Option<&crate::effect::OfferedCost> {
    match &s.pending {
        Some(crate::state::Decision::EffectChoice {
            choice:
                crate::state::EffectChoice::CastIfAble {
                    card: c,
                    or,
                    cost: Some(cost),
                    ..
                },
            ..
        }) if *c == card || or.contains(&card) => Some(cost),
        _ => None,
    }
}

/// Rule 118.9: the alternative cost a resolving effect offers (miracle's
/// trigger, 702.94a; "by discarding a card rather than paying its mana
/// cost") replaces the mana cost, with its parts that aren't mana, when the
/// card is cast as that effect resolves, and only then.
fn offered_cost(
    s: &GameState,
    card: ObjectId,
    def: &CardDefinition,
    alternative: AlternativeCost,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    offered(s, card)
        .filter(|c| c.alternative == alternative)
        .and_then(|c| {
            // Rules 709.3a / 118.6: the cost of the half or face cast, if it
            // has one.
            let mana = match &c.by_face {
                Some(cost) => cost.for_card(def)?,
                None => c.mana.clone(),
            };
            Some((mana, c.other.clone()))
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-alternative-cost-offered"),
        })
}

/// Rule 107.3a: the least X the player may choose for the alternative cost
/// the resolving effect offers for `card` ("Suspend X—... X can't be 0").
pub(crate) fn offered_min_x(s: &GameState, card: ObjectId) -> u32 {
    offered(s, card).map_or(0, |c| c.min_x)
}

/// Rule 118.9: an effect that lets a card be cast only "by paying [cost]
/// rather than its mana cost" allows no other way for that cast (the card
/// is where it is, so this grants no permission of its own).
fn offered_cost_permission(
    s: &GameState,
    card: &GameObject,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let offering = matches!(
        payment.alternative,
        Some(AlternativeCost::Miracle | AlternativeCost::Madness | AlternativeCost::Offered)
    );
    match offered(s, card.id) {
        Some(c) if payment.alternative != Some(c.alternative) => {
            Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-only-for-named-cost"),
            })
        }
        None if offering => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-alternative-cost-offered"),
        }),
        _ => Ok(()),
    }
}

/// Extension point: whether a keyword's alternative cost chosen in the
/// payment lets `player` cast the spell now, when its card type alone
/// wouldn't (rule 601.3: sneak, "any time you could cast an instant during
/// your declare blockers step", 702.190a).
pub(crate) fn alternative_cost_timing(s: &GameState, player: PlayerId, payment: &Payment) -> bool {
    sneak::window_open(s, player, payment)
}

/// Extension point: keywords' optional additional costs chosen in the
/// payment (rule 118.8), their mana added to `total`. Returns which kicker
/// costs were paid (bit `i` for the `i`-th, rule 702.33f) and the parts of
/// them that aren't mana, paid with the spell's other additional costs.
pub(crate) fn optional_additional_costs(
    s: &GameState,
    def: &CardDefinition,
    abilities: &[Ability],
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<(u32, Vec<crate::ability::Cost>), InvalidAction> {
    offspring::add_costs(def, abilities, payment, total)?;
    let replicated = replicate::add_costs(def, abilities, payment, total)?;
    let repeated = repeatable_cost::add_costs(def, payment, total)?;
    let buyback = buyback::add_costs(s, abilities, payment, total)?;
    let (kicked, mut rest) = kicker::add_costs(def, payment, total)?;
    rest.extend(replicated);
    rest.extend(repeated);
    rest.extend(buyback);
    rest.extend(splice::add_costs(def, total));
    Ok((kicked, rest))
}

/// Extension point: designations a player gets "any time" a condition
/// holds, given as soon as an event happens, before the game checks what
/// the event triggers (rule 702.195c: continuous effects are reapplied
/// first, so they see the designation).
pub(crate) fn designations_before_triggers(s: &mut GameState) {
    storied::grant_enduring_stories(s);
    // Rules 702.131b / 702.131d.
    ascend::grant_citys_blessings(s);
}

/// Extension point: static abilities that give a player a designation "any
/// time" a condition holds (rule 702.195a), and the game's day/night
/// with the permanents that follow it (702.145c-d, 702.145f-g); asked whenever a player would
/// receive priority, with state-based actions, before triggers are checked
/// (702.195c: continuous effects then see the designation).
pub(crate) fn player_designations(s: &mut GameState) {
    storied::grant_enduring_stories(s);
    // Rule 702.131b.
    ascend::grant_citys_blessings(s);
    // Rules 702.145c-d / 702.145f-g: the game's day/night, and the
    // daybound / nightbound permanents that follow it.
    day_night::check(s);
}

/// Extension point: the face a double-faced card enters the battlefield
/// with, from anywhere but the stack, when a keyword decides it (rule
/// 614.1c; otherwise its front face, 712.11): daybound at night (702.145b).
pub(crate) fn entering_face(
    s: &GameState,
    card: std::sync::Arc<crate::card::CardDefinition>,
) -> std::sync::Arc<crate::card::CardDefinition> {
    day_night::entering_face(s, card)
}

/// Extension point: `player` just drew `card` (rule 121.1), which is in
/// their hand.
pub(crate) fn drawn(s: &mut GameState, player: PlayerId, card: ObjectId) {
    miracle::drawn(s, player, card);
}

/// Extension point: `permanent` was just put onto the battlefield from the
/// stack, as the spell it was resolved (rule 608.3g).
pub(crate) fn entered_from_stack(s: &mut GameState, permanent: ObjectId) {
    warp::entered_from_stack(s, permanent);
    blitz::entered_from_stack(s, permanent);
    dash::entered_from_stack(s, permanent);
}

/// Extension point: checks the optional costs to attack a declaration of
/// attackers chooses (rule 508.1g), before anything is paid.
pub(crate) fn check_optional_attack_costs(
    s: &GameState,
    player: PlayerId,
    attackers: &[crate::action::AttackDeclaration],
    enlist: &[crate::action::EnlistDeclaration],
    exert: &[ObjectId],
) -> Result<(), InvalidAction> {
    enlist::check(s, player, attackers, enlist)?;
    exert::check(s, attackers, exert)
}

/// Extension point: pays the optional costs to attack a declaration chose,
/// as part of the total cost to attack (rules 508.1h, 508.1j); returns the
/// linked abilities paying them triggered (607.2h), which the caller
/// queues after the attack triggers.
pub(crate) fn pay_optional_attack_costs(
    s: &mut GameState,
    player: PlayerId,
    enlist: &[crate::action::EnlistDeclaration],
    exert: &[ObjectId],
) -> Result<Vec<crate::state::PendingTrigger>, InvalidAction> {
    let linked = enlist::pay(s, player, enlist)?;
    exert::pay(s, player, exert);
    Ok(linked)
}

/// Extension point: `old` (as it was) just left the battlefield or ceased
/// to exist there; designations tied to it end.
pub(crate) fn left_battlefield(s: &mut GameState, old: &GameObject) {
    prepare::left_battlefield(s, old);
}

/// Extension point: instructions keywords add before an instant's or
/// sorcery's own as it resolves (rule 702.174j: a gift's effect happens
/// first), `spell` being the spell and `card` its characteristics.
pub(crate) fn spell_instructions_before(
    s: &GameState,
    spell: ObjectId,
    card: &CardDefinition,
) -> Vec<crate::effect::Effect> {
    gift::instructions_before(s, spell, card)
}

/// Extension point: instructions keywords add after an instant's or
/// sorcery's own as it resolves (rule 608.2c: it follows its instructions in
/// order), `card` being the spell as it resolves and `controller` its
/// controller. Asked before the resolution is recorded (`spell_resolved`).
pub(crate) fn spell_resolution_instructions(
    s: &GameState,
    spell: ObjectId,
    card: &CardDefinition,
    controller: PlayerId,
) -> Vec<crate::effect::Effect> {
    let mut out = paradigm::instructions_after(s, card, controller);
    out.extend(epic::instructions_after(spell, card));
    out.extend(cipher::instructions_after(s, spell, card));
    out
}

/// Extension point: an instant or sorcery `spell` has finished resolving
/// (rule 608.2n); returns whether a special card rule put it somewhere
/// other than its owner's graveyard (716.3d: an Adventure is exiled;
/// 721.3d: an Omen is shuffled into its owner's library; 702.88a: a spell
/// with rebound cast from its controller's hand is exiled and may be cast
/// again). `exiled_leaving`: it's exiled whenever it leaves the stack
/// (flashback, 702.34a), which takes it anywhere else, so the Omen's
/// shuffle and rebound never happen.
pub(crate) fn resolved_spell_destination(
    s: &mut GameState,
    spell: ObjectId,
    exiled_leaving: bool,
) -> bool {
    adventure::exile_on_resolution(s, spell)
        || (!exiled_leaving && buyback::to_hand_on_resolution(s, spell))
        || (!exiled_leaving && rebound::exile_on_resolution(s, spell))
        || (!exiled_leaving && omen::shuffle_on_resolution(s, spell))
}

/// Extension point: a spell `controller` controls, `card` as it resolves,
/// resolved (rule 608.2 for instants and sorceries, 608.3 for permanent
/// spells).
pub(crate) fn spell_resolved(s: &mut GameState, card: &CardDefinition, controller: PlayerId) {
    paradigm::record_resolution(s, card, controller);
}

/// The optional non-mana additional costs keywords of a spell being cast
/// (with `abilities`, those it has as it's cast, 610.5) declared in the
/// payment (rule 601.2b), checked.
pub(crate) struct DeclaredCosts {
    casualty: Vec<casualty::Paid>,
    teamwork: Option<Vec<ObjectId>>,
    /// The creatures tapped for each instance of conspire paid (702.78b).
    conspire: Vec<Vec<ObjectId>>,
    /// The permanent an alternative cost returns to its owner's hand, and
    /// what it was attacking (sneak, 702.190a-b).
    returned: Option<(ObjectId, Option<AttackTarget>)>,
    /// The opponent a gift is promised to (702.174a).
    gift: Option<PlayerId>,
    /// The creature tapped for a harmonize cost (702.180a-b).
    harmonize: Option<ObjectId>,
    /// The permanent sacrificed for an emerge cost (702.119a-c).
    emerge: Option<ObjectId>,
    /// The permanent sacrificed for offering (702.48a-b).
    offering: Option<ObjectId>,
    /// The offspring costs paid, bit `i` for the `i`-th (702.175b).
    offspring: u32,
    /// Each replicate instance paid: its cost, and how many times
    /// (702.56a-b).
    replicate: Vec<(String, u32)>,
}

/// Extension point: checks the non-mana parts of keywords' additional
/// and alternative costs the payment declares (rules 118.8, 118.9,
/// 601.2b).
pub(crate) fn declared_costs(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    payment: &Payment,
    x: u32,
) -> Result<DeclaredCosts, InvalidAction> {
    Ok(DeclaredCosts {
        casualty: casualty::declared(s, player, abilities, payment, x)?,
        teamwork: teamwork::declared(s, player, abilities, payment)?,
        conspire: conspire::declared(s, player, card, abilities, payment)?,
        returned: returned_for_cost(s, player, card, abilities, payment)?,
        gift: gift::declared(s, player, abilities, payment)?,
        harmonize: harmonize::declared(s, player, payment)?,
        emerge: emerge::declared(s, player, abilities, payment)?,
        offering: offering::declared(s, player, abilities, payment)?,
        offspring: offspring::declared(payment),
        replicate: replicate::paid(s, card, abilities, payment),
    })
}

impl DeclaredCosts {
    /// Rule 107.3a: a casualty X cost was paid, so X was chosen for it.
    pub(crate) fn casualty_x_paid(&self) -> bool {
        self.casualty.iter().any(|p| p.x)
    }
}

/// Extension point: the total cost reduced by what the declared costs
/// reduce it by, once it's determined (rule 601.2f): the power of the
/// creature tapped for harmonize (702.180a), the mana value of the
/// permanent sacrificed for emerge (702.119a), the mana cost of the one
/// sacrificed for offering (702.48a). `x` is the value chosen for X.
pub(crate) fn declared_cost_reductions(
    s: &GameState,
    declared: &DeclaredCosts,
    cost: ManaCost,
    x: u32,
) -> ManaCost {
    let cost = harmonize::reduce(s, declared.harmonize, cost, x);
    let cost = emerge::reduce(s, declared.emerge, cost, x);
    offering::reduce(s, declared.offering, cost, x)
}

/// Whether a permanent may be returned to pay an alternative cost.
type Returnable = fn(&GameState, PlayerId, ObjectId) -> bool;

/// The permanent the payment returns to its owner's hand for its
/// alternative cost: an unblocked attacker for sneak (702.190a), a creature
/// that can be beamed up for beam me up (702.196a-b). Exactly
/// one when that cost asks for it, none otherwise (a return named for
/// another cost, "Kicker—Return a land you control", is that cost's:
/// `engine::costs`, and `casting::cast_spell` refuses one no cost
/// asks for).
fn returned_for_cost(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Option<(ObjectId, Option<AttackTarget>)>, InvalidAction> {
    let named: Vec<ObjectId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Return(id) => Some(*id),
            _ => None,
        })
        .collect();
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    // Rules 702.196a-b: beam me up's creature, judged by the instance used.
    let beam_me_up = |id: ObjectId| {
        beam_me_up::returnable(s, player, card, abilities, payment.alternative_instance, id)
    };
    let (ok, what): (&dyn Fn(ObjectId) -> bool, crate::i18n::Message) = match payment.alternative {
        Some(AlternativeCost::BeamMeUp) => {
            (&beam_me_up, crate::i18n::msg!("errors-return-beam-me-up"))
        }
        Some(AlternativeCost::Sneak) => (
            &|id| sneak::returnable(s, player, id),
            crate::i18n::msg!("errors-return-sneak"),
        ),
        Some(AlternativeCost::WebSlinging) => (
            &|id| web_slinging::returnable(s, player, id),
            crate::i18n::msg!("errors-return-web-slinging"),
        ),
        _ => return Ok(None),
    };
    match named.as_slice() {
        [id] if ok(*id) => Ok(Some((*id, s.object(*id).and_then(|o| o.attacking)))),
        _ => bad(crate::i18n::msg!("errors-return-to-hand", what = what)),
    }
}

/// For clients: the keywords among `abilities` (a card's as it's cast)
/// with an alternative cost, each with the mana it costs and the parts of
/// it that aren't mana (named in the payment like an additional cost's):
/// sneak (702.190a), web-slinging (702.188a), evoke (702.74a), bestow (702.103a). Flashback
/// and miracle are offered where they apply (from the graveyard, as the
/// miracle trigger resolves). Where a card has several evoke or sneak
/// abilities, each is named by its instance (118.9a).
pub fn keyword_alternatives(
    abilities: &[Ability],
) -> Vec<(AlternativeCost, Option<usize>, ManaCost, Vec<Cost>)> {
    let mut found: Vec<(AlternativeCost, Option<usize>, ManaCost, Vec<Cost>)> = abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Evoke(e) => Some((
                AlternativeCost::Evoke,
                None,
                e.cost.clone(),
                e.additional.clone(),
            )),
            Ability::Bestow { cost, additional } => Some((
                AlternativeCost::Bestow,
                None,
                cost.clone(),
                additional.clone(),
            )),
            _ => mana_alternative(a).map(|(alternative, cost)| (alternative, None, cost, vec![])),
        })
        .collect();
    for several in [AlternativeCost::Evoke, AlternativeCost::Sneak] {
        let instances = found.iter_mut().filter(|f| f.0 == several);
        let instances: Vec<_> = instances.collect();
        if instances.len() > 1 {
            for (i, f) in instances.into_iter().enumerate() {
                f.1 = Some(i);
            }
        }
    }
    found
}

/// A keyword's alternative cost that names nothing but mana.
fn mana_alternative(a: &Ability) -> Option<(AlternativeCost, ManaCost)> {
    match a {
        Ability::Sneak(cost) => Some((AlternativeCost::Sneak, cost.clone())),
        Ability::WebSlinging(cost) => Some((AlternativeCost::WebSlinging, cost.clone())),
        Ability::Impending { cost, .. } => Some((AlternativeCost::Impending, cost.clone())),
        Ability::Mutate(cost) => Some((AlternativeCost::Mutate, cost.clone())),
        // Rules 702.37a / 702.168a: cast face down for {3}.
        Ability::Morph { .. } => Some((AlternativeCost::Morph, face_down::cost().0)),
        Ability::Disguise(_) | Ability::DisguiseCostsLess { .. } => {
            Some((AlternativeCost::Disguise, face_down::cost().0))
        }
        _ => None,
    }
}

/// For clients: the permanents `player` could return to its owner's hand
/// to pay `alternative` (sneak: an unblocked attacker, 702.190a); empty
/// when it returns none.
pub fn return_candidates(
    s: &GameState,
    player: PlayerId,
    alternative: AlternativeCost,
) -> Vec<ObjectId> {
    let ok: Returnable = match alternative {
        AlternativeCost::Sneak => sneak::returnable,
        AlternativeCost::WebSlinging => web_slinging::returnable,
        _ => return vec![],
    };
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| ok(s, player, *id))
        .collect()
}

/// Extension point: pays them (rule 601.2h); returns the permanents
/// sacrificed.
pub(crate) fn pay_declared_costs(s: &mut GameState, declared: &DeclaredCosts) -> Vec<ObjectId> {
    teamwork::pay(s, &declared.teamwork);
    if let Some((id, _)) = declared.returned
        && let Some(owner) = s.object(id).map(|o| o.owner)
    {
        s.log(msg!("log-returned-to-hand-as-cost", card = s.name_arg(id)));
        crate::engine::zones::move_object(s, id, crate::zone::Zone::Hand(owner));
    }
    conspire::pay(s, &declared.conspire);
    harmonize::pay(s, declared.harmonize);
    let mut sacrificed = casualty::pay(s, &declared.casualty);
    sacrificed.extend(emerge::pay(s, declared.emerge));
    sacrificed.extend(offering::pay(s, declared.offering));
    sacrificed
}

/// Extension point: `spell` became cast with them paid (rule 601.2i),
/// before its cast triggers are checked.
pub(crate) fn declared_costs_cast(s: &mut GameState, spell: ObjectId, declared: &DeclaredCosts) {
    casualty::became_cast(s, spell, &declared.casualty);
    replicate::became_cast(s, spell, &declared.replicate);
    teamwork::became_cast(s, spell, &declared.teamwork);
    conspire::became_cast(s, spell, &declared.conspire);
    // Rule 702.174k: the gift was promised.
    if let Some(p) = declared.gift
        && let Some(obj) = s.object_mut(spell)
    {
        obj.costs_paid.gift = Some(p);
    }
    // Rule 702.175b: which offspring costs were paid.
    if declared.offspring != 0
        && let Some(obj) = s.object_mut(spell)
    {
        obj.costs_paid.offspring = declared.offspring;
    }
    if let Some((returned, attacking)) = declared.returned
        && let Some(obj) = s.object_mut(spell)
    {
        obj.costs_paid.returned = Some(returned);
        // Rule 702.190b: a permanent spell whose sneak cost was paid enters
        // tapped and attacking what the returned creature was attacking.
        if obj.alternative_cost_paid == Some(AlternativeCost::Sneak) {
            obj.enters_attacking = attacking;
        }
    }
}

/// Extension point: the counters a permanent with these characteristics
/// intrinsically enters with (rule 614.1c: a replacement effect), as
/// `(kind, count)`, each applied like any "enters with" replacement.
/// `obj` is the entering object, for the choices made as it enters.
pub(crate) fn intrinsic_entering_counters(
    obj: &GameObject,
    card: &CardDefinition,
) -> Vec<(CounterKind, u32)> {
    saga::intrinsic_entering_counters(obj, card)
        .into_iter()
        .chain(battle::intrinsic_entering_counters(card))
        .collect()
}

/// Extension point: the permanent's own keyword abilities that modify the
/// counters it would enter with (rules 614.1c, 113.6h), judged by its
/// characteristics as it would exist on the battlefield (614.12) and the
/// counters it would enter with so far (616.2): each as `(index among its
/// abilities, the kind of counter, how the number changes)`.
pub(crate) fn own_entering_counter_modifications(
    obj: &GameObject,
    chars: &CardDefinition,
    entering_with: &std::collections::BTreeMap<&CounterKind, u32>,
) -> Vec<(usize, CounterKind, crate::ability::Instead)> {
    compleated::modification(obj, chars, entering_with)
        .into_iter()
        .collect()
}

/// Extension point: turn-based actions as the active player's precombat
/// main phase begins (rules 505.4, 703.4f), before its "at the beginning
/// of" abilities trigger.
pub(crate) fn precombat_main_actions(s: &mut GameState) {
    saga::add_lore_counters(s);
}

/// Extension point: permanents their controllers sacrifice as a
/// state-based action (rule 704.5), found with the other actions from the
/// same game state (704.3).
pub(crate) fn state_based_sacrifices(s: &GameState) -> Vec<ObjectId> {
    saga::to_sacrifice(s)
}

/// Extension point: turn-based actions as the untap step begins, before
/// the active player untaps anything (rule 502.1: phasing, 702.26a); then
/// rule 502.2's day and night check (732.2).
pub(crate) fn untap_step_begins(s: &mut GameState) {
    phasing::untap_step(s);
    // Rule 502.2: second, day and night (732.2).
    day_night::untap_step(s);
}

/// Extension point: `player`'s turn number `turn` ends (its cleanup step,
/// 514.2), for what lasts "until the end of [their] next turn" but isn't a
/// continuous effect (the phasing restriction "they can't phase in").
pub(crate) fn turn_ended(s: &mut GameState, player: PlayerId, turn: u32) {
    phasing::turn_ended(s, player, turn);
    saddle::turn_ended(s, player, turn);
}

/// The reminder text's spelling of a small number ("two" +1/+1 counters,
/// "three" Warrior tokens).
pub(crate) fn number_word(n: i32) -> String {
    match n {
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        _ => return n.to_string(),
    }
    .to_string()
}
