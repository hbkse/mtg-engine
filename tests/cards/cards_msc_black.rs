//! Behaviour tests for the black Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers ------------------------------------------------------------

/// An ad-hoc {0} instant with these targets and this effect.
fn black_instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-black-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// "Destroy target permanent."
fn black_doom() -> CardDefinition {
    black_instant(
        "Black Doom",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Target creature connives."
fn black_scheme() -> CardDefinition {
    black_instant(
        "Black Scheme",
        vec![TargetSpec::creature()],
        Effect::connive_objects(Objects::Target(0)),
    )
}

/// "Counter target spell."
fn black_counter() -> CardDefinition {
    black_instant(
        "Black Counter",
        vec![TargetSpec::spell()],
        Effect::counter(0),
    )
}

/// An enchantment with "Sacrifice a permanent: Nothing."
fn black_outlet() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-black-outlet"), "Black Outlet", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::permanent())],
                vec![],
                Effect::seq(vec![]),
            )
            .with_text("Sacrifice a permanent: Nothing."),
        )
}

/// Casts the ad-hoc card from `p`'s hand and resolves it alone: what it
/// triggered is left on the stack.
fn black_use(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s
        .find_in_hand_named(p, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    let depth = s.stack.len();
    let s = cast_from(s, p, id, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.stack.len(), depth + 1);
    resolve_top(&s)
}

/// `p` destroys a permanent with "Black Doom" from hand.
fn black_destroy(s: &GameState, p: PlayerId, what: ObjectId) -> GameState {
    black_use(s, p, "Black Doom", vec![Target::Object(what)])
}

/// P0 sacrifices a permanent to "Black Outlet" and that ability resolves.
fn black_sacrifice(s: &GameState, what: ObjectId) -> GameState {
    let outlet = s.find_on_battlefield_named(P0, "Black Outlet").unwrap();
    let s = activate(s, P0, outlet, 0, vec![], sacrificing(what)).unwrap();
    resolve_stack(&s)
}

fn black_count(s: &GameState, p: PlayerId, card: &OracleId) -> usize {
    s.find_all_on_battlefield(p, card).len()
}

fn black_villains(s: &GameState, p: PlayerId) -> usize {
    black_count(s, p, &cards::token_ids::VILLAIN)
}

fn black_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn black_life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

fn black_subtype(s: &GameState, id: ObjectId, subtype: &str) -> bool {
    s.characteristics(id).unwrap().has_subtype(subtype)
}

fn black_try_targets(s: &GameState, targets: Vec<Target>) -> bool {
    let action = GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    apply(s, action, &ApplyFlags::NONE).is_ok()
}

/// Chooses the targets of the trigger being put on the stack, unless the
/// engine already did (a single legal choice).
fn black_target(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

/// The Saga on P0's battlefield getting its `chapter`th lore counter (II or
/// more) at the start of P0's main phase, the chapter ability on the stack
/// or its targets asked for.
fn black_saga_chapter(saga: &OracleId, chapter: u32, scenario: Scenario) -> GameState {
    let s = scenario
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga))
        .counters(P0, saga, CounterKind::lore(), chapter - 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some())
}

/// P0 attacks P1 with `attackers` from the declare attackers decision,
/// nobody blocks, and the game runs to the combat damage step's priority.
fn black_hit(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

fn black_mayhem(sources: Payment) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Mayhem),
        ..sources
    }
}

fn black_at_attack() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

// ----- Age of Ultron --------------------------------------------------------

/// Chapter I: up to one target nonartifact creature the opponent controls.
#[test]
fn age_of_ultron_destroys_up_to_one_nonartifact_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AGE_OF_ULTRON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, MEMNITE])
        .build();
    let own = bf(&s, P0, &GRIZZLY_BEARS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let memnite = bf(&s, P1, &MEMNITE);
    let s = play(&s, P0, &AGE_OF_ULTRON, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(!black_try_targets(&s, vec![Target::Object(memnite)]));
    assert!(!black_try_targets(&s, vec![Target::Object(own)]));
    assert!(!black_try_targets(
        &s,
        vec![Target::Object(bear), Target::Object(angel)]
    ));
    let hit = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(hit.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(hit.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // "Up to one": none.
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(none.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Chapter II: one Robot Villain artifact creature token (one opponent).
#[test]
fn age_of_ultron_makes_a_robot_villain() {
    let s = black_saga_chapter(&AGE_OF_ULTRON, 2, Scenario::new());
    let s = resolve_top(&s);
    assert_eq!(black_count(&s, P0, &cards::token_ids::ROBOT_VILLAIN), 1);
    let robot = bf(&s, P0, &cards::token_ids::ROBOT_VILLAIN);
    assert_eq!(pt(&s, robot), (2, 2));
    assert!(
        s.characteristics(robot)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(black_subtype(&s, robot, "Robot") && black_subtype(&s, robot, "Villain"));
}

/// Chapter III: only artifact creatures you control gain deathtouch (until
/// end of turn) and get a +1/+1 counter; the Saga is then sacrificed.
#[test]
fn age_of_ultron_upgrades_artifact_creatures() {
    let s = black_saga_chapter(
        &AGE_OF_ULTRON,
        3,
        Scenario::new()
            .battlefield(P0, &[MEMNITE, BEAR_CUB, SOL_RING])
            .battlefield(P1, &[MEMNITE]),
    );
    let s = resolve_top(&s);
    let mine = bf(&s, P0, &MEMNITE);
    assert!(s.has_keyword(mine, Keyword::Deathtouch));
    assert_eq!(pt(&s, mine), (2, 2));
    let others = [
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &SOL_RING),
        bf(&s, P1, &MEMNITE),
    ];
    for other in others {
        assert_eq!(black_plus(&s, other), 0);
        assert!(!s.has_keyword(other, Keyword::Deathtouch));
    }
    assert!(s.find_in_graveyard(P0, &AGE_OF_ULTRON).is_some());
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!next.has_keyword(mine, Keyword::Deathtouch));
    assert_eq!(pt(&next, mine), (2, 2));
}

// ----- Armed Assailant ------------------------------------------------------

#[test]
fn armed_assailant_is_better_while_equipped() {
    let s = Scenario::new().battlefield(P0, &[ARMED_ASSAILANT]).build();
    let a = bf(&s, P0, &ARMED_ASSAILANT);
    assert_eq!(pt(&s, a), (1, 3));
    assert!(s.has_keyword(a, Keyword::Deathtouch));
    assert!(!s.has_keyword(a, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[ARMED_ASSAILANT])
        .attached(P0, &LEONIN_SCIMITAR, P0, &ARMED_ASSAILANT)
        .build();
    let a = bf(&s, P0, &ARMED_ASSAILANT);
    assert_eq!(pt(&s, a), (4, 4), "+2/+0, and +1/+1 from the Scimitar");
    assert!(s.has_keyword(a, Keyword::Menace));
}

// ----- Black Widow, Daring Operative ----------------------------------------

#[test]
fn black_widow_daring_operative_mills_three_as_she_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLACK_WIDOW_DARING_OPERATIVE])
        .library(P0, &[FOREST; 5])
        .build();
    let s = play(&s, P0, &BLACK_WIDOW_DARING_OPERATIVE, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// The life lost counts creature cards in your graveyard alone, as it
/// resolves.
#[test]
fn black_widow_daring_operative_drains_for_your_creature_cards() {
    let s = black_at_attack()
        .battlefield(P0, &[BLACK_WIDOW_DARING_OPERATIVE])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let widow = bf(&s, P0, &BLACK_WIDOW_DARING_OPERATIVE);
    assert!(s.has_keyword(widow, Keyword::Menace));
    let s = black_hit(&s, &[widow]);
    assert_eq!(black_life(&s), (20, 17));
    let s = resolve_top(&s);
    assert_eq!(black_life(&s), (20, 15));
}

// ----- Black Widow, Deadly Hunter -------------------------------------------

/// Once for each creature with deathtouch, herself included.
#[test]
fn black_widow_deadly_hunter_draws_for_each_deathtouch_creature() {
    let s = black_at_attack()
        .battlefield(P0, &[BLACK_WIDOW_DEADLY_HUNTER, TYPHOID_RATS, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let attackers = [
        bf(&s, P0, &BLACK_WIDOW_DEADLY_HUNTER),
        bf(&s, P0, &TYPHOID_RATS),
        bf(&s, P0, &BEAR_CUB),
    ];
    let s = black_hit(&s, &attackers);
    assert_eq!(s.stack.len(), 2, "not for the Cub");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(black_life(&s), (18, 14));
}

// ----- Bob, Reluctant HYDRA Agent -------------------------------------------

#[test]
fn bob_returns_and_drains_when_attacking_alone() {
    let s = black_at_attack()
        .battlefield(P0, &[BOB_RELUCTANT_HYDRA_AGENT])
        .build();
    let bob = bf(&s, P0, &BOB_RELUCTANT_HYDRA_AGENT);
    let s = resolve_top(&attack(&s, P0, &[bob], P1));
    assert!(s.find_in_hand(P0, &BOB_RELUCTANT_HYDRA_AGENT).is_some());
    assert!(
        s.find_on_battlefield(P0, &BOB_RELUCTANT_HYDRA_AGENT)
            .is_none()
    );
    assert_eq!(black_life(&s), (22, 18));
}

#[test]
fn bob_stays_when_attacking_with_another() {
    let s = black_at_attack()
        .battlefield(P0, &[BOB_RELUCTANT_HYDRA_AGENT, BEAR_CUB])
        .build();
    let bob = bf(&s, P0, &BOB_RELUCTANT_HYDRA_AGENT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let with = attack(&s, P0, &[bob, bear], P1);
    assert!(with.stack.is_empty());
    let without = attack(&s, P0, &[bear], P1);
    assert!(without.stack.is_empty());
}

/// "If you do": Bob destroyed in response isn't returned (400.7), so nobody
/// loses life.
#[test]
fn bob_drains_nobody_if_he_isnt_returned() {
    let s = black_at_attack()
        .battlefield(P0, &[BOB_RELUCTANT_HYDRA_AGENT])
        .card_in_hand(P0, black_doom())
        .build();
    let bob = bf(&s, P0, &BOB_RELUCTANT_HYDRA_AGENT);
    let s = attack(&s, P0, &[bob], P1);
    let s = resolve_stack(&black_destroy(&s, P0, bob));
    assert!(
        s.find_in_graveyard(P0, &BOB_RELUCTANT_HYDRA_AGENT)
            .is_some()
    );
    assert_eq!(black_life(&s), (20, 20));
}

// ----- Boomerang, Blade Flinger ---------------------------------------------

#[test]
fn boomerang_pings_as_he_attacks() {
    let s = black_at_attack()
        .battlefield(P0, &[BOOMERANG_BLADE_FLINGER])
        .build();
    let b = bf(&s, P0, &BOOMERANG_BLADE_FLINGER);
    let s = resolve_top(&attack(&s, P0, &[b], P1));
    assert_eq!(black_life(&s), (21, 19));
}

// ----- Citizen V, Helmut Zemo -----------------------------------------------

/// His lifelink triggers it too; only your Villains grow.
#[test]
fn citizen_v_grows_your_villains_as_you_gain_life() {
    let s = black_at_attack()
        .battlefield(P0, &[CITIZEN_V_HELMUT_ZEMO, AGENTS_OF_HYDRA, BEAR_CUB])
        .battlefield(P1, &[AGENTS_OF_HYDRA])
        .build();
    let zemo = bf(&s, P0, &CITIZEN_V_HELMUT_ZEMO);
    let s = black_hit(&s, &[zemo]);
    assert_eq!(black_life(&s), (22, 18));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(black_plus(&s, zemo), 1);
    assert_eq!(black_plus(&s, bf(&s, P0, &AGENTS_OF_HYDRA)), 1);
    assert_eq!(black_plus(&s, bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(black_plus(&s, bf(&s, P1, &AGENTS_OF_HYDRA)), 0);
}

// ----- Count Nefaria --------------------------------------------------------

#[test]
fn count_nefaria_costs_less_after_a_sacrifice() {
    let start = || {
        Scenario::new()
            .permanent(P0, black_outlet())
            .hand(P0, &[COUNT_NEFARIA])
            .battlefield(P0, &[FOREST])
            .mana(P0, ManaType::Black, 1)
    };
    let four = start().mana(P0, ManaType::Colorless, 3).build();
    let try_count = |s: &GameState| try_cast(s, P0, &COUNT_NEFARIA, vec![], Payment::from_pool());
    assert!(try_count(&four).is_err());
    // Any permanent will do: a land.
    let s = black_sacrifice(&four, bf(&four, P0, &FOREST));
    let s = resolve_top(&try_count(&s).unwrap());
    let count = bf(&s, P0, &COUNT_NEFARIA);
    assert_eq!(pt(&s, count), (6, 6));
    assert!(s.has_keyword(count, Keyword::Flying));
    // {3} less, no more.
    let three = start().mana(P0, ManaType::Colorless, 2).build();
    let s = black_sacrifice(&three, bf(&three, P0, &FOREST));
    assert!(try_count(&s).is_err());
}

/// A permanent destroyed, not sacrificed, doesn't count.
#[test]
fn count_nefaria_ignores_a_destroyed_permanent() {
    let s = Scenario::new()
        .hand(P0, &[COUNT_NEFARIA])
        .card_in_hand(P0, black_doom())
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = black_destroy(&s, P0, bf(&s, P0, &FOREST));
    assert!(try_cast(&s, P0, &COUNT_NEFARIA, vec![], Payment::from_pool()).is_err());
}

// ----- Criminal Enterprise --------------------------------------------------

#[test]
fn criminal_enterprise_makes_a_villain_and_drains_as_yours_die() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CRIMINAL_ENTERPRISE])
        .card_in_hand(P0, black_doom())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AGENTS_OF_HYDRA])
        .build();
    let s = resolve_top(&play(&s, P0, &CRIMINAL_ENTERPRISE, vec![]));
    assert_eq!(black_villains(&s, P0), 1);
    let villain = bf(&s, P0, &cards::token_ids::VILLAIN);
    assert_eq!(pt(&s, villain), (2, 1));
    assert!(s.has_keyword(villain, Keyword::Menace));
    let dead = black_destroy(&s, P0, villain);
    assert_eq!(dead.stack.len(), 1);
    assert_eq!(black_life(&resolve_top(&dead)), (21, 19));
    // Not a creature that isn't a Villain, nor the opponent's Villain
    // (whose own ability is what's on the stack).
    assert!(
        black_destroy(&s, P0, bf(&s, P0, &BEAR_CUB))
            .stack
            .is_empty()
    );
    let theirs = resolve_stack(&black_destroy(&s, P0, bf(&s, P1, &AGENTS_OF_HYDRA)));
    assert_eq!(black_life(&theirs), (20, 20));
}

// ----- Crimson Cowl, Master of Evil -----------------------------------------

/// Once for however many nontoken Villains attack; a token alone doesn't
/// count, nor does a creature that isn't a Villain.
#[test]
fn crimson_cowl_makes_one_villain_for_nontoken_villains_attacking() {
    let s = black_at_attack()
        .battlefield(
            P0,
            &[CRIMSON_COWL_MASTER_OF_EVIL, AGENTS_OF_HYDRA, BEAR_CUB],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cowl = bf(&s, P0, &CRIMSON_COWL_MASTER_OF_EVIL);
    let agents = bf(&s, P0, &AGENTS_OF_HYDRA);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
    let s = attack(&s, P0, &[cowl, agents], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(black_villains(&s, P0), 1);
    let token = bf(&s, P0, &cards::token_ids::VILLAIN);
    let turn = s.turn.number + 2;
    let s = advance_until(&s, |s| {
        s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(attack(&s, P0, &[token], P1).stack.is_empty());
}

// ----- Doctor Doom, Unrivaled -----------------------------------------------

fn black_doom_unrivaled(library: usize, life: i32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DOCTOR_DOOM_UNRIVALED])
        .unknown_library(P0, library)
        .life(P0, life)
        .build();
    let doom = bf(&s, P0, &DOCTOR_DOOM_UNRIVALED);
    assert!(s.has_keyword(doom, Keyword::Lifelink));
    let i = ability_index(&s, doom, "{T}: You draw");
    resolve_top(&activate(&s, P0, doom, i, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn doctor_doom_draws_and_loses_life() {
    let s = black_doom_unrivaled(2, 20);
    assert!(!s.is_finished());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Drawing the last card wins, even at 0 life, and so does an empty library
/// though no card was drawn.
#[test]
fn doctor_doom_wins_with_an_empty_library() {
    let won = GameStatus::Finished { winner: Some(P0) };
    assert_eq!(black_doom_unrivaled(1, 20).status, won);
    assert_eq!(black_doom_unrivaled(1, 1).status, won);
    assert_eq!(black_doom_unrivaled(0, 20).status, won);
}

// ----- Doom's Servo-Guards --------------------------------------------------

#[test]
fn dooms_servo_guards_gain_two_and_mill_two() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DOOMS_SERVO_GUARDS])
        .library(P0, &[FOREST; 5])
        .build();
    let s = resolve_top(&play(&s, P0, &DOOMS_SERVO_GUARDS, vec![]));
    assert_eq!(black_life(&s), (22, 20));
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

// ----- Doombot Harbinger ----------------------------------------------------

#[test]
fn doombot_harbinger_may_mill_four() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DOOMBOT_HARBINGER])
        .library(P0, &[FOREST; 5])
        .build();
    let s = resolve_top(&play(&s, P0, &DOOMBOT_HARBINGER, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &DOOMBOT_HARBINGER), Keyword::Flying));
    assert_eq!(option(&s, P0, 1).player(P0).graveyard.len(), 4);
    assert_eq!(option(&s, P0, 0).player(P0).graveyard.len(), 0);
}

fn black_harbinger_dies() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DOOMBOT_HARBINGER])
        .graveyard(P0, &[SERRA_ANGEL, BEAR_CUB, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, black_doom())
        .hand(P0, &[CREMATE])
        .unknown_library(P0, 5)
        .build();
    let harbinger = bf(&s, P0, &DOOMBOT_HARBINGER);
    black_destroy(&s, P0, harbinger)
}

#[test]
fn doombot_harbinger_exiles_itself_to_return_a_creature_card() {
    let s = resolve_top(&black_harbinger_dies());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let yes = option(&s, P0, 1);
    exiled(&yes, &DOOMBOT_HARBINGER);
    let theirs = yes.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = yes.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(!black_try_targets(&yes, vec![Target::Object(theirs)]));
    assert!(!black_try_targets(&yes, vec![Target::Object(forest)]));
    let yes = resolve_top(&choose_targets(&yes, P0, vec![Target::Object(angel)]));
    assert!(yes.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &DOOMBOT_HARBINGER).is_some());
    assert!(no.stack.is_empty() && no.pending.is_none());
}

/// "When you do": the card gone from the graveyard in response can't be
/// exiled, so nothing is returned.
#[test]
fn doombot_harbinger_returns_nothing_if_it_cant_be_exiled() {
    let s = black_harbinger_dies();
    let card = s.find_in_graveyard(P0, &DOOMBOT_HARBINGER).unwrap();
    let s = cast(
        &s,
        P0,
        &CREMATE,
        vec![Target::Object(card)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

// ----- Endless Ranks of HYDRA -----------------------------------------------

/// One Villain (one opponent); with no commander, nothing returns it.
#[test]
fn endless_ranks_of_hydra_makes_a_villain() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ENDLESS_RANKS_OF_HYDRA, BOB_RELUCTANT_HYDRA_AGENT])
        .build();
    let s = play(&s, P0, &ENDLESS_RANKS_OF_HYDRA, vec![]);
    assert_eq!(black_villains(&s, P0), 1);
    let s = play(&s, P0, &BOB_RELUCTANT_HYDRA_AGENT, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &ENDLESS_RANKS_OF_HYDRA).is_some());
}

// ----- Fixer, Techno Terror -------------------------------------------------

#[test]
fn fixer_draws_only_after_an_artifact_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[FIXER_TECHNO_TERROR, SOL_RING])
        .hand(P0, &[MEMNITE])
        .unknown_library(P0, 3)
        .build();
    let draw = |s: &GameState| use_ability(s, P0, &FIXER_TECHNO_TERROR, "Draw a card", vec![]);
    assert!(draw(&s).is_err());
    let s = play(&s, P0, &MEMNITE, vec![]);
    let s = draw(&s).unwrap();
    assert_eq!(s.player(P0).life, 18, "a cost");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// An artifact that entered under the opponent's control doesn't count.
#[test]
fn fixer_ignores_an_opponents_artifact() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIXER_TECHNO_TERROR])
        .hand(P1, &[MEMNITE])
        .unknown_library(P0, 3)
        .build();
    let s = play(&s, P1, &MEMNITE, vec![]);
    let s = act(&s, GameAction::pass(P1));
    assert!(use_ability(&s, P0, &FIXER_TECHNO_TERROR, "Draw a card", vec![]).is_err());
}

// ----- Green Goblin, Back for More ------------------------------------------

#[test]
fn green_goblin_may_discard_to_make_the_opponent_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[GREEN_GOBLIN_BACK_FOR_MORE])
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[SWAMP, PLAINS])
        .build();
    let goblin = bf(&s, P0, &GREEN_GOBLIN_BACK_FOR_MORE);
    assert!(s.has_keyword(goblin, Keyword::Flying) && s.has_keyword(goblin, Keyword::Menace));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    let swamp = yes.find_in_hand(P1, &SWAMP).unwrap();
    let yes = choose(&yes, P1, vec![swamp]);
    assert!(yes.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(yes.player(P1).hand.len(), 1);
    let no = choose(&s, P0, vec![]);
    assert_eq!((no.player(P0).hand.len(), no.player(P1).hand.len()), (2, 2));
    assert!(no.pending.is_none());
}

/// Mayhem: castable from the graveyard only if it was discarded this turn.
#[test]
fn green_goblin_comes_back_with_mayhem() {
    let s = plenty(Scenario::new(), P0)
        .permanent(P0, discarder())
        .hand(P0, &[GREEN_GOBLIN_BACK_FOR_MORE])
        .build();
    let card = s.find_in_hand(P0, &GREEN_GOBLIN_BACK_FOR_MORE).unwrap();
    let s = discard_for_life(&s, card);
    let card = s
        .find_in_graveyard(P0, &GREEN_GOBLIN_BACK_FOR_MORE)
        .unwrap();
    let s = cast_from(&s, P0, card, vec![], black_mayhem(Payment::from_pool())).unwrap();
    assert!(
        resolve_top(&s)
            .find_on_battlefield(P0, &GREEN_GOBLIN_BACK_FOR_MORE)
            .is_some()
    );
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[GREEN_GOBLIN_BACK_FOR_MORE])
        .build();
    let card = s
        .find_in_graveyard(P0, &GREEN_GOBLIN_BACK_FOR_MORE)
        .unwrap();
    assert!(cast_from(&s, P0, card, vec![], black_mayhem(Payment::from_pool())).is_err());
}

// ----- Grim Reaper's Scythe -------------------------------------------------

fn black_scythe(creatures: &[OracleId]) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[GRIM_REAPERS_SCYTHE])
        .battlefield(P0, creatures)
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
}

fn black_reap(s: &GameState, sacrificed: &[ObjectId]) -> Result<GameState, InvalidAction> {
    let scythe = bf(s, P0, &GRIM_REAPERS_SCYTHE);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(s, scythe, "finality");
    let payment = Payment {
        additional: sacrificed
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    activate(s, P0, scythe, i, vec![Target::Object(angel)], payment)
}

/// Two different creatures are sacrificed; the creature returns with a
/// finality counter, is exiled as it would die, and its leaving the
/// graveyard makes a Zombie.
#[test]
fn grim_reapers_scythe_reanimates_for_two_creatures() {
    let s = black_scythe(&[BEAR_CUB, GRIZZLY_BEARS])
        .card_in_hand(P0, black_doom())
        .build();
    let (a, b) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(black_reap(&s, &[a]).is_err());
    assert!(black_reap(&s, &[a, a]).is_err());
    let s = resolve_top(&black_reap(&s, &[a, b]).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let finality = s.object(angel).unwrap().counter(&CounterKind::finality());
    assert_eq!(finality, 1);
    let s = resolve_stack(&s);
    assert_eq!(black_count(&s, P0, &cards::token_ids::ZOMBIE_2_2_BLACK), 1);
    let s = black_destroy(&s, P0, angel);
    exiled(&s, &SERRA_ANGEL);
}

/// "Activate only as a sorcery."
#[test]
fn grim_reapers_scythe_works_at_sorcery_speed() {
    let s = black_scythe(&[BEAR_CUB, GRIZZLY_BEARS])
        .step(Step::End)
        .build();
    let (a, b) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(black_reap(&s, &[a, b]).is_err());
}

fn black_crypt(graveyard: &[OracleId], whose: PlayerId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_REAPERS_SCYTHE, TORMODS_CRYPT])
        .graveyard(whose, graveyard)
        .build();
    let crypt = bf(&s, P0, &TORMODS_CRYPT);
    let i = ability_index(&s, crypt, "Exile target player");
    let target = vec![Target::Player(whose)];
    let s = activate(&s, P0, crypt, i, target, Payment::from_pool()).unwrap();
    resolve_stack(&s)
}

/// "One or more": one Zombie for creature cards leaving at once; none for
/// other cards or another graveyard.
#[test]
fn grim_reapers_scythe_makes_one_zombie_for_cards_leaving_together() {
    let zombies = |s: &GameState| black_count(s, P0, &cards::token_ids::ZOMBIE_2_2_BLACK);
    assert_eq!(zombies(&black_crypt(&[BEAR_CUB, SERRA_ANGEL], P0)), 1);
    assert_eq!(zombies(&black_crypt(&[FOREST, OPT], P0)), 0);
    assert_eq!(zombies(&black_crypt(&[BEAR_CUB], P1)), 0);
}

// ----- HYDRA Disintegrator --------------------------------------------------

#[test]
fn hydra_disintegrator_arms_a_villain() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HYDRA_DISINTEGRATOR])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&play(&s, P0, &HYDRA_DISINTEGRATOR, vec![]));
    let villain = bf(&s, P0, &cards::token_ids::VILLAIN);
    assert_eq!(pt(&s, villain), (5, 4));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = use_ability(
        &s,
        P0,
        &HYDRA_DISINTEGRATOR,
        "Equip",
        vec![Target::Object(bear)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (5, 5));
    assert_eq!(pt(&s, villain), (2, 1));
}

// ----- Infernal Rebirth -----------------------------------------------------

#[test]
fn infernal_rebirth_returns_one_or_two_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INFERNAL_REBIRTH])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = Target::Object(s.find_in_graveyard(P0, &BEAR_CUB).unwrap());
    let angel = Target::Object(s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap());
    let forest = Target::Object(s.find_in_graveyard(P0, &FOREST).unwrap());
    let theirs = Target::Object(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap());
    let go =
        |targets: Vec<Target>| try_cast(&s, P0, &INFERNAL_REBIRTH, targets, Payment::from_pool());
    assert!(go(vec![]).is_err());
    assert!(go(vec![forest]).is_err());
    assert!(go(vec![theirs]).is_err());
    assert!(go(vec![bear, bear]).is_err());
    let one = resolve_top(&go(vec![angel]).unwrap());
    assert_eq!(one.player(P0).hand.len(), 1);
    assert!(one.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let two = resolve_top(&go(vec![bear, angel]).unwrap());
    assert_eq!(two.player(P0).hand.len(), 2);
}

#[test]
fn infernal_rebirth_basic_landcycles() {
    let s = Scenario::new()
        .hand(P0, &[INFERNAL_REBIRTH])
        .library(P0, &[BEAR_CUB, SWAMP, VILLAINOUS_HIDEOUT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &INFERNAL_REBIRTH).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &INFERNAL_REBIRTH).is_some());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

// ----- Iron Monger, Sadistic Tycoon -----------------------------------------

/// Any creature you control conniving counts, Villain or not; each of your
/// Villains gets a counter, himself included.
#[test]
fn iron_monger_grows_villains_as_your_creatures_connive() {
    let start = || {
        Scenario::new()
            .battlefield(
                P0,
                &[IRON_MONGER_SADISTIC_TYCOON, AGENTS_OF_HYDRA, BEAR_CUB],
            )
            .battlefield(P1, &[AGENTS_OF_HYDRA])
            .card_in_hand(P0, black_scheme())
            .library(P0, &[FOREST; 2])
            .library(P1, &[FOREST; 2])
            .build()
    };
    let s = start();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = black_use(&s, P0, "Black Scheme", vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(black_plus(&s, bear), 0, "a land was discarded");
    assert_eq!(black_plus(&s, bf(&s, P0, &IRON_MONGER_SADISTIC_TYCOON)), 1);
    assert_eq!(black_plus(&s, bf(&s, P0, &AGENTS_OF_HYDRA)), 1);
    assert_eq!(black_plus(&s, bf(&s, P1, &AGENTS_OF_HYDRA)), 0);
    let s = start();
    let theirs = bf(&s, P1, &AGENTS_OF_HYDRA);
    let s = black_use(&s, P0, "Black Scheme", vec![Target::Object(theirs)]);
    assert!(s.stack.is_empty(), "the opponent's creature connived");
}

// ----- Kingpin, Wilson Fisk -------------------------------------------------

#[test]
fn kingpin_makes_two_treasures_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KINGPIN_WILSON_FISK, BEAR_CUB, GRIZZLY_BEARS, FOREST])
        .permanent(P0, black_outlet())
        .build();
    let treasures = |s: &GameState| black_count(s, P0, &cards::token_ids::TREASURE);
    let s = black_sacrifice(&s, bf(&s, P0, &FOREST));
    assert_eq!(treasures(&s), 0, "a land isn't a creature");
    let s = black_sacrifice(&s, bf(&s, P0, &BEAR_CUB));
    assert_eq!(treasures(&s), 2);
    let s = black_sacrifice(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(treasures(&s), 2, "only once each turn");
}

/// Sacrificing Kingpin himself counts; a creature destroyed doesn't, nor
/// does one the opponent sacrifices.
#[test]
fn kingpin_sees_his_own_sacrifice_only() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KINGPIN_WILSON_FISK, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, black_outlet())
        .card_in_hand(P0, black_doom())
        .hand(P0, &[ULTIMO_CIVILIZATIONS_END])
        .build();
    let treasures = |s: &GameState| black_count(s, P0, &cards::token_ids::TREASURE);
    let s = black_destroy(&s, P0, bf(&s, P0, &BEAR_CUB));
    assert!(s.stack.is_empty());
    let s = resolve_top(&play(&s, P0, &ULTIMO_CIVILIZATIONS_END, vec![]));
    assert_eq!(black_count(&s, P1, &BEAR_CUB), 0);
    assert!(s.stack.is_empty());
    let s = black_sacrifice(&s, bf(&s, P0, &KINGPIN_WILSON_FISK));
    assert_eq!(treasures(&s), 2);
}

// ----- Klaw, Master of Sound ------------------------------------------------

/// The exiled card may be played with mana of any type, and playing it from
/// exile gives Klaw indestructible until end of turn.
#[test]
fn klaw_plays_the_exiled_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KLAW_MASTER_OF_SOUND, SWAMP, SWAMP])
        .library(P1, &[BEAR_CUB, FOREST, FOREST])
        .unknown_library(P0, 3)
        .build();
    let klaw = bf(&s, P0, &KLAW_MASTER_OF_SOUND);
    let s = resolve_top(&hit_unblocked(&s, klaw));
    let card = exiled(&s, &BEAR_CUB);
    assert!(s.object(card).unwrap().face_down);
    assert_eq!(s.player(P1).library.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&swamps)).unwrap();
    assert!(!s.has_keyword(klaw, Keyword::Indestructible));
    let s = resolve_top(&s);
    assert!(s.has_keyword(klaw, Keyword::Indestructible));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!next.has_keyword(klaw, Keyword::Indestructible));
}

/// A land played from exile is a card played from exile; a card from hand
/// isn't. The permission lasts while the card stays exiled.
#[test]
fn klaw_plays_an_exiled_land_on_a_later_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KLAW_MASTER_OF_SOUND])
        .hand(P0, &[MEMNITE])
        .library(P1, &[ISLAND, FOREST, FOREST])
        .unknown_library(P0, 3)
        .build();
    let klaw = bf(&s, P0, &KLAW_MASTER_OF_SOUND);
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "from hand: no trigger");
    let s = resolve_top(&hit_unblocked(&resolve_top(&s), klaw));
    let turn = s.turn.number + 2;
    let s = advance_until(&s, |s| {
        s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let card = exiled(&s, &ISLAND);
    let s = act(&s, GameAction::play_land(P0, card).build());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.has_keyword(klaw, Keyword::Indestructible));
}

// ----- M.O.D.O.K., Evil Intellect -------------------------------------------

/// A runtime instant giving the opponent a creature token.
fn black_gift() -> CardDefinition {
    let token = CardDefinition::creature_token("Black Dupe", &[], &["Clone"], 1, 1);
    black_instant(
        "Black Gift",
        vec![],
        Effect::create_tokens_for(PlayerRef::EachOpponent, token, Amount::Fixed(1)),
    )
}

/// The second card drawn each turn, not the first or third; the opponent
/// chooses among nontoken creatures.
#[test]
fn modok_makes_the_opponent_sacrifice_on_the_second_draw() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[M_O_D_O_K_EVIL_INTELLECT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .card_in_hand(P0, black_gift())
        .hand(P0, &[DIVINATION, CREMATE])
        .graveyard(P1, &[FOREST])
        .unknown_library(P0, 6)
        .build();
    let s = black_use(&s, P0, "Black Gift", vec![]);
    let token = *s
        .permanents_controlled_by(P1)
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = play(&s, P0, &CREMATE, vec![Target::Object(forest)]);
    assert!(s.stack.is_empty(), "the first card");
    // The second card and the third.
    let s = play(&s, P0, &DIVINATION, vec![]);
    let s = black_target(&s, Target::Player(P1));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let sacrifice = |id: ObjectId| {
        let action = GameAction::ChooseObjects {
            player: P1,
            objects: vec![id],
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(sacrifice(token).is_err());
    let s = sacrifice(bf(&s, P1, &BEAR_CUB)).unwrap();
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- MACH-1, Swooping Scoundrel -------------------------------------------

/// Entering and gaining life share the once-a-turn limit.
#[test]
fn mach_1_surveils_once_each_turn() {
    let s = plenty(Scenario::new(), P0)
        .permanent(P0, discarder())
        .hand(P0, &[MACH_1_SWOOPING_SCOUNDREL, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .build();
    let s = resolve_top(&play(&s, P0, &MACH_1_SWOOPING_SCOUNDREL, vec![]));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let s = discard_for_life(&s, s.find_in_hand(P0, &FOREST).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn mach_1_surveils_as_you_gain_life() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[MACH_1_SWOOPING_SCOUNDREL])
        .hand(P0, &[FOREST, PLAINS])
        .library(P0, &[ISLAND, SWAMP])
        .build();
    let s = discard_for_life(&s, s.find_in_hand(P0, &FOREST).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).library.len(), 2);
    let s = discard_for_life(&s, s.find_in_hand(P0, &PLAINS).unwrap());
    assert!(s.stack.is_empty(), "only once each turn");
}

// ----- Madame Hydra, Reanimated ---------------------------------------------

#[test]
fn madame_hydra_grows_with_your_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MADAME_HYDRA_REANIMATED])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST])
        .build();
    let s = play(&s, P0, &MADAME_HYDRA_REANIMATED, vec![]);
    let hydra = bf(&s, P0, &MADAME_HYDRA_REANIMATED);
    assert_eq!(pt(&s, hydra), (3, 3));
    assert!(s.has_keyword(hydra, Keyword::Menace));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(pt(&s, hydra), (4, 4));
}

#[test]
fn madame_hydra_mills_as_she_attacks() {
    let s = black_at_attack()
        .battlefield(P0, &[MADAME_HYDRA_REANIMATED])
        .library(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .build();
    let hydra = bf(&s, P0, &MADAME_HYDRA_REANIMATED);
    let s = resolve_top(&attack(&s, P0, &[hydra], P1));
    assert_eq!(pt(&s, hydra), (4, 4));
}

// ----- Minion Missile -------------------------------------------------------

#[test]
fn minion_missile_needs_a_sacrifice_or_a_discard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MINION_MISSILE, OPT])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let go = |additional: Vec<AdditionalCost>| {
        let payment = Payment {
            additional,
            ..Payment::from_pool()
        };
        try_cast(
            &s,
            P0,
            &MINION_MISSILE,
            vec![Target::Object(angel)],
            payment,
        )
    };
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    assert!(go(vec![]).is_err());
    assert!(go(vec![AdditionalCost::Sacrifice(bf(&s, P0, &FOREST))]).is_err());
    assert!(go(vec![AdditionalCost::Sacrifice(bf(&s, P1, &GRIZZLY_BEARS))]).is_err());
    for cost in [
        AdditionalCost::Sacrifice(bf(&s, P0, &BEAR_CUB)),
        AdditionalCost::Discard(opt),
    ] {
        let s = resolve_top(&go(vec![cost]).unwrap());
        assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
        assert_eq!(black_life(&s), (20, 18));
    }
}

/// "That creature's controller" may be you.
#[test]
fn minion_missile_hurts_the_creatures_controller() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MINION_MISSILE, OPT])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, &OPT).unwrap())],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &MINION_MISSILE, vec![Target::Object(bear)], payment);
    assert_eq!(black_life(&resolve_top(&s)), (18, 20));
}

// ----- Minotaur, Roxxon CEO -------------------------------------------------

/// Any player's nontoken creature, or Minotaur himself; not a token.
#[test]
fn minotaur_makes_a_villain_for_each_nontoken_creature_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_ROXXON_CEO, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, black_doom())
        .card_in_hand(P0, black_doom())
        .build();
    for owner in [P0, P1] {
        let dead = resolve_top(&black_destroy(&s, P0, bf(&s, owner, &BEAR_CUB)));
        assert_eq!(black_villains(&dead, P0), 1);
        let token = bf(&dead, P0, &cards::token_ids::VILLAIN);
        assert!(black_destroy(&dead, P0, token).stack.is_empty());
    }
    let s = resolve_top(&black_destroy(&s, P0, bf(&s, P0, &MINOTAUR_ROXXON_CEO)));
    assert_eq!(black_villains(&s, P0), 1);
}

// ----- Origin of Black Widow ------------------------------------------------

#[test]
fn origin_of_black_widow_makes_the_opponent_sacrifice() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ORIGIN_OF_BLACK_WIDOW])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let s = resolve_top(&play(&s, P0, &ORIGIN_OF_BLACK_WIDOW, vec![]));
    let s = choose(&s, P1, vec![bf(&s, P1, &BEAR_CUB)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn origin_of_black_widow_gives_deathtouch_then_drains() {
    let s = black_saga_chapter(
        &ORIGIN_OF_BLACK_WIDOW,
        2,
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    );
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Deathtouch));
    let s = black_saga_chapter(
        &ORIGIN_OF_BLACK_WIDOW,
        3,
        Scenario::new()
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[BEAR_CUB, SERRA_ANGEL, FOREST]),
    );
    let s = resolve_top(&s);
    assert_eq!(black_life(&s), (20, 18));
    assert!(s.find_in_graveyard(P0, &ORIGIN_OF_BLACK_WIDOW).is_some());
}

// ----- Radioactive Man ------------------------------------------------------

#[test]
fn radioactive_man_halves_life_rounded_up() {
    let s = black_at_attack()
        .battlefield(P0, &[RADIOACTIVE_MAN])
        .build();
    let s = black_hit(&s, &[bf(&s, P0, &RADIOACTIVE_MAN)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(black_life(&resolve_top(&s)), (20, 8), "loses 9 of 17");
}

// ----- Sadistic Slash -------------------------------------------------------

#[test]
fn sadistic_slash_shrinks_from_hand_and_for_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SADISTIC_SLASH])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let angel = vec![Target::Object(bf(&s, P1, &SERRA_ANGEL))];
    let normal = cast(
        &s,
        P0,
        &SADISTIC_SLASH,
        angel.clone(),
        Payment::tap(&swamps),
    );
    assert_eq!(black_count(&resolve_top(&normal), P1, &SERRA_ANGEL), 0);
    let s = discard_for_life(&s, s.find_in_hand(P0, &SADISTIC_SLASH).unwrap());
    let card = s.find_in_graveyard(P0, &SADISTIC_SLASH).unwrap();
    let two = black_mayhem(Payment::tap(&swamps[..2]));
    let s = resolve_top(&cast_from(&s, P0, card, angel, two).unwrap());
    assert_eq!(black_count(&s, P1, &SERRA_ANGEL), 0);
    assert_eq!(black_count(&s, P1, &BEAR_CUB), 1);
}

// ----- Songbird, Sonic Screamer ---------------------------------------------

#[test]
fn songbird_discards_to_fly() {
    let s = Scenario::new()
        .battlefield(P0, &[SONGBIRD_SONIC_SCREAMER])
        .hand(P0, &[FOREST])
        .unknown_library(P1, 2)
        .build();
    let songbird = bf(&s, P0, &SONGBIRD_SONIC_SCREAMER);
    assert!(s.has_keyword(songbird, Keyword::Lifelink));
    assert!(!s.has_keyword(songbird, Keyword::Flying));
    let i = ability_index(&s, songbird, "Discard a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, songbird, i, vec![], payment).unwrap());
    assert!(s.has_keyword(songbird, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!next.has_keyword(songbird, Keyword::Flying));
}

// ----- Thanos, Death's Consort ----------------------------------------------

#[test]
fn thanos_grows_as_any_other_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[THANOS_DEATHS_CONSORT, BEAR_CUB, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, black_doom())
        .card_in_hand(P0, black_doom())
        .card_in_hand(P0, black_doom())
        .build();
    let thanos = bf(&s, P0, &THANOS_DEATHS_CONSORT);
    assert!(s.has_keyword(thanos, Keyword::Lifelink));
    let s = resolve_top(&black_destroy(&s, P0, bf(&s, P0, &BEAR_CUB)));
    let s = resolve_top(&black_destroy(&s, P0, bf(&s, P1, &BEAR_CUB)));
    assert_eq!(pt(&s, thanos), (5, 5));
    let land = black_destroy(&s, P0, bf(&s, P0, &FOREST));
    assert!(land.stack.is_empty());
    assert!(black_destroy(&s, P0, thanos).stack.is_empty());
}

// ----- The Frightful Four ---------------------------------------------------

/// The first noncreature spell, whatever creature spells came before; the
/// second noncreature spell and your own don't count.
#[test]
fn the_frightful_four_punish_the_first_noncreature_spell() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[THE_FRIGHTFUL_FOUR])
        .hand(P1, &[BEAR_CUB, DIVINATION, OPT])
        .unknown_library(P1, 6)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &THE_FRIGHTFUL_FOUR), Keyword::Menace));
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(black_life(&s), (20, 17), "Divination's mana value is 3");
    let s = resolve_top(&s);
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FRIGHTFUL_FOUR])
        .hand(P0, &[DIVINATION])
        .build();
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Titanium Man ---------------------------------------------------------

#[test]
fn titanium_man_flies_or_shoots() {
    let s = black_at_attack()
        .battlefield(P0, &[TITANIUM_MAN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let man = bf(&s, P0, &TITANIUM_MAN);
    let s = attack(&s, P0, &[man], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let flying = resolve_top(&option(&s, P0, 0));
    assert!(flying.has_keyword(man, Keyword::Flying));
    let shoot = option(&s, P0, 1);
    let at_player = resolve_top(&choose_targets(&shoot, P0, vec![Target::Player(P1)]));
    assert_eq!(black_life(&at_player), (20, 19));
    assert!(!at_player.has_keyword(man, Keyword::Flying));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let at_lions = resolve_top(&choose_targets(&shoot, P0, vec![Target::Object(lions)]));
    assert_eq!(black_count(&at_lions, P1, &SAVANNAH_LIONS), 0);
}

// ----- Ultimo, Civilization's End -------------------------------------------

#[test]
fn ultimo_edicts_as_he_enters_or_is_discarded() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ULTIMO_CIVILIZATIONS_END])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let check = |s: &GameState| {
        let s = choose(s, P1, vec![bear]);
        assert_eq!(black_count(&s, P1, &BEAR_CUB), 0);
        assert_eq!(black_count(&s, P1, &SERRA_ANGEL), 1);
        assert_eq!(black_count(&s, P0, &GRIZZLY_BEARS), 1);
    };
    let entered = resolve_top(&play(&s, P0, &ULTIMO_CIVILIZATIONS_END, vec![]));
    assert!(entered.has_keyword(bf(&entered, P0, &ULTIMO_CIVILIZATIONS_END), Keyword::Menace));
    check(&entered);
    let card = s.find_in_hand(P0, &ULTIMO_CIVILIZATIONS_END).unwrap();
    let i = ability_index(&s, card, "Discard this card");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &ULTIMO_CIVILIZATIONS_END).is_some());
    check(&resolve_top(&s));
}

// ----- Ultron the Annihilator -----------------------------------------------

#[test]
fn ultron_the_annihilator_makes_a_robot_entering_and_attacking() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ULTRON_THE_ANNIHILATOR])
        .build();
    let robots = |s: &GameState| black_count(s, P0, &cards::token_ids::ROBOT_VILLAIN);
    let s = resolve_top(&play(&s, P0, &ULTRON_THE_ANNIHILATOR, vec![]));
    assert_eq!(robots(&s), 1);
    let s = black_at_attack()
        .battlefield(P0, &[ULTRON_THE_ANNIHILATOR])
        .build();
    let ultron = bf(&s, P0, &ULTRON_THE_ANNIHILATOR);
    assert!(s.has_keyword(ultron, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[ultron], P1));
    assert_eq!(robots(&s), 1);
}

/// Another artifact, tokens included, put into your graveyard from the
/// battlefield; not Ultron himself, a nonartifact, or into the opponent's.
#[test]
fn ultron_the_annihilator_drains_as_your_artifacts_die() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ULTRON_THE_ANNIHILATOR, SOL_RING, BEAR_CUB])
        .battlefield(P1, &[MEMNITE])
        .hand(P0, &[ACT_OF_TREASON])
        .card_in_hand(P0, black_doom())
        .build();
    let dead = black_destroy(&s, P0, bf(&s, P0, &SOL_RING));
    assert_eq!(dead.stack.len(), 1);
    assert_eq!(black_life(&resolve_top(&dead)), (20, 19));
    let ultron = bf(&s, P0, &ULTRON_THE_ANNIHILATOR);
    assert!(black_destroy(&s, P0, ultron).stack.is_empty());
    assert!(
        black_destroy(&s, P0, bf(&s, P0, &BEAR_CUB))
            .stack
            .is_empty()
    );
    // The opponent's Memnite goes to their graveyard, even stolen.
    let theirs = Target::Object(bf(&s, P1, &MEMNITE));
    let stolen = play(&s, P0, &ACT_OF_TREASON, vec![theirs]);
    let stolen = black_destroy(&stolen, P0, bf(&stolen, P0, &MEMNITE));
    assert!(stolen.stack.is_empty());
}

#[test]
fn ultron_the_annihilator_drains_as_a_token_artifact_dies() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ULTRON_THE_ANNIHILATOR])
        .card_in_hand(P0, black_doom())
        .build();
    let s = resolve_top(&play(&s, P0, &ULTRON_THE_ANNIHILATOR, vec![]));
    let robot = bf(&s, P0, &cards::token_ids::ROBOT_VILLAIN);
    let s = resolve_stack(&black_destroy(&s, P0, robot));
    assert_eq!(black_life(&s), (20, 19));
}

/// An artifact card discarded, or countered, is put into your graveyard
/// from elsewhere; a countered copy of an artifact spell isn't a card.
#[test]
fn ultron_the_annihilator_drains_for_artifact_cards_from_elsewhere() {
    let copy = black_instant(
        "Black Copy",
        vec![TargetSpec::spell()],
        Effect::copy_spell(0),
    );
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[ULTRON_THE_ANNIHILATOR])
        .hand(P0, &[MEMNITE, FOREST])
        .card_in_hand(P0, black_counter())
        .card_in_hand(P0, copy)
        .build();
    let memnite = s.find_in_hand(P0, &MEMNITE).unwrap();
    let discarded = discard_for_life(&s, memnite);
    assert_eq!(black_life(&resolve_stack(&discarded)), (21, 19));
    let forest = discard_for_life(&s, s.find_in_hand(P0, &FOREST).unwrap());
    assert_eq!(black_life(&resolve_stack(&forest)), (21, 20));
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    let countered = resolve_stack(&black_use(&s, P0, "Black Counter", vec![spell]));
    assert_eq!(black_life(&countered), (20, 19));
    let s = black_use(&s, P0, "Black Copy", vec![spell]);
    assert_eq!(s.stack.len(), 2);
    let copy = Target::Object(spell_at(&s, 1));
    let s = black_use(&s, P0, "Black Counter", vec![copy]);
    assert_eq!(s.stack.len(), 1, "only the original spell is left");
}

// ----- Ultron's Auxiliary ---------------------------------------------------

#[test]
fn ultrons_auxiliary_grows_with_artifacts_in_your_graveyard() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[ULTRONS_AUXILIARY, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[MEMNITE])
        .card_in_hand(P0, black_doom())
        .build();
    let aux = bf(&s, P0, &ULTRONS_AUXILIARY);
    assert!(s.has_keyword(aux, Keyword::Menace));
    assert!(
        black_destroy(&s, P0, bf(&s, P1, &SOL_RING))
            .stack
            .is_empty()
    );
    assert!(black_destroy(&s, P0, aux).stack.is_empty(), "another");
    let s = resolve_stack(&discard_for_life(&s, s.find_in_hand(P0, &MEMNITE).unwrap()));
    assert_eq!(pt(&s, aux), (2, 2));
    let s = resolve_stack(&black_destroy(&s, P0, bf(&s, P0, &SOL_RING)));
    assert_eq!(pt(&s, aux), (3, 3));
}

// ----- Valentina Allegra de Fontaine ----------------------------------------

#[test]
fn valentina_makes_other_villains_heroes_who_connive() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VALENTINA_ALLEGRA_DE_FONTAINE, AGENTS_OF_HYDRA, BEAR_CUB],
        )
        .battlefield(P1, &[AGENTS_OF_HYDRA])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let val = bf(&s, P0, &VALENTINA_ALLEGRA_DE_FONTAINE);
    let agents = bf(&s, P0, &AGENTS_OF_HYDRA);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(black_subtype(&s, agents, "Hero"));
    assert!(black_subtype(&s, agents, "Villain") && black_subtype(&s, agents, "Spy"));
    for other in [val, bear, bf(&s, P1, &AGENTS_OF_HYDRA)] {
        assert!(!black_subtype(&s, other, "Hero"));
    }
    let i = ability_index(&s, val, "connives");
    let go = |s: &GameState, id: ObjectId| {
        activate(
            s,
            P0,
            val,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(go(&s, val).is_err());
    assert!(go(&s, bear).is_err());
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(go(&combat, agents).is_err(), "only as a sorcery");
    let s = resolve_top(&go(&s, agents).unwrap());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(black_plus(&s, agents), 1);
}

// ----- Villainous Syndication -----------------------------------------------

fn black_syndication(counters: u32) -> GameState {
    let plan = CounterKind::Named("plan".into());
    Scenario::new()
        .battlefield(P0, &[VILLAINOUS_SYNDICATION, AGENTS_OF_HYDRA, BEAR_CUB])
        .counters(P0, &VILLAINOUS_SYNDICATION, plan, counters)
        .library(P0, &[SERRA_ANGEL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build()
}

fn black_plot(s: &GameState, tapped: ObjectId) -> Result<GameState, InvalidAction> {
    let plan = bf(s, P0, &VILLAINOUS_SYNDICATION);
    let i = ability_index(s, plan, "Tap an untapped");
    activate(s, P0, plan, i, vec![], tapping(&[tapped]))
}

#[test]
fn villainous_syndication_taps_a_villain_to_mill_and_plan() {
    let s = black_syndication(0);
    let agents = bf(&s, P0, &AGENTS_OF_HYDRA);
    assert!(black_plot(&s, bf(&s, P0, &BEAR_CUB)).is_err());
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(black_plot(&combat, agents).is_err(), "only as a sorcery");
    let s = resolve_top(&black_plot(&s, agents).unwrap());
    assert!(s.object(agents).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let plan = bf(&s, P0, &VILLAINOUS_SYNDICATION);
    let counters = s.object(plan).unwrap();
    assert_eq!(counters.counter(&CounterKind::Named("plan".into())), 1);
    assert!(s.stack.is_empty());
    assert!(black_plot(&s, agents).is_err(), "already tapped");
}

/// The fourth counter: sacrificed, it returns a creature card, the one just
/// milled say.
#[test]
fn villainous_syndication_reanimates_with_its_fourth_counter() {
    let s = black_syndication(3);
    let s = resolve_top(&black_plot(&s, bf(&s, P0, &AGENTS_OF_HYDRA)).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &VILLAINOUS_SYNDICATION).is_some());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&black_target(&s, Target::Object(angel)));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

// ----- Viper, Cruel Conspirator ---------------------------------------------

#[test]
fn viper_helps_a_creature_attacking_alone() {
    let s = black_at_attack()
        .battlefield(P0, &[VIPER_CRUEL_CONSPIRATOR, BEAR_CUB, SWAMP])
        .build();
    let viper = bf(&s, P0, &VIPER_CRUEL_CONSPIRATOR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let swamp = bf(&s, P0, &SWAMP);
    let go = |s: &GameState, text: &str| {
        let i = ability_index(s, viper, text);
        let target = vec![Target::Object(bear)];
        activate(s, P0, viper, i, target, Payment::tap(&[swamp]))
    };
    let two = attack(&s, P0, &[bear, viper], P1);
    assert!(go(&two, "+1/+1").is_err());
    let s = attack(&s, P0, &[bear], P1);
    let pumped = resolve_top(&go(&s, "+1/+1").unwrap());
    assert_eq!(pt(&pumped, bear), (3, 3));
    let choice = resolve_top(&go(&s, "your choice").unwrap());
    let deathtouch = option(&choice, P0, 0);
    assert!(deathtouch.has_keyword(bear, Keyword::Deathtouch));
    assert!(!deathtouch.has_keyword(bear, Keyword::Lifelink));
    let lifelink = option(&choice, P0, 1);
    assert!(lifelink.has_keyword(bear, Keyword::Lifelink));
    assert!(!lifelink.has_keyword(bear, Keyword::Deathtouch));
}

/// Any creature attacking alone, an opponent's too.
#[test]
fn viper_may_target_an_opponents_lone_attacker() {
    let s = black_at_attack()
        .active_player(P1)
        .battlefield(P0, &[VIPER_CRUEL_CONSPIRATOR, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = act(&attack(&s, P1, &[bear], P0), GameAction::pass(P1));
    let viper = bf(&s, P0, &VIPER_CRUEL_CONSPIRATOR);
    let i = ability_index(&s, viper, "+1/+1");
    let mana = Payment::tap(&[bf(&s, P0, &SWAMP)]);
    let s = activate(&s, P0, viper, i, vec![Target::Object(bear)], mana).unwrap();
    assert_eq!(pt(&resolve_top(&s), bear), (3, 3));
}

// ----- Void Helix -----------------------------------------------------------

#[test]
fn void_helix_drains_five() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VOID_HELIX])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let face = play(&s, P0, &VOID_HELIX, vec![Target::Player(P1)]);
    assert_eq!(black_life(&face), (25, 15));
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let creature = play(&s, P0, &VOID_HELIX, vec![angel]);
    assert_eq!(black_count(&creature, P1, &SERRA_ANGEL), 0);
    assert_eq!(black_life(&creature), (25, 20));
}

// ----- Voltaic Whip ---------------------------------------------------------

#[test]
fn voltaic_whip_draws_for_a_lone_attacker() {
    let s = black_at_attack()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &VOLTAIC_WHIP, P0, &BEAR_CUB)
        .unknown_library(P0, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let other = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bear), (4, 2));
    assert!(attack(&s, P0, &[bear, other], P1).stack.is_empty());
    assert!(attack(&s, P0, &[other], P1).stack.is_empty());
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(black_life(&s), (19, 20));
}

/// "You" is the equipped creature's controller, whose creature has the
/// ability.
#[test]
fn voltaic_whip_serves_the_creatures_controller() {
    let s = black_at_attack()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &VOLTAIC_WHIP, P1, &BEAR_CUB)
        .unknown_library(P1, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&attack(&s, P1, &[bear], P0));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(black_life(&s), (20, 19));
}

// ----- White Widow, Yelena Belova -------------------------------------------

#[test]
fn white_widow_grows_deathtouch_creatures_that_connect() {
    let s = black_at_attack()
        .battlefield(P0, &[WHITE_WIDOW_YELENA_BELOVA, TYPHOID_RATS, BEAR_CUB])
        .build();
    let widow = bf(&s, P0, &WHITE_WIDOW_YELENA_BELOVA);
    let rats = bf(&s, P0, &TYPHOID_RATS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_stack(&black_hit(&s, &[widow, rats, bear]));
    assert_eq!(pt(&s, widow), (2, 3));
    assert_eq!(pt(&s, rats), (2, 2));
    assert_eq!(pt(&s, bear), (2, 2));
}

// ----- Hammerhead, Maggia Boss ----------------------------------------------

/// Another creature or artifact of yours; not a land, nor himself.
#[test]
fn hammerhead_grows_for_another_creature_or_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMERHEAD_MAGGIA_BOSS])
        .battlefield(P0, &[BEAR_CUB, SOL_RING, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let boss = s
        .find_on_battlefield_named(P0, "Hammerhead, Maggia Boss")
        .unwrap();
    let i = ability_index(&s, boss, "Sacrifice another");
    let feed = |s: &GameState, id: ObjectId| activate(s, P0, boss, i, vec![], sacrificing(id));
    for refused in [boss, bf(&s, P0, &FOREST), bf(&s, P1, &BEAR_CUB)] {
        assert!(feed(&s, refused).is_err());
    }
    let s = resolve_top(&feed(&s, bf(&s, P0, &BEAR_CUB)).unwrap());
    let s = resolve_top(&feed(&s, bf(&s, P0, &SOL_RING)).unwrap());
    assert_eq!(pt(&s, boss), (4, 3));
}

// ----- Undead Hand Ninja ----------------------------------------------------

/// Once for creature cards leaving your graveyard together; not for other
/// cards, or another graveyard.
#[test]
fn undead_hand_ninja_drains_as_creature_cards_leave() {
    let empty = |graveyard: &[OracleId], whose: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[UNDEAD_HAND_NINJA])
            .battlefield(P0, &[TORMODS_CRYPT])
            .graveyard(whose, graveyard)
            .build();
        let ninja = s
            .find_on_battlefield_named(P0, "Undead Hand Ninja")
            .unwrap();
        assert!(s.has_keyword(ninja, Keyword::Deathtouch));
        let target = vec![Target::Player(whose)];
        let s = use_ability(&s, P0, &TORMODS_CRYPT, "Exile target player", target).unwrap();
        black_life(&resolve_stack(&s))
    };
    assert_eq!(empty(&[BEAR_CUB, SERRA_ANGEL], P0), (21, 19));
    assert_eq!(empty(&[FOREST, OPT], P0), (20, 20));
    assert_eq!(empty(&[BEAR_CUB], P1), (20, 20));
}

// ----- More rulings and corners ---------------------------------------------

/// "Destroy all artifacts."
fn black_shatterstorm() -> CardDefinition {
    black_instant(
        "Black Shatterstorm",
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    )
}

/// Artifacts dying together with Ultron or the Auxiliary are seen by it
/// (603.10a), itself excepted.
#[test]
fn ultron_the_annihilator_sees_artifacts_dying_with_him() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTRON_THE_ANNIHILATOR, SOL_RING, MEMNITE])
        .battlefield(P1, &[SOL_RING])
        .card_in_hand(P0, black_shatterstorm())
        .build();
    let s = black_use(&s, P0, "Black Shatterstorm", vec![]);
    assert_eq!(s.stack.len(), 2, "his own Sol Ring and Memnite");
    assert_eq!(black_life(&resolve_stack(&s)), (20, 18));
}

/// A milled artifact card counts, another Auxiliary's card too.
#[test]
fn ultrons_auxiliary_grows_as_artifact_cards_are_milled() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ULTRONS_AUXILIARY])
        .hand(P0, &[DOOMS_SERVO_GUARDS])
        .library(P0, &[ULTRONS_AUXILIARY, FOREST, FOREST])
        .build();
    let aux = bf(&s, P0, &ULTRONS_AUXILIARY);
    let s = resolve_stack(&play(&s, P0, &DOOMS_SERVO_GUARDS, vec![]));
    assert_eq!(pt(&s, aux), (2, 2));
}

/// "Minotaur ... dies": whatever he is by then, even no creature (700.4).
#[test]
fn minotaur_dying_as_a_noncreature_still_counts() {
    let melt = black_instant(
        "Black Melt",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_types: Some(vec![CardType::Artifact]),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_ROXXON_CEO])
        .card_in_hand(P0, melt)
        .card_in_hand(P0, black_doom())
        .build();
    let minotaur = bf(&s, P0, &MINOTAUR_ROXXON_CEO);
    let s = black_use(&s, P0, "Black Melt", vec![Target::Object(minotaur)]);
    assert!(!s.characteristics(minotaur).unwrap().is_creature());
    let s = resolve_stack(&black_destroy(&s, P0, minotaur));
    assert_eq!(black_villains(&s, P0), 1);
}

/// Nontoken creatures dying together with Minotaur each make a Villain.
#[test]
fn minotaur_sees_creatures_dying_with_him() {
    let wrath = black_instant(
        "Black Wrath",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_ROXXON_CEO, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, wrath)
        .build();
    let s = resolve_stack(&black_use(&s, P0, "Black Wrath", vec![]));
    assert_eq!(black_villains(&s, P0), 3);
}

/// A copy of a card cast from exile isn't a card played from exile (108.2).
#[test]
fn klaw_ignores_a_copy_cast_from_exile() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KLAW_MASTER_OF_SOUND])
        .hand(P0, &[ISOCHRON_SCEPTER, LIGHTNING_BOLT])
        .build();
    let klaw = bf(&s, P0, &KLAW_MASTER_OF_SOUND);
    let s = resolve_top(&play(&s, P0, &ISOCHRON_SCEPTER, vec![]));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    let s = use_ability(&s, P0, &ISOCHRON_SCEPTER, "copy the exiled card", vec![]).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    let s = cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "only the copy");
    let s = resolve_stack(&s);
    assert_eq!(black_life(&s), (20, 17));
    assert!(!s.has_keyword(klaw, Keyword::Indestructible));
}

/// The exiled card stays playable once Klaw is gone ("for as long as it
/// remains exiled"); only you may play it.
#[test]
fn klaw_gone_the_card_stays_playable() {
    let s = Scenario::new()
        .battlefield(P0, &[KLAW_MASTER_OF_SOUND, SWAMP, SWAMP])
        .card_in_hand(P0, black_doom())
        .library(P1, &[BEAR_CUB, FOREST, FOREST])
        .build();
    let klaw = bf(&s, P0, &KLAW_MASTER_OF_SOUND);
    let s = resolve_top(&hit_unblocked(&s, klaw));
    let s = black_destroy(&s, P0, klaw);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&swamps)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Attacking a planeswalker isn't attacking a player (508.3a).
#[test]
fn crimson_cowl_ignores_villains_attacking_a_planeswalker() {
    let s = black_at_attack()
        .battlefield(P0, &[CRIMSON_COWL_MASTER_OF_EVIL, AGENTS_OF_HYDRA])
        .permanent(P1, test_jace())
        .build();
    let cowl = bf(&s, P0, &CRIMSON_COWL_MASTER_OF_EVIL);
    let agents = bf(&s, P0, &AGENTS_OF_HYDRA);
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let go = |second: AttackTarget| {
        let attackers = vec![
            AttackDeclaration {
                attacker: cowl,
                target: AttackTarget::Planeswalker(jace),
            },
            AttackDeclaration {
                attacker: agents,
                target: second,
            },
        ];
        act(&s, GameAction::declare_attackers(P0, attackers).build())
    };
    assert!(go(AttackTarget::Planeswalker(jace)).stack.is_empty());
    assert_eq!(go(AttackTarget::Player(P1)).stack.len(), 1);
}

/// The damage is dealt whether or not the creature is destroyed.
#[test]
fn minion_missile_hurts_even_if_the_creature_survives() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MINION_MISSILE, OPT])
        .battlefield(P1, &[GALACTUS_DEVOURER_OF_WORLDS])
        .build();
    let galactus = bf(&s, P1, &GALACTUS_DEVOURER_OF_WORLDS);
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, &OPT).unwrap())],
        ..Payment::from_pool()
    };
    let s = cast(
        &s,
        P0,
        &MINION_MISSILE,
        vec![Target::Object(galactus)],
        payment,
    );
    let s = resolve_top(&s);
    assert_eq!(black_count(&s, P1, &GALACTUS_DEVOURER_OF_WORLDS), 1);
    assert_eq!(black_life(&s), (20, 18));
}

/// "When you do": an enchantment destroyed in response isn't sacrificed, so
/// nothing comes back.
#[test]
fn villainous_syndication_destroyed_in_response_returns_nothing() {
    let plan = CounterKind::Named("plan".into());
    let s = Scenario::new()
        .battlefield(P0, &[VILLAINOUS_SYNDICATION, AGENTS_OF_HYDRA])
        .counters(P0, &VILLAINOUS_SYNDICATION, plan, 3)
        .library(P0, &[SERRA_ANGEL, FOREST])
        .card_in_hand(P0, black_doom())
        .build();
    let s = resolve_top(&black_plot(&s, bf(&s, P0, &AGENTS_OF_HYDRA)).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = black_destroy(&s, P0, bf(&s, P0, &VILLAINOUS_SYNDICATION));
    let s = resolve_stack(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Citizen V counts any Villain you control, even a kindred artifact, and a gain
/// of several life is one gain.
#[test]
fn citizen_v_grows_a_noncreature_villain() {
    let mut lair = CardDefinition::artifact(OracleId::new("test-black-lair"), "Black Lair", "{1}")
        .also_type(CardType::Kindred);
    lair.subtypes = vec!["Villain".into()];
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CITIZEN_V_HELMUT_ZEMO])
        .permanent(P0, lair)
        .hand(P0, &[VOID_HELIX])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOID_HELIX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let lair = s.find_on_battlefield_named(P0, "Black Lair").unwrap();
    assert_eq!(black_plus(&s, lair), 1);
    assert_eq!(black_plus(&s, bf(&s, P0, &CITIZEN_V_HELMUT_ZEMO)), 1);
}

/// As if every object were a commander: it returns for {1}{B} as one you own
/// enters or attacks, if you pay, and only from the graveyard.
#[test]
fn endless_ranks_of_hydra_returns_as_your_commander_enters_or_attacks() {
    let start = || {
        Scenario::new()
            .card_in_graveyard(P0, with_commanders(&ENDLESS_RANKS_OF_HYDRA))
            .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MEMNITE])
            .card_in_hand(
                P0,
                black_instant(
                    "Black Bury",
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                    Effect::exile(Objects::Target(0)),
                ),
            )
    };
    let s = start().build();
    let entered = play(&s, P0, &MEMNITE, vec![]);
    assert_eq!(entered.stack.len(), 1);
    let asked = resolve_top(&entered);
    let back = |s: &GameState| s.find_in_hand(P0, &ENDLESS_RANKS_OF_HYDRA).is_some();
    let swamps = asked.find_all_on_battlefield(P0, &SWAMP);
    assert!(back(&pay(&asked, P0, Some(Payment::tap(&swamps)))));
    assert!(!back(&pay(&asked, P0, None)));
    // Exiled in response, it isn't in the graveyard to be returned.
    let card = entered
        .find_in_graveyard(P0, &ENDLESS_RANKS_OF_HYDRA)
        .unwrap();
    let gone = black_use(&entered, P0, "Black Bury", vec![Target::Object(card)]);
    let gone = resolve_top(&gone);
    let gone = if gone.pending.is_some() {
        pay(&gone, P0, Some(Payment::tap(&swamps)))
    } else {
        gone
    };
    assert!(!back(&gone));
    let s = start().step(Step::DeclareAttackers).build();
    let s = attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    assert_eq!(s.stack.len(), 1);
    // The opponent's commander isn't yours.
    let s = start()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    assert!(s.stack.is_empty());
}

// ----- Damocles Base, Sword of Kang -------------------------------------------

/// P0's Damocles Base, crewed by Craw Wurm, has just hit P1, who has
/// `creatures` and faces the choice.
fn black_damocles_hits(creatures: &[OracleId], token: bool) -> GameState {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[DAMOCLES_BASE_SWORD_OF_KANG, CRAW_WURM])
        .battlefield(P1, creatures)
        .library(P0, &[FOREST; 4]);
    let s = if token {
        s.permanent(
            P1,
            CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1),
        )
    } else {
        s
    };
    let s = s.build();
    let base = bf(&s, P0, &DAMOCLES_BASE_SWORD_OF_KANG);
    let crew = ability_index(&s, base, "Crew");
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = resolve_top(&activate(&s, P0, base, crew, vec![], tapping(&[wurm])).unwrap());
    assert!(s.has_keyword(base, Keyword::Flying) && s.has_keyword(base, Keyword::Deathtouch));
    let s = resolve_top(&hit_unblocked(&s, base));
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(
        s.pending.as_ref().map(|d| d.player()),
        Some(P1),
        "the player who was hit chooses"
    );
    assert_eq!(
        queries::choice_labels(&s),
        [
            "They sacrifice a nontoken creature of their choice",
            "They lose 2 life and you draw two cards"
        ]
    );
    s
}

#[test]
fn damocles_base_that_player_sacrifices_a_nontoken_creature_of_their_choice() {
    let s = black_damocles_hits(&[GRIZZLY_BEARS, HILL_GIANT], true);
    let s = option(&s, P1, 0);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let token = *s
        .battlefield
        .iter()
        .find(|&&id| s.object(id).is_some_and(|o| o.card.is_token))
        .expect("the token");
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(token).is_err(), "nontoken");
    let s = pick(giant).unwrap();
    assert!(s.object(giant).is_none() && s.object(bears).is_some());
    assert_eq!((s.player(P1).life, s.player(P0).hand.len()), (15, 0));
}

#[test]
fn damocles_base_that_player_loses_two_life_and_you_draw_two() {
    let s = option(&black_damocles_hits(&[GRIZZLY_BEARS], false), P1, 1);
    assert_eq!((s.player(P1).life, s.player(P0).hand.len()), (13, 2));
    assert_eq!(black_count(&s, P1, &GRIZZLY_BEARS), 1);
}

/// Rule 701.55b: they may choose to sacrifice with nothing to sacrifice.
#[test]
fn damocles_base_the_sacrifice_may_be_chosen_with_only_a_token() {
    let s = option(&black_damocles_hits(&[], true), P1, 0);
    assert!(s.pending.is_none());
    assert_eq!((s.player(P1).life, s.player(P0).hand.len()), (15, 0));
    let theirs = ObjectFilter::creature().controlled_by(ControllerFilter::You);
    let theirs = s.objects_matching(&theirs, P1, None);
    assert_eq!(theirs.len(), 1, "the token stays");
}
