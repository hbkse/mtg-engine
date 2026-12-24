//! War of the Spark (WAR): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Relentless Advance ----------------------------------------------------------------

/// Relentless Advance: amass Zombies 3, a 3/3 Zombie Army.
#[test]
fn relentless_advance_amasses_three() {
    let s = Scenario::new()
        .hand(P0, &[RELENTLESS_ADVANCE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ADVANCE,
        vec![],
        Payment::from_pool(),
    ));
    let army = s
        .find_on_battlefield_named(P0, "Zombie Army Token")
        .unwrap();
    assert_eq!((s.power(army), s.toughness(army)), (Some(3), Some(3)));
}

// ----- Narset, Parter of Veils -----------------------------------------------------------

/// Narset: the opponent draws only one card a turn; −2 finds a
/// noncreature, nonland card among the top four.
#[test]
fn narset_limits_opponents_draws_and_digs() {
    let draw_two = CardDefinition::sorcery(OracleId::new("test-draw-two"), "Test Draw Two", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_PARTER_OF_VEILS])
        .card_in_hand(P0, draw_two)
        .library(P1, &[FOREST, FOREST])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST, ISLAND, SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Draw Two").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).hand.len(), 1);
    let narset = s.find_on_battlefield(P0, &NARSET_PARTER_OF_VEILS).unwrap();
    let index = s
        .object(narset)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, narset, index, vec![], Payment::from_pool()).unwrap());
    let bolt = s.player(P0).library[1];
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(SWAMP),
        "the rest went to the bottom"
    );
}

// ----- God-Eternal Kefnet ----------------------------------------------------------------

/// God-Eternal Kefnet: the first draw revealed as an instant or sorcery is
/// copied, and the copy costs {2} less (Divination's copy for {U}).
#[test]
fn god_eternal_kefnet_copies_the_revealed_draw() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[GOD_ETERNAL_KEFNET])
        .library(P0, &[DIVINATION, ISLAND, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::RevealDrawn { .. }))
    });
    assert!(option(&s, P0, 0).stack.is_empty(), "not revealed");
    let s = option(&s, P0, 1);
    assert_eq!(s.stack.len(), 1);
    let mut s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_top(&cast_from(&s, P0, copy, vec![], Payment::from_pool()).expect("{U}"));
    assert!(s.find_in_hand(P0, &DIVINATION).is_some(), "the card stays");
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Rescuer Sphinx --------------------------------------------------------------------

/// Rescuer Sphinx: returning a nonland permanent as it enters gives it a
/// +1/+1 counter.
#[test]
fn rescuer_sphinx_returns_a_permanent_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RESCUER_SPHINX])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &RESCUER_SPHINX, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let sphinx = s.find_on_battlefield(P0, &RESCUER_SPHINX).unwrap();
    assert_eq!(
        s.object(sphinx)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Teferi's Time Twist ---------------------------------------------------------------

/// Teferi's Time Twist: the exiled creature returns at the next end step
/// with an additional +1/+1 counter.
#[test]
fn teferis_time_twist_flickers_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TEFERIS_TIME_TWIST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEFERIS_TIME_TWIST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates the planeswalker ability whose text contains `fragment` and resolves it.
fn walker(s: &GameState, walker: ObjectId, fragment: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, walker, fragment);
    settle(&activate(s, P0, walker, i, targets, Payment::from_pool()).unwrap())
}

/// Whether P1 may declare `blocker` blocking `attacker`.
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// P0 attacks P1 with `attacker` and runs to the declare blockers decision.
fn to_blockers(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// P0 attacks `target` with `attacker` unblocked and runs to the first priority in the combat
/// damage step, with the triggers on the stack.
fn hit(s: &GameState, attacker: ObjectId, target: AttackTarget) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_attackers(P0, vec![AttackDeclaration { attacker, target }]).build(),
    );
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// P0 casts Lightning Bolt (in hand, with {R}) at `target` and settles.
fn bolt(s: &GameState, target: Target) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

// ----- Ashiok's Skulker ------------------------------------------------------------------

/// Ashiok's Skulker: {3}{U} makes it unblockable this turn; without it a creature may block.
#[test]
fn ashioks_skulker_cant_be_blocked_once_activated() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOKS_SKULKER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let skulker = s.find_on_battlefield(P0, &ASHIOKS_SKULKER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plain = to_blockers(&s, skulker);
    assert!(can_block(&plain, bear, skulker));

    let i = ability_index(&s, skulker, "can't be blocked");
    let s = settle(&activate(&s, P0, skulker, i, vec![], Payment::from_pool()).unwrap());
    let s = to_blockers(&s, skulker);
    assert!(!can_block(&s, bear, skulker));
}

// ----- Aven Eternal ----------------------------------------------------------------------

/// Aven Eternal: a 2/2 flying Zombie Bird Warrior that amasses Zombies 1.
#[test]
fn aven_eternal_amasses_one() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_ETERNAL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &AVEN_ETERNAL, vec![], Payment::from_pool()));
    let aven = s.find_on_battlefield(P0, &AVEN_ETERNAL).unwrap();
    assert!(s.has_keyword(aven, Keyword::Flying));
    assert_eq!((s.power(aven), s.toughness(aven)), (Some(2), Some(2)));
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!((s.power(army[0]), s.toughness(army[0])), (Some(1), Some(1)));
}

// ----- Bond of Insight -------------------------------------------------------------------

/// Bond of Insight: each player mills four; up to two instant or sorcery cards come back; the
/// spell is exiled.
#[test]
fn bond_of_insight_mills_returns_two_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_INSIGHT])
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, DIVINATION, BEAR_CUB])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BOND_OF_INSIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    // A creature card, or three cards, is refused.
    let try_choose = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(vec![bear]).is_err());
    assert!(try_choose(vec![bolt, shock, divination]).is_err());
    let s = choose(&s, P0, vec![bolt, shock]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &BOND_OF_INSIGHT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Bond of Insight")
    );
}

// ----- Callous Dismissal -----------------------------------------------------------------

/// Callous Dismissal: bounce a nonland permanent, then amass Zombies 1; a land isn't a target.
#[test]
fn callous_dismissal_bounces_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[CALLOUS_DISMISSAL])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CALLOUS_DISMISSAL,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &CALLOUS_DISMISSAL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(named(&s, P0, "Zombie Army Token").len(), 1);
}

// ----- Commence the Endgame --------------------------------------------------------------

/// Commence the Endgame: draw two, then amass Zombies X for the cards in hand.
#[test]
fn commence_the_endgame_amasses_for_the_cards_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[COMMENCE_THE_ENDGAME, FOREST])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &COMMENCE_THE_ENDGAME,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!((s.power(army[0]), s.toughness(army[0])), (Some(3), Some(3)));
}

/// Commence the Endgame can't be countered.
#[test]
fn commence_the_endgame_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[COMMENCE_THE_ENDGAME])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &COMMENCE_THE_ENDGAME, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(named(&s, P0, "Zombie Army Token").len(), 1);
}

// ----- Contentious Plan ------------------------------------------------------------------

/// Contentious Plan: proliferate, then draw a card.
#[test]
fn contentious_plan_proliferates_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CONTENTIOUS_PLAN])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTENTIOUS_PLAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Crush Dissent ---------------------------------------------------------------------

/// P0 casts Bear Cub and P1 answers with Crush Dissent; P0 holds `extra` more green mana.
fn crush_dissent(extra: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[CRUSH_DISSENT])
        .mana(P0, ManaType::Green, 2 + extra)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &CRUSH_DISSENT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// Crush Dissent: not paying counters the spell; amass Zombies 2 either way.
#[test]
fn crush_dissent_counters_unless_paid() {
    let s = crush_dissent(2);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let army = named(&s, P1, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(2));
}

/// Crush Dissent: paying {2} lets the spell resolve.
#[test]
fn crush_dissent_lets_the_spell_resolve_if_paid() {
    let s = crush_dissent(2);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&s, P1, "Zombie Army Token").len(), 1);
}

// ----- Erratic Visionary -----------------------------------------------------------------

/// Erratic Visionary: {1}{U}, {T}: draw a card, then discard a card.
#[test]
fn erratic_visionary_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_VISIONARY])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let visionary = s.find_on_battlefield(P0, &ERRATIC_VISIONARY).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, visionary, "Draw a card");
    let s = settle(&activate(&s, P0, visionary, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Eternal Skylord -------------------------------------------------------------------

/// Eternal Skylord: amass Zombies 2, and Zombie tokens you control (the Army) have flying, but
/// not a nontoken Zombie.
#[test]
fn eternal_skylord_gives_zombie_tokens_flying() {
    let s = Scenario::new()
        .hand(P0, &[ETERNAL_SKYLORD])
        .battlefield(P0, &[NAGA_ETERNAL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let naga = s.find_on_battlefield(P0, &NAGA_ETERNAL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ETERNAL_SKYLORD,
        vec![],
        Payment::from_pool(),
    ));
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(2));
    assert!(s.has_keyword(army[0], Keyword::Flying));
    assert!(!s.has_keyword(naga, Keyword::Flying));
    let skylord = s.find_on_battlefield(P0, &ETERNAL_SKYLORD).unwrap();
    assert!(!s.has_keyword(skylord, Keyword::Flying));
}

// ----- Fblthp, the Lost ------------------------------------------------------------------

/// Fblthp, the Lost cast from hand draws one card.
#[test]
fn fblthp_cast_from_hand_draws_one() {
    let s = Scenario::new()
        .hand(P0, &[FBLTHP_THE_LOST])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FBLTHP_THE_LOST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Fblthp cast from the top of the library (Vizier of the Menagerie) draws two.
#[test]
fn fblthp_cast_from_the_library_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_THE_MENAGERIE, ISLAND, ISLAND])
        .library(P0, &[FBLTHP_THE_LOST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let top = s.player(P0).library[0];
    let s = settle(&cast_from(&s, P0, top, vec![], Payment::tap(&islands)).unwrap());
    assert!(s.find_on_battlefield(P0, &FBLTHP_THE_LOST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Fblthp put onto the battlefield from the library (Chord of Calling) draws two.
#[test]
fn fblthp_entering_from_the_library_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[CHORD_OF_CALLING])
        .library(P0, &[FBLTHP_THE_LOST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let fblthp = find_in_library(&s, P0, &FBLTHP_THE_LOST).unwrap();
    let s = cast_x(&s, P0, &CHORD_OF_CALLING, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![fblthp]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FBLTHP_THE_LOST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Fblthp becoming the target of a spell shuffles it into its owner's library.
#[test]
fn fblthp_shuffles_into_the_library_when_targeted_by_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FBLTHP_THE_LOST])
        .library(P0, &[FOREST; 3])
        .mana(P1, ManaType::Red, 1)
        .build();
    let fblthp = s.find_on_battlefield(P0, &FBLTHP_THE_LOST).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(fblthp)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FBLTHP_THE_LOST).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(find_in_library(&s, P0, &FBLTHP_THE_LOST).is_some());
}

/// Fblthp targeted by an ability (not a spell) stays.
#[test]
fn fblthp_stays_when_targeted_by_an_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[LAW_RUNE_ENFORCER])
        .battlefield(P0, &[FBLTHP_THE_LOST])
        .mana(P1, ManaType::White, 1)
        .build();
    let fblthp = s.find_on_battlefield(P0, &FBLTHP_THE_LOST).unwrap();
    let enforcer = s.find_on_battlefield(P1, &LAW_RUNE_ENFORCER).unwrap();
    let i = ability_index(&s, enforcer, "Tap target creature");
    let s = activate(
        &s,
        P1,
        enforcer,
        i,
        vec![Target::Object(fblthp)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FBLTHP_THE_LOST).is_some());
    assert!(s.object(fblthp).unwrap().tapped);
}

// ----- Flux Channeler --------------------------------------------------------------------

/// Flux Channeler: proliferate on a noncreature spell, not on a creature spell.
#[test]
fn flux_channeler_proliferates_on_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[FLUX_CHANNELER, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(counters(&s, angel), 1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    assert_eq!(counters(&s, angel), 2);
}

// ----- Jace, Wielder of Mysteries --------------------------------------------------------

/// Jace, Wielder of Mysteries +1: the target player mills two, then you draw a card.
#[test]
fn jace_wielder_plus_one_mills_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_WIELDER_OF_MYSTERIES])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 5])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_WIELDER_OF_MYSTERIES)
        .unwrap();
    let s = walker(&s, jace, "+1:", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Jace, Wielder of Mysteries: drawing from an empty library wins the game.
#[test]
fn jace_wielder_wins_when_you_would_draw_from_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_WIELDER_OF_MYSTERIES])
        .library(P0, &[FOREST; 2])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_WIELDER_OF_MYSTERIES)
        .unwrap();
    // Mill your own two cards, then the draw is replaced.
    let s = walker(&s, jace, "+1:", vec![Target::Player(P0)]);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Jace, Wielder of Mysteries −8: draw seven; you win if the library is then empty.
#[test]
fn jace_wielder_minus_eight_wins_with_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_WIELDER_OF_MYSTERIES])
        .counters(P0, &JACE_WIELDER_OF_MYSTERIES, CounterKind::Loyalty, 4)
        .library(P0, &[FOREST; 7])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_WIELDER_OF_MYSTERIES)
        .unwrap();
    let s = walker(&s, jace, "−8:", vec![]);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// Jace, Wielder of Mysteries −8 with cards left in the library doesn't win.
#[test]
fn jace_wielder_minus_eight_does_not_win_with_cards_left() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_WIELDER_OF_MYSTERIES])
        .counters(P0, &JACE_WIELDER_OF_MYSTERIES, CounterKind::Loyalty, 4)
        .library(P0, &[FOREST; 8])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_WIELDER_OF_MYSTERIES)
        .unwrap();
    let s = walker(&s, jace, "−8:", vec![]);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.status, GameStatus::InProgress);
}

// ----- Jace's Triumph --------------------------------------------------------------------

/// Jace's Triumph: two cards, or three if you control a Jace planeswalker (yours only).
#[test]
fn jaces_triumph_draws_three_with_a_jace() {
    let build = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[JACES_TRIUMPH])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .library(P0, &[FOREST; 5])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let draw = |s: &GameState| {
        settle(&cast(s, P0, &JACES_TRIUMPH, vec![], Payment::from_pool()))
            .player(P0)
            .hand
            .len()
    };
    assert_eq!(draw(&build(&[], &[])), 2);
    assert_eq!(draw(&build(&[JACE_ARCANE_STRATEGIST], &[])), 3);
    // An opponent's Jace doesn't count; neither does another planeswalker.
    assert_eq!(draw(&build(&[], &[JACE_ARCANE_STRATEGIST])), 2);
    assert_eq!(draw(&build(&[TEYO_THE_SHIELDMAGE], &[])), 2);
}

// ----- Kasmina, Enigmatic Mentor ---------------------------------------------------------

/// Kasmina: opponents' spells that target your creatures or planeswalkers cost {2} more.
#[test]
fn kasmina_taxes_opposing_spells_targeting_your_permanents() {
    let build = |red: u32| {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .battlefield(P0, &[KASMINA_ENIGMATIC_MENTOR, BEAR_CUB])
            .mana(P1, ManaType::Red, red)
            .build()
    };
    let go = |s: &GameState, target: Target| {
        try_cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
    };
    let s = build(1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let kasmina = s
        .find_on_battlefield(P0, &KASMINA_ENIGMATIC_MENTOR)
        .unwrap();
    assert!(go(&s, Target::Object(bear)).is_err());
    assert!(go(&s, Target::Object(kasmina)).is_err());
    // Not a creature or planeswalker: untaxed.
    assert!(go(&s, Target::Player(P0)).is_ok());
    let s = build(3);
    assert!(go(&s, Target::Object(bear)).is_ok());
    assert!(go(&s, Target::Object(kasmina)).is_ok());
}

/// Kasmina doesn't tax a spell targeting the opponent's own creature.
#[test]
fn kasmina_does_not_tax_spells_targeting_their_own_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KASMINA_ENIGMATIC_MENTOR])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Kasmina −2: a 2/2 Wizard, then loot.
#[test]
fn kasmina_minus_two_makes_a_wizard_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[KASMINA_ENIGMATIC_MENTOR])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let kasmina = s
        .find_on_battlefield(P0, &KASMINA_ENIGMATIC_MENTOR)
        .unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = walker(&s, kasmina, "−2:", vec![]);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(loyalty_of(&s, kasmina), 3);
    let wizards = named(&s, P0, "Wizard Token");
    assert_eq!(wizards.len(), 1);
    assert_eq!(
        (s.power(wizards[0]), s.toughness(wizards[0])),
        (Some(2), Some(2))
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Kasmina's Transmutation -----------------------------------------------------------

/// Kasmina's Transmutation: the enchanted creature loses all abilities and is 1/1.
#[test]
fn kasminas_transmutation_makes_a_creature_a_vanilla_one_one() {
    let s = Scenario::new()
        .hand(P0, &[KASMINAS_TRANSMUTATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &KASMINAS_TRANSMUTATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
}

// ----- Kiora's Dambreaker ----------------------------------------------------------------

/// Kiora's Dambreaker: a 5/6 that proliferates when it enters.
#[test]
fn kioras_dambreaker_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[KIORAS_DAMBREAKER])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KIORAS_DAMBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
    let dambreaker = s.find_on_battlefield(P0, &KIORAS_DAMBREAKER).unwrap();
    assert_eq!(
        (s.power(dambreaker), s.toughness(dambreaker)),
        (Some(5), Some(6))
    );
}

// ----- Lazotep Plating -------------------------------------------------------------------

/// Lazotep Plating: amass Zombies 1; you and your permanents gain hexproof until end of turn.
#[test]
fn lazotep_plating_amasses_and_gives_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[LAZOTEP_PLATING])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LAZOTEP_PLATING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Zombie Army Token").len(), 1);
    assert!(s.player_has_hexproof(P0));
    assert!(!s.player_has_hexproof(P1));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.has_keyword(angel, Keyword::Hexproof));
    let army = named(&s, P0, "Zombie Army Token")[0];
    assert!(s.has_keyword(army, Keyword::Hexproof));
}

// ----- Naga Eternal ----------------------------------------------------------------------

/// Naga Eternal: a vanilla 3/2 Zombie Snake.
#[test]
fn naga_eternal_is_a_vanilla_three_two() {
    let s = Scenario::new().battlefield(P0, &[NAGA_ETERNAL]).build();
    let naga = s.find_on_battlefield(P0, &NAGA_ETERNAL).unwrap();
    assert_eq!((s.power(naga), s.toughness(naga)), (Some(3), Some(2)));
}

// ----- Narset's Reversal -----------------------------------------------------------------

/// Narset's Reversal: copy your instant, then return the original to your hand; the copy
/// resolves.
#[test]
fn narsets_reversal_copies_and_returns_the_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, NARSETS_REVERSAL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &NARSETS_REVERSAL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
}

// ----- No Escape -------------------------------------------------------------------------

/// No Escape: counters a creature spell, exiling it instead, and scries 1.
#[test]
fn no_escape_exiles_a_creature_spell_and_scries() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[NO_ESCAPE])
        .library(P0, &[FOREST, FOREST])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &NO_ESCAPE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Bear Cub")
    );
}

/// No Escape can't target a noncreature spell.
#[test]
fn no_escape_refuses_a_noncreature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[NO_ESCAPE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &NO_ESCAPE,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Silent Submersible ----------------------------------------------------------------

/// Crews Silent Submersible with Bear Cub and attacks `target` with it.
fn submersible_hits(s: &GameState, target: AttackTarget) -> GameState {
    let ship = s.find_on_battlefield(P0, &SILENT_SUBMERSIBLE).unwrap();
    let crew = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(s, ship, "Crew");
    let s = resolve_top(
        &activate(
            s,
            P0,
            ship,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![crew])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    hit(&s, ship, target)
}

/// Silent Submersible: draws when it deals combat damage to a player.
#[test]
fn silent_submersible_draws_on_damaging_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SUBMERSIBLE, BEAR_CUB])
        .library(P0, &[FOREST; 2])
        .build();
    let ship = s.find_on_battlefield(P0, &SILENT_SUBMERSIBLE).unwrap();
    assert_eq!(s.characteristics(ship).unwrap().power, Some(2));
    let s = submersible_hits(&s, AttackTarget::Player(P1));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Silent Submersible: also when it damages a planeswalker.
#[test]
fn silent_submersible_draws_on_damaging_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SUBMERSIBLE, BEAR_CUB])
        .battlefield(P1, &[TEYO_THE_SHIELDMAGE])
        .library(P0, &[FOREST; 2])
        .build();
    let teyo = s.find_on_battlefield(P1, &TEYO_THE_SHIELDMAGE).unwrap();
    let s = submersible_hits(&s, AttackTarget::Planeswalker(teyo));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Sky Theater Strix -----------------------------------------------------------------

/// Sky Theater Strix: +1/+0 for each noncreature spell you cast, not a creature spell.
#[test]
fn sky_theater_strix_grows_with_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[SKY_THEATER_STRIX])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let strix = s.find_on_battlefield(P0, &SKY_THEATER_STRIX).unwrap();
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.power(strix), Some(1));
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(s.power(strix), Some(2));
    assert_eq!(s.toughness(strix), Some(2));
}

// ----- Spellkeeper Weird -----------------------------------------------------------------

/// Spellkeeper Weird: sacrifice to return an instant or sorcery card, not a creature card.
#[test]
fn spellkeeper_weird_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLKEEPER_WEIRD])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let weird = s.find_on_battlefield(P0, &SPELLKEEPER_WEIRD).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, weird, "Return target");
    assert!(
        activate(
            &s,
            P0,
            weird,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            weird,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SPELLKEEPER_WEIRD).is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Stealth Mission -------------------------------------------------------------------

/// Stealth Mission: two counters on your creature, which can't be blocked this turn.
#[test]
fn stealth_mission_counters_and_makes_it_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[STEALTH_MISSION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Only your own creature is a target.
    assert!(
        try_cast(
            &s,
            P0,
            &STEALTH_MISSION,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &STEALTH_MISSION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bear), 2);
    let s = to_blockers(&s, bear);
    assert!(!can_block(&s, angel, bear));
}

// ----- Tamiyo's Epiphany -----------------------------------------------------------------

/// Tamiyo's Epiphany: scry 4, then draw two cards.
#[test]
fn tamiyos_epiphany_scries_four_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_EPIPHANY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &TAMIYOS_EPIPHANY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Thunder Drake ---------------------------------------------------------------------

/// Thunder Drake: a counter on the second spell each turn only.
#[test]
fn thunder_drake_grows_on_the_second_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[THUNDER_DRAKE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let drake = s.find_on_battlefield(P0, &THUNDER_DRAKE).unwrap();
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(counters(&s, drake), 0);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(counters(&s, drake), 1);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(counters(&s, drake), 1);
}

// ----- Jace, Arcane Strategist -----------------------------------------------------------

/// Jace, Arcane Strategist: a counter on a creature when you draw your second card each turn.
#[test]
fn jace_arcane_strategist_counters_on_the_second_draw() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[JACE_ARCANE_STRATEGIST, BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Divination draws two: the second draw triggers once.
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 1);
}

/// Jace, Arcane Strategist +1 draws a card.
#[test]
fn jace_arcane_strategist_plus_one_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCANE_STRATEGIST])
        .library(P0, &[FOREST; 3])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_ARCANE_STRATEGIST).unwrap();
    let s = walker(&s, jace, "+1:", vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(loyalty_of(&s, jace), 5);
}

/// Jace, Arcane Strategist −7: your creatures can't be blocked this turn.
#[test]
fn jace_arcane_strategist_minus_seven_makes_creatures_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_ARCANE_STRATEGIST, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &JACE_ARCANE_STRATEGIST, CounterKind::Loyalty, 3)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_ARCANE_STRATEGIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = walker(&s, jace, "−7:", vec![]);
    let s = to_blockers(&s, bear);
    assert!(!can_block(&s, angel, bear));
}

// ----- Guildpact Informant ---------------------------------------------------------------

/// Guildpact Informant: proliferate on combat damage to a player.
#[test]
fn guildpact_informant_proliferates_on_damaging_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GUILDPACT_INFORMANT, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let informant = s.find_on_battlefield(P0, &GUILDPACT_INFORMANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = hit(&s, informant, AttackTarget::Player(P1));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

/// Guildpact Informant: also on combat damage to a planeswalker.
#[test]
fn guildpact_informant_proliferates_on_damaging_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[GUILDPACT_INFORMANT, BEAR_CUB])
        .battlefield(P1, &[TEYO_THE_SHIELDMAGE])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let informant = s.find_on_battlefield(P0, &GUILDPACT_INFORMANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let teyo = s.find_on_battlefield(P1, &TEYO_THE_SHIELDMAGE).unwrap();
    let s = hit(&s, informant, AttackTarget::Planeswalker(teyo));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Jace's Projection -----------------------------------------------------------------

/// Jace's Projection: a counter for each card you draw.
#[test]
fn jaces_projection_grows_when_you_draw() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[JACES_PROJECTION])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let projection = s.find_on_battlefield(P0, &JACES_PROJECTION).unwrap();
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, projection), 2);
}

/// Jace's Projection: {3}{U} puts a loyalty counter on a Jace planeswalker, not another one.
#[test]
fn jaces_projection_adds_loyalty_to_a_jace() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JACES_PROJECTION,
                JACE_ARCANE_STRATEGIST,
                TEYO_THE_SHIELDMAGE,
            ],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let projection = s.find_on_battlefield(P0, &JACES_PROJECTION).unwrap();
    let jace = s.find_on_battlefield(P0, &JACE_ARCANE_STRATEGIST).unwrap();
    let teyo = s.find_on_battlefield(P0, &TEYO_THE_SHIELDMAGE).unwrap();
    let i = ability_index(&s, projection, "loyalty counter");
    assert!(
        activate(
            &s,
            P0,
            projection,
            i,
            vec![Target::Object(teyo)],
            Payment::from_pool()
        )
        .is_err()
    );
    let before = loyalty_of(&s, jace);
    let s = settle(
        &activate(
            &s,
            P0,
            projection,
            i,
            vec![Target::Object(jace)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(loyalty_of(&s, jace), before + 1);
}

// ----- Jace's Ruse -----------------------------------------------------------------------

/// Jace's Ruse: bounce up to two creatures, then maybe search for Jace, Arcane Strategist.
#[test]
fn jaces_ruse_bounces_two_and_searches() {
    let s = Scenario::new()
        .hand(P0, &[JACES_RUSE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[FOREST, JACE_ARCANE_STRATEGIST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let jace = find_in_library(&s, P0, &JACE_ARCANE_STRATEGIST).unwrap();
    let s = cast(
        &s,
        P0,
        &JACES_RUSE,
        vec![Target::Object(angel), Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    // "You may": yes, library only.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![jace]);
    assert!(s.find_in_hand(P0, &JACE_ARCANE_STRATEGIST).is_some());
}

/// Jace's Ruse with no targets, declining the search.
#[test]
fn jaces_ruse_with_no_targets_and_no_search_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[JACES_RUSE])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, JACE_ARCANE_STRATEGIST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &JACES_RUSE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &JACE_ARCANE_STRATEGIST).is_none());
}
