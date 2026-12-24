//! Behaviour tests for the red Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Casts from `p`'s hand, paying from the pool.
fn cast_by(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast_by(s, P0, card, targets)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_then_target(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = resolve_top(s);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(&s, P0, targets)
}

fn to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn block_none(s: &GameState) -> GameState {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

fn to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

/// Declares `attackers` against P1, then no blocks, through combat damage.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    after_combat(&attack(s, P0, attackers, P1))
}

// ---------------------------------------------------------------------------

#[test]
fn axgard_cavalry() {
    let s = Scenario::new()
        .battlefield(P0, &[AXGARD_CAVALRY])
        .hand(P0, &[SWAB_GOBLIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast0(&s, &SWAB_GOBLIN, vec![]));
    let goblin = bf(&s, P0, &SWAB_GOBLIN);
    let cavalry = bf(&s, P0, &AXGARD_CAVALRY);
    assert!(!s.has_keyword(goblin, Keyword::Haste));
    let s = activate(&s, P0, cavalry, 0, vec![obj(goblin)], Payment::default()).unwrap();
    assert!(s.object(cavalry).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.has_keyword(goblin, Keyword::Haste));
    // It can attack the turn it came under your control.
    let s = attack(&to_attacks(&s), P0, &[goblin], P1);
    assert!(s.object(goblin).unwrap().attacking.is_some());
}

#[test]
fn ball_lightning() {
    let s = Scenario::new()
        .battlefield(P1, &[VAMPIRE_NEONATE])
        .hand(P0, &[BALL_LIGHTNING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast0(&s, &BALL_LIGHTNING, vec![]));
    let ball = bf(&s, P0, &BALL_LIGHTNING);
    assert!(s.has_keyword(ball, Keyword::Trample));
    // Haste: attacks the turn it's cast; trample carries 4 over the blocker.
    let s = attack(&to_attacks(&s), P0, &[ball], P1);
    let neonate = bf(&s, P1, &VAMPIRE_NEONATE);
    let s = block(&to_blocks(&s), P1, neonate, ball);
    let s = after_combat(&s);
    assert!(in_graveyard(&s, P1, &VAMPIRE_NEONATE));
    assert_eq!(s.player(P1).life, 17);
    // At the beginning of the end step, sacrifice it.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BALL_LIGHTNING));
}

#[test]
fn battle_rattle_shaman() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_RATTLE_SHAMAN, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    // "You may": yes pumps, no doesn't.
    let no = option(&s, P0, 0);
    assert_eq!(no.power(bear), Some(2));
    let yes = option(&s, P0, 1);
    assert_eq!((yes.power(bear), yes.toughness(bear)), (Some(4), Some(2)));

    // Not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BATTLE_RATTLE_SHAMAN])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn brasss_bounty() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[BRASSS_BOUNTY])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast0(&s, &BRASSS_BOUNTY, vec![]));
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 3);
}

#[test]
fn brazen_scourge() {
    let s = Scenario::new()
        .hand(P0, &[BRAZEN_SCOURGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast0(&s, &BRAZEN_SCOURGE, vec![]));
    let scourge = bf(&s, P0, &BRAZEN_SCOURGE);
    assert!(s.has_keyword(scourge, Keyword::Haste));
    let s = attack_unblocked(&to_attacks(&s), &[scourge]);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn bulk_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_ELEMENTAL])
        .hand(P0, &[BULK_UP])
        .mana(P0, ManaType::Red, 8)
        .build();
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    let s = resolve_top(&cast0(&s, &BULK_UP, vec![obj(elemental)]));
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(10), Some(4))
    );
    // Flashback {4}{R}{R} doubles it again.
    let card = s.find_in_graveyard(P0, &BULK_UP).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![obj(elemental)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(elemental), Some(20));
    assert!(!in_graveyard(&s, P0, &BULK_UP), "exiled by flashback");
}

#[test]
fn courageous_goblin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COURAGEOUS_GOBLIN, FIRE_ELEMENTAL])
        .build();
    let goblin = bf(&s, P0, &COURAGEOUS_GOBLIN);
    let s = resolve_top(&attack(&s, P0, &[goblin], P1));
    assert_eq!(s.power(goblin), Some(3));
    assert!(s.has_keyword(goblin, Keyword::Menace));

    // Rule 603.2: "attacks while" is checked as it attacks only; the big
    // creature leaving before the ability resolves doesn't matter.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COURAGEOUS_GOBLIN, FIRE_ELEMENTAL, ISLAND])
        .hand(P0, &[UNSUMMON])
        .build();
    let goblin = bf(&s, P0, &COURAGEOUS_GOBLIN);
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    let island = bf(&s, P0, &ISLAND);
    let s = attack(&s, P0, &[goblin], P1);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(elemental)],
        Payment::tap(&[island]),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(goblin), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COURAGEOUS_GOBLIN, BEAR_CUB])
        .build();
    let goblin = bf(&s, P0, &COURAGEOUS_GOBLIN);
    let s = attack(&s, P0, &[goblin], P1);
    assert!(s.stack.is_empty(), "no creature with power 4 or greater");
    assert_eq!(s.power(goblin), Some(2));
    assert!(!s.has_keyword(goblin, Keyword::Menace));
}

#[test]
fn crash_through() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWAB_GOBLIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[MOUNTAIN])
        .hand(P0, &[CRASH_THROUGH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast0(&s, &CRASH_THROUGH, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Trample));
    assert!(s.has_keyword(bf(&s, P0, &SWAB_GOBLIN), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &SAVANNAH_LIONS), Keyword::Trample));
    assert!(in_hand(&s, P0, &MOUNTAIN));
}

#[test]
fn dragon_mage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRAGON_MAGE])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST, FOREST])
        .library(P0, &[MOUNTAIN; 8])
        .library(P1, &[MOUNTAIN; 8])
        .build();
    let mage = bf(&s, P0, &DRAGON_MAGE);
    assert!(s.has_keyword(mage, Keyword::Flying));
    let s = attack_unblocked(&s, &[mage]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P1).life, 15);
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7, "{p} drew seven");
        assert!(in_graveyard(&s, p, &FOREST), "{p} discarded their hand");
    }
}

#[test]
fn dragon_trainer() {
    let s = Scenario::new()
        .hand(P0, &[DRAGON_TRAINER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &DRAGON_TRAINER, vec![])));
    let dragons = tokens_named(&s, P0, "Dragon Token");
    assert_eq!(dragons.len(), 1);
    let d = dragons[0];
    assert_eq!((s.power(d), s.toughness(d)), (Some(4), Some(4)));
    assert!(s.has_keyword(d, Keyword::Flying));
    assert_eq!(s.object(d).unwrap().card.colors, vec![Color::Red]);
}

#[test]
fn dragonlords_servant() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONLORDS_SERVANT])
        .hand(P0, &[FIRESPITTER_WHELP, BRAZEN_SCOURGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    // A Dragon spell costs {1} less: {2}{R} with two mana.
    let s2 = resolve_top(&cast0(&s, &FIRESPITTER_WHELP, vec![]));
    assert!(s2.find_on_battlefield(P0, &FIRESPITTER_WHELP).is_some());
    // A non-Dragon {1}{R}{R} doesn't get cheaper.
    assert!(try_cast(&s, P0, &BRAZEN_SCOURGE, vec![], Payment::default()).is_err());
}

#[test]
fn drakuseth_maw_of_flames() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRAKUSETH_MAW_OF_FLAMES])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let drakuseth = bf(&s, P0, &DRAKUSETH_MAW_OF_FLAMES);
    assert!(s.has_keyword(drakuseth, Keyword::Flying));
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[drakuseth], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // The other targets must be different from the first.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1), Target::Player(P1)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Player(P1), obj(bear), obj(angel)],
    ));
    assert_eq!(s.player(P1).life, 16);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

#[test]
fn dropkick_bomber() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[DROPKICK_BOMBER, SWAB_GOBLIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bomber = bf(&s, P0, &DROPKICK_BOMBER);
    let goblin = bf(&s, P0, &SWAB_GOBLIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(3), Some(3)));
    assert_eq!(s.power(bomber), Some(2), "other Goblins only");
    assert_eq!(s.power(bear), Some(2));
    // Another target Goblin you control.
    assert!(activate(&s, P0, bomber, 1, vec![obj(bomber)], Payment::default()).is_err());
    assert!(activate(&s, P0, bomber, 1, vec![obj(bear)], Payment::default()).is_err());
    let s =
        resolve_top(&activate(&s, P0, bomber, 1, vec![obj(goblin)], Payment::default()).unwrap());
    assert!(s.has_keyword(goblin, Keyword::Flying));
    // It deals combat damage, then is sacrificed.
    let s = attack(&to_attacks(&s), P0, &[goblin], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &SWAB_GOBLIN));
}

#[test]
fn fiery_annihilation() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P1, &BASILISK_COLLAR, P1, &SERRA_ANGEL)
        .hand(P0, &[FIERY_ANNIHILATION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let collar = bf(&s, P1, &BASILISK_COLLAR);
    let s = resolve_top(&cast0(
        &s,
        &FIERY_ANNIHILATION,
        vec![obj(angel), obj(collar)],
    ));
    assert!(
        !in_graveyard(&s, P1, &SERRA_ANGEL),
        "exiled instead of dying"
    );
    assert!(!in_graveyard(&s, P1, &BASILISK_COLLAR));
    assert_eq!(s.exile.len(), 2);
    assert!(s.permanents().all(|o| o.controller != P1));
}

#[test]
fn fiery_annihilation_exiles_only_equipment_attached_to_that_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .attached(P1, &BASILISK_COLLAR, P1, &BEAR_CUB)
        .hand(P0, &[FIERY_ANNIHILATION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let collar = bf(&s, P1, &BASILISK_COLLAR);
    let elsewhere = try_cast(
        &s,
        P0,
        &FIERY_ANNIHILATION,
        vec![obj(angel), obj(collar)],
        Payment::from_pool(),
    );
    assert!(
        matches!(
            elsewhere,
            Err(InvalidAction::IllegalTarget { index: 1, .. })
        ),
        "the Equipment is attached to another creature"
    );
}

#[test]
fn fire_elemental() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRE_ELEMENTAL])
        .build();
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(5), Some(4))
    );
    assert!(s.abilities_of(elemental).is_empty());
    let s = attack_unblocked(&s, &[elemental]);
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn firebrand_archer() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREBRAND_ARCHER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[KINDLED_FURY, SWAB_GOBLIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let after = cast0(&s, &KINDLED_FURY, vec![obj(bear)]);
    assert_eq!(after.stack.len(), 2, "the spell and the trigger");
    let after = resolve_top(&after);
    assert_eq!(after.player(P1).life, 19);
    let after = cast0(&s, &SWAB_GOBLIN, vec![]);
    assert_eq!(after.stack.len(), 1, "a creature spell doesn't trigger it");
}

#[test]
fn firespitter_whelp() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESPITTER_WHELP])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[KINDLED_FURY, DRAGON_MAGE, SWAB_GOBLIN])
        .mana(P0, ManaType::Red, 7)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &FIRESPITTER_WHELP), Keyword::Flying));
    let bear = bf(&s, P1, &BEAR_CUB);
    let noncreature = resolve_top(&cast0(&s, &KINDLED_FURY, vec![obj(bear)]));
    assert_eq!(noncreature.player(P1).life, 19);
    let dragon = resolve_top(&cast0(&s, &DRAGON_MAGE, vec![]));
    assert_eq!(dragon.player(P1).life, 19, "a Dragon spell");
    let other = cast0(&s, &SWAB_GOBLIN, vec![]);
    assert_eq!(other.stack.len(), 1, "a non-Dragon creature spell");
}

#[test]
fn frenzied_goblin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRENZIED_GOBLIN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = bf(&s, P0, &FRENZIED_GOBLIN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[goblin], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let declined = pay(&s, P0, None);
    assert!(!declined.cant_block(bear));
    let s = pay(&s, P0, Some(Payment::default()));
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{R}}");
    assert!(s.cant_block(bear));
    let s = to_blocks(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: goblin
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn ghitu_lavarunner() {
    let s = Scenario::new()
        .battlefield(P0, &[GHITU_LAVARUNNER])
        .graveyard(P0, &[LIGHTNING_BOLT, MOUNTAIN])
        .build();
    let runner = bf(&s, P0, &GHITU_LAVARUNNER);
    assert_eq!(s.power(runner), Some(1));
    assert!(!s.has_keyword(runner, Keyword::Haste));

    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, SLAGSTORM])
        .hand(P0, &[GHITU_LAVARUNNER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast0(&s, &GHITU_LAVARUNNER, vec![]));
    let runner = bf(&s, P0, &GHITU_LAVARUNNER);
    assert_eq!((s.power(runner), s.toughness(runner)), (Some(2), Some(2)));
    assert!(s.has_keyword(runner, Keyword::Haste));
    let s = attack_unblocked(&to_attacks(&s), &[runner]);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn goblin_oriflamme() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_ORIFLAMME, BEAR_CUB, SWAB_GOBLIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let goblin = bf(&s, P0, &SWAB_GOBLIN);
    assert_eq!(s.power(bear), Some(2));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(goblin), Some(2), "not attacking");
}

#[test]
fn goblin_smuggler() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_SMUGGLER, BEAR_CUB, FIRE_ELEMENTAL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[])
        .build();
    let smuggler = bf(&s, P0, &GOBLIN_SMUGGLER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let elemental = bf(&s, P0, &FIRE_ELEMENTAL);
    assert!(s.has_keyword(smuggler, Keyword::Haste));
    assert!(
        activate(
            &s,
            P0,
            smuggler,
            1,
            vec![obj(elemental)],
            Payment::default()
        )
        .is_err()
    );
    assert!(activate(&s, P0, smuggler, 1, vec![obj(smuggler)], Payment::default()).is_err());
    let s =
        resolve_top(&activate(&s, P0, smuggler, 1, vec![obj(bear)], Payment::default()).unwrap());
    assert!(s.cant_be_blocked(bear));
    assert!(!s.cant_be_blocked(elemental));
}

#[test]
fn goblin_surprise() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GOBLIN_SURPRISE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let pump = resolve_top(&cast_mode(
        &s,
        P0,
        &GOBLIN_SURPRISE,
        vec![],
        Payment::default(),
        Some(0),
    ));
    let bear = bf(&pump, P0, &BEAR_CUB);
    assert_eq!((pump.power(bear), pump.toughness(bear)), (Some(4), Some(2)));
    assert_eq!(pump.power(bf(&pump, P1, &SAVANNAH_LIONS)), Some(2));

    let tokens = resolve_top(&cast_mode(
        &s,
        P0,
        &GOBLIN_SURPRISE,
        vec![],
        Payment::default(),
        Some(1),
    ));
    let goblins = tokens_named(&tokens, P0, "Goblin Token");
    assert_eq!(goblins.len(), 2);
    for g in goblins {
        assert_eq!((tokens.power(g), tokens.toughness(g)), (Some(1), Some(1)));
        assert_eq!(tokens.object(g).unwrap().card.colors, vec![Color::Red]);
    }
}

#[test]
fn gorehorn_raider() {
    let scenario = |attacked| {
        Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .hand(P0, &[GOREHORN_RAIDER])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = cast0(&scenario(true), &GOREHORN_RAIDER, vec![]);
    let s = resolve_top(&resolve_then_target(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);

    let s = resolve_top(&cast0(&scenario(false), &GOREHORN_RAIDER, vec![]));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no raid");
}

#[test]
fn harmless_offering() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &HARMLESS_OFFERING,
            vec![Target::Player(P1), obj(lions)],
            Payment::default()
        )
        .is_err(),
        "a permanent you control"
    );
    let s = resolve_top(&cast0(
        &s,
        &HARMLESS_OFFERING,
        vec![Target::Player(P1), obj(bear)],
    ));
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

#[test]
fn hoarding_dragon() {
    let s = Scenario::new()
        .library(P0, &[MOUNTAIN, GILDED_LOTUS, MOUNTAIN])
        .hand(P0, &[HOARDING_DRAGON, HEROS_DOWNFALL])
        .mana(P0, ManaType::Red, 8)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &HOARDING_DRAGON, vec![])));
    let dragon = bf(&s, P0, &HOARDING_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    // You may search.
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "artifact cards only");
    let s = choose(&s, P0, candidates);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(GILDED_LOTUS))
    );
    assert_eq!(s.player(P0).library.len(), 2);
    // When it dies, you may put the exiled card into its owner's hand.
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(dragon)]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(in_hand(&s, P0, &GILDED_LOTUS));
}

#[test]
fn impact_tremors() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPACT_TREMORS])
        .hand(P0, &[DRAGON_TRAINER])
        .hand(P1, &[SWAB_GOBLIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    // The Trainer entering triggers Tremors (and its own token trigger);
    // the Dragon token entering triggers Tremors again.
    let mut s = resolve_top(&cast0(&s, &DRAGON_TRAINER, vec![]));
    assert_eq!(s.stack.len(), 2);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 1);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn incinerating_blast() {
    let s = Scenario::new()
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .hand(P0, &[INCINERATING_BLAST, MOUNTAIN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let elemental = bf(&s, P1, &FIRE_ELEMENTAL);
    let s = resolve_top(&cast0(&s, &INCINERATING_BLAST, vec![obj(elemental)]));
    let declined = choose(&s, P0, vec![]);
    assert!(in_graveyard(&declined, P1, &FIRE_ELEMENTAL), "6 damage");
    assert!(in_hand(&declined, P0, &MOUNTAIN) && !in_hand(&declined, P0, &FOREST));
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(in_hand(&s, P0, &FOREST));
}

#[test]
fn kargan_dragonrider() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_DRAGONRIDER])
        .battlefield(P1, &[FIRESPITTER_WHELP])
        .hand(P0, &[DRAGON_TRAINER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let rider = bf(&s, P0, &KARGAN_DRAGONRIDER);
    assert!(
        !s.has_keyword(rider, Keyword::Flying),
        "an opponent's Dragon"
    );
    let s = resolve_top(&resolve_top(&cast0(&s, &DRAGON_TRAINER, vec![])));
    assert!(s.has_keyword(rider, Keyword::Flying));
}

#[test]
fn kellan_planar_trailblazer() {
    let s = Scenario::new()
        .battlefield(P0, &[KELLAN_PLANAR_TRAILBLAZER])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let kellan = bf(&s, P0, &KELLAN_PLANAR_TRAILBLAZER);
    let subtypes = |s: &GameState| s.characteristics(kellan).unwrap().subtypes;
    // The second ability does nothing while Kellan is a Scout.
    let early = resolve_top(&activate(&s, P0, kellan, 1, vec![], Payment::default()).unwrap());
    assert_eq!(early.power(kellan), Some(2));
    assert!(!early.has_keyword(kellan, Keyword::DoubleStrike));

    let s = resolve_top(&activate(&s, P0, kellan, 0, vec![], Payment::default()).unwrap());
    assert_eq!(subtypes(&s), vec!["Human", "Faerie", "Detective"]);
    let s = resolve_top(&activate(&s, P0, kellan, 1, vec![], Payment::default()).unwrap());
    assert_eq!(subtypes(&s), vec!["Human", "Faerie", "Rogue"]);
    assert_eq!((s.power(kellan), s.toughness(kellan)), (Some(3), Some(2)));
    assert!(s.has_keyword(kellan, Keyword::DoubleStrike));
}

#[test]
fn kellan_as_a_detective_exiles_and_may_play_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KELLAN_PLANAR_TRAILBLAZER])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let kellan = bf(&s, P0, &KELLAN_PLANAR_TRAILBLAZER);
    let s = resolve_top(&activate(&s, P0, kellan, 0, vec![], Payment::default()).unwrap());
    let s = attack(&to_attacks(&s), P0, &[kellan], P1);
    let s = to_blocks(&s);
    let s = block_none(&s);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = apply(
        &s,
        GameAction::play_land(P0, mountain).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn kindled_fury() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KINDLED_FURY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &KINDLED_FURY, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn krenko_mob_boss() {
    let s = Scenario::new()
        .battlefield(P0, &[KRENKO_MOB_BOSS, SWAB_GOBLIN, BEAR_CUB])
        .battlefield(P1, &[FRENZIED_GOBLIN])
        .build();
    let krenko = bf(&s, P0, &KRENKO_MOB_BOSS);
    let s = resolve_top(&activate(&s, P0, krenko, 0, vec![], Payment::default()).unwrap());
    let goblins = tokens_named(&s, P0, "Goblin Token");
    assert_eq!(goblins.len(), 2, "Krenko and Swab Goblin");
    assert_eq!(s.power(goblins[0]), Some(1));
}

#[test]
fn lathliss_dragon_queen() {
    let s = Scenario::new()
        .battlefield(P0, &[LATHLISS_DRAGON_QUEEN, BEAR_CUB])
        .hand(P0, &[FIRESPITTER_WHELP, DRAGON_TRAINER])
        .mana(P0, ManaType::Red, 12)
        .build();
    let lathliss = bf(&s, P0, &LATHLISS_DRAGON_QUEEN);
    assert!(s.has_keyword(lathliss, Keyword::Flying));
    let s = resolve_top(&cast0(&s, &FIRESPITTER_WHELP, vec![]));
    assert_eq!(s.stack.len(), 1, "a nontoken Dragon entered");
    let s = resolve_top(&s);
    let tokens = tokens_named(&s, P0, "Dragon Token");
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(5), Some(5))
    );
    assert!(s.has_keyword(tokens[0], Keyword::Flying));
    // A Dragon token entering doesn't trigger it.
    let mut s = resolve_top(&cast0(&s, &DRAGON_TRAINER, vec![]));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(tokens_named(&s, P0, "Dragon Token").len(), 2);
    // {1}{R}: Dragons you control get +1/+0.
    let whelp = bf(&s, P0, &FIRESPITTER_WHELP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&activate(&s, P0, lathliss, 2, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(lathliss), Some(7));
    assert_eq!(s.power(whelp), Some(3));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn mindsparker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MINDSPARKER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[ISLAND])
        .hand(P1, &[THINK_TWICE, KINDLED_FURY])
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &MINDSPARKER), Keyword::FirstStrike));
    let blue = cast_by(&s, P1, &THINK_TWICE, vec![]);
    assert_eq!(blue.stack.len(), 2);
    let blue = resolve_top(&blue);
    assert_eq!(blue.player(P1).life, 18);
    let bear = bf(&s, P1, &BEAR_CUB);
    let red = cast_by(&s, P1, &KINDLED_FURY, vec![obj(bear)]);
    assert_eq!(red.stack.len(), 1, "a red spell doesn't trigger it");
}

#[test]
fn obliterating_bolt() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, AJANI_CALLER_OF_THE_PRIDE])
        .hand(P0, &[OBLITERATING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let after = resolve_top(&cast0(&s, &OBLITERATING_BOLT, vec![obj(bear)]));
    assert!(after.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(!in_graveyard(&after, P1, &BEAR_CUB), "exiled instead");
    exiled(&after, &BEAR_CUB);
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let after = resolve_top(&cast0(&s, &OBLITERATING_BOLT, vec![obj(ajani)]));
    assert!(
        after
            .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
            .is_none()
    );
    exiled(&after, &AJANI_CALLER_OF_THE_PRIDE);
}

#[test]
fn raging_redcap() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGING_REDCAP])
        .build();
    let redcap = bf(&s, P0, &RAGING_REDCAP);
    assert!(s.has_keyword(redcap, Keyword::DoubleStrike));
    let s = attack_unblocked(&s, &[redcap]);
    assert_eq!(s.player(P1).life, 18, "1 damage twice");
}

#[test]
fn ravenous_giant() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[RAVENOUS_GIANT])
            .library(P0, &[MOUNTAIN]),
    );
    g.advance_to(2, Step::Upkeep);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert_eq!(g.life(P0), 19);
    assert_eq!(g.life(P1), 20);
}

#[test]
fn seize_the_spoils() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_THE_SPOILS, FOREST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(
        try_cast(&s, P0, &SEIZE_THE_SPOILS, vec![], Payment::default()).is_err(),
        "the discard is required"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = cast(
        &s,
        P0,
        &SEIZE_THE_SPOILS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::default()
        },
    );
    assert!(in_graveyard(&s, P0, &FOREST));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
}

#[test]
fn skyraker_giant() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYRAKER_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let giant = bf(&s, P0, &SKYRAKER_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(giant, Keyword::Reach));
    let s = attack(&s, P1, &[angel], P0);
    let s = block(&to_blocks(&s), P0, giant, angel);
    let s = after_combat(&s);
    assert_eq!(s.player(P0).life, 20, "blocked a flyer");
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

#[test]
fn slagstorm() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FIRE_ELEMENTAL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SLAGSTORM])
        .mana(P0, ManaType::Red, 3)
        .build();
    let creatures = resolve_top(&cast_mode(
        &s,
        P0,
        &SLAGSTORM,
        vec![],
        Payment::default(),
        Some(0),
    ));
    assert!(in_graveyard(&creatures, P0, &BEAR_CUB));
    assert!(in_graveyard(&creatures, P1, &SAVANNAH_LIONS));
    assert!(creatures.find_on_battlefield(P0, &FIRE_ELEMENTAL).is_some());
    assert_eq!(creatures.player(P1).life, 20);

    let players = resolve_top(&cast_mode(
        &s,
        P0,
        &SLAGSTORM,
        vec![],
        Payment::default(),
        Some(1),
    ));
    assert_eq!(players.player(P0).life, 17);
    assert_eq!(players.player(P1).life, 17);
    assert!(players.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn sure_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SURE_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &SURE_STRIKE, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn swab_goblin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SWAB_GOBLIN])
        .build();
    let goblin = bf(&s, P0, &SWAB_GOBLIN);
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(2), Some(2)));
    assert!(s.abilities_of(goblin).is_empty());
    let s = attack_unblocked(&s, &[goblin]);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn volley_veteran() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAB_GOBLIN, KRENKO_MOB_BOSS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, FRENZIED_GOBLIN])
        .hand(P0, &[VOLLEY_VETERAN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast0(&s, &VOLLEY_VETERAN, vec![]);
    let pending = resolve_top(&s);
    assert!(
        apply(
            &pending,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let s = resolve_top(&resolve_then_target(&s, vec![obj(angel)]));
    assert_eq!(
        s.object(angel).unwrap().damage,
        3,
        "three Goblins you control, the Veteran included"
    );
}
