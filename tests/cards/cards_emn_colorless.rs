//! Behaviour tests for the colorless Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Eternal Scourge: targeted by an opponent's spell, it's exiled (the Bolt
/// then has no target); on its owner's turn it's cast from exile.
#[test]
fn eternal_scourge_is_exiled_and_cast_again() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[ETERNAL_SCOURGE, FOREST, FOREST, FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let scourge = bf(&s, P0, &ETERNAL_SCOURGE);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(scourge)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &ETERNAL_SCOURGE).is_none());
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Eternal Scourge")
        .expect("exiled");
    let forests: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &ETERNAL_SCOURGE).is_some());
}

/// Eternal Scourge: its own controller's spell doesn't exile it.
#[test]
fn eternal_scourge_ignores_its_controllers_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ETERNAL_SCOURGE])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let scourge = bf(&s, P0, &ETERNAL_SCOURGE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(scourge)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(scourge), Some(6));
}

/// Slayer's Cleaver: +3/+1, and an Eldrazi able to block it must; another
/// creature needn't.
#[test]
fn slayers_cleaver_must_be_blocked_by_an_eldrazi() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS, SLAYERS_CLEAVER])
        .battlefield(P1, &[ETERNAL_SCOURGE, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cleaver = bf(&s, P0, &SLAYERS_CLEAVER);
    let scourge = bf(&s, P1, &ETERNAL_SCOURGE);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cleaver,
            ability_index(&s, cleaver, "Equip"),
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[bears], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |pairs: &[(ObjectId, ObjectId)]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                pairs
                    .iter()
                    .map(|(b, a)| BlockDeclaration {
                        blocker: *b,
                        attacker: *a,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&[]).is_err(), "the Eldrazi must block");
    assert!(
        blocks(&[(lions, bears)]).is_err(),
        "the Lions aren't Eldrazi"
    );
    assert!(blocks(&[(scourge, bears)]).is_ok());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn mana_ability_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// Cathar's Shield: +0/+3 and vigilance; equip {3}.
#[test]
fn cathars_shield_gives_toughness_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHARS_SHIELD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let shield = bf(&s, P0, &CATHARS_SHIELD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, shield, "Equip");
    let s =
        resolve_top(&activate(&s, P0, shield, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (2, 5));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Cultist's Staff: +2/+2; equip {3}.
#[test]
fn cultists_staff_gives_plus_two_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CULTISTS_STAFF, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let staff = bf(&s, P0, &CULTISTS_STAFF);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, staff, "Equip");
    let s =
        resolve_top(&activate(&s, P0, staff, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Cryptolith Fragment: enters tapped; {T}: add one mana of any color and each
/// player loses 1 life (a mana ability).
#[test]
fn cryptolith_fragment_taps_for_mana_and_drains_everyone() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL,
        vec![],
        Payment::from_pool(),
    ));
    let frag = bf(&s, P0, &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL);
    assert!(s.object(frag).unwrap().tapped);
    let on = Scenario::new()
        .battlefield(P0, &[CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL])
        .build();
    let frag = bf(&on, P0, &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL);
    let i = mana_ability_index(&on, frag);
    let after = activate_for_mana(&on, P0, frag, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(life(&after, P0), 19);
    assert_eq!(life(&after, P1), 19);
    assert!(
        after.stack.is_empty(),
        "a mana ability doesn't use the stack"
    );
    assert_eq!(after.player(P0).mana_pool.total(), 1);
}

/// Cryptolith Fragment: at your upkeep, if each player has 10 or less life it
/// transforms; with an 11 it doesn't.
#[test]
fn cryptolith_fragment_transforms_when_everyone_is_low() {
    let position = |l0: i32, l1: i32| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL])
            .life(P0, l0)
            .life(P1, l1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = position(10, 10);
    let frag = bf(&s, P0, &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, frag), "Aurora of Emrakul");
    assert_eq!(pt(&s, frag), (1, 4));
    assert!(s.has_keyword(frag, Keyword::Flying));
    assert!(s.has_keyword(frag, Keyword::Deathtouch));
    let high = position(10, 11);
    let frag = bf(&high, P0, &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL);
    let high = advance_until(&high, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert_eq!(face_name(&high, frag), "Cryptolith Fragment");
}

/// Aurora of Emrakul: whenever it attacks, each opponent loses 3 life.
#[test]
fn aurora_of_emrakul_drains_three_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL])
        .build();
    let aurora = bf(&s, P0, &CRYPTOLITH_FRAGMENT_AURORA_OF_EMRAKUL);
    let s = attack(&s, P0, &[aurora], P1);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 20);
}

/// Geist-Fueled Scarecrow: your creature spells cost {1} more; noncreature
/// spells and the opponent's creature spells don't.
#[test]
fn geist_fueled_scarecrow_taxes_your_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GEIST_FUELED_SCARECROW])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[GEIST_FUELED_SCARECROW])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let rich = Scenario::new()
        .battlefield(P0, &[GEIST_FUELED_SCARECROW])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    assert!(try_cast(&rich, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GEIST_FUELED_SCARECROW])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    assert!(try_cast(&theirs, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Lupine Prototype: can't attack or block unless a player has no cards in
/// hand.
#[test]
fn lupine_prototype_needs_an_empty_hand_somewhere() {
    let position = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LUPINE_PROTOTYPE])
            .hand(P0, mine)
            .hand(P1, theirs)
            .build()
    };
    let s = position(&[GRIZZLY_BEARS], &[GRIZZLY_BEARS]);
    let proto = bf(&s, P0, &LUPINE_PROTOTYPE);
    assert!(try_declare_attack(&s, P0, &[proto], P1).is_err());
    let mine_empty = position(&[], &[GRIZZLY_BEARS]);
    let proto = bf(&mine_empty, P0, &LUPINE_PROTOTYPE);
    assert!(try_declare_attack(&mine_empty, P0, &[proto], P1).is_ok());
    let theirs_empty = position(&[GRIZZLY_BEARS], &[]);
    let proto = bf(&theirs_empty, P0, &LUPINE_PROTOTYPE);
    assert!(try_declare_attack(&theirs_empty, P0, &[proto], P1).is_ok());
}

#[test]
fn lupine_prototype_blocks_only_with_an_empty_hand_somewhere() {
    let position = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[LUPINE_PROTOTYPE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, mine)
            .hand(P1, theirs)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[bears], P1);
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    let s = position(&[GRIZZLY_BEARS], &[GRIZZLY_BEARS]);
    let proto = bf(&s, P1, &LUPINE_PROTOTYPE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(proto, bears)]).is_err());
    let s = position(&[], &[GRIZZLY_BEARS]);
    let proto = bf(&s, P1, &LUPINE_PROTOTYPE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(proto, bears)]).is_ok());
}

/// Soul Separator: exile a creature card from your graveyard; a 1/1 flying
/// Spirit copy of it, and a black Zombie with its power and toughness.
#[test]
fn soul_separator_copies_the_card_and_makes_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_SEPARATOR])
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let sep = bf(&s, P0, &SOUL_SEPARATOR);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let i = ability_index(&s, sep, "Exile target creature card");
    assert!(activate(&s, P0, sep, i, vec![obj(forest)], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, sep, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SOUL_SEPARATOR).is_none());
    let copy = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .expect("the copy");
    assert_eq!(pt(&s, copy), (1, 1));
    assert!(s.has_keyword(copy, Keyword::Flying));
    assert!(s.characteristics(copy).unwrap().has_subtype("Spirit"));
    let zombie = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .expect("the Zombie");
    assert_eq!(pt(&s, zombie), (4, 4));
    assert!(
        s.characteristics(zombie)
            .unwrap()
            .colors
            .contains(&Color::Black)
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Stitcher's Graft: +3/+3; the equipped creature that attacks doesn't untap.
#[test]
fn stitchers_graft_pumps_and_keeps_the_attacker_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STITCHERS_GRAFT, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_all(&s);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "didn't untap");
}

/// Stitcher's Graft: moving it to another creature sacrifices the one it left.
#[test]
fn stitchers_graft_sacrifices_what_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .attached(P0, &STITCHERS_GRAFT, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let graft = bf(&s, P0, &STITCHERS_GRAFT);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let i = ability_index(&s, graft, "Equip");
    let s = activate(&s, P0, graft, i, vec![obj(lions)], Payment::from_pool()).unwrap();
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(pt(&s, lions), (5, 4));
}

/// Terrarion: enters tapped; {2}, {T}, sacrifice: two mana in any combination
/// of colors; drawing a card when it goes to a graveyard from the battlefield.
#[test]
fn terrarion_enters_tapped_and_draws_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[TERRARION])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TERRARION, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P0, &TERRARION)).unwrap().tapped);
    // Sacrificed to a cost elsewhere: it dies and draws a card.
    let s = Scenario::new()
        .battlefield(P0, &[TERRARION])
        .hand(P0, &[ANGELIC_PURGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let terrarion = bf(&s, P0, &TERRARION);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_all(
        &cast_from(
            &s,
            P0,
            s.find_in_hand(P0, &ANGELIC_PURGE).unwrap(),
            vec![obj(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(terrarion)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
}

#[test]
fn terrarion_sacrifices_for_two_mana_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRARION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = bf(&s, P0, &TERRARION);
    let i = mana_ability_index(&s, t);
    let s = activate(
        &s,
        P0,
        t,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: t,
                ability: i,
                mana: vec![ManaType::Blue, ManaType::Blue],
            }],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &TERRARION).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
}

/// Thirsting Axe: +4/+0; at your end step the equipped creature is sacrificed
/// unless it dealt combat damage to a creature this turn.
#[test]
fn thirsting_axe_sacrifices_a_creature_that_didnt_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THIRSTING_AXE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (6, 2));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &THIRSTING_AXE).is_some());
}

#[test]
fn thirsting_axe_keeps_a_creature_that_hurt_a_creature() {
    let chump = CardDefinition::creature_token("Chump", &[Color::White], &["Spirit"], 1, 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THIRSTING_AXE, P0, &GRIZZLY_BEARS)
        .permanent(P1, chump)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let chump = s.find_on_battlefield_named(P1, "Chump").unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, chump, bears);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield_named(P1, "Chump").is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn thirsting_axe_triggers_when_only_a_player_was_hit() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THIRSTING_AXE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = through_end_step(&s);
    assert_eq!(life(&s, P1), 14);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Geier Reach Sanitarium: {T}: add {C}; {2}, {T}: each player draws a card,
/// then discards a card.
#[test]
fn geier_reach_sanitarium_loots_for_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[GEIER_REACH_SANITARIUM, FOREST, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SAVANNAH_LIONS])
        .library(P0, &[LIGHTNING_BOLT])
        .library(P1, &[DIVINATION])
        .build();
    let land = bf(&s, P0, &GEIER_REACH_SANITARIUM);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, land, "Each player draws a card");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::tap(&forests)).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: PlayerId(0),
            ..
        })
    ));
    // Rule 608.2e: everyone draws, then everyone discards.
    assert!(s.find_in_hand(P1, &DIVINATION).is_some());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &DIVINATION).is_some());
}

/// Nephalia Academy: an opponent's Mind Rot: you may reveal a discarded
/// card and put it on top of your library instead; your own discard isn't
/// replaced.
#[test]
fn nephalia_academy_saves_a_card_an_opponent_makes_you_discard() {
    let s = Scenario::new()
        .hand(P0, &[MIND_ROT])
        .battlefield(P1, &[NEPHALIA_ACADEMY])
        .hand(P1, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::DiscardToLibrary { .. },
            ..
        })
    ));
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P1, vec![shivan]);
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
    assert!(s.object(top).unwrap().known_to.contains(&P0), "revealed");
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_none());
    let academy = bf(&s, P1, &NEPHALIA_ACADEMY);
    assert_eq!(s.abilities_of(academy).len(), 2);
}

/// {1} less for each card type in your graveyard; the trigger resolves
/// first: you control the opponent's next turn, then they take an extra
/// turn on their own.
#[test]
fn emrakul_the_promised_end_takes_a_turn_and_gives_one_back() {
    let position = |mana: u32| {
        Scenario::new()
            .hand(P0, &[EMRAKUL_THE_PROMISED_END])
            // Artifact, creature, instant, land: two creatures are one type.
            .graveyard(
                P0,
                &[
                    MINDSLAVER,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    FOREST,
                ],
            )
            .graveyard(P1, &[DIVINATION])
            .mana(P0, ManaType::Colorless, mana)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let emrakul = &EMRAKUL_THE_PROMISED_END;
    assert!(try_cast(&position(8), P0, emrakul, vec![], Payment::from_pool()).is_err());
    let s = cast(&position(9), P0, emrakul, vec![], Payment::from_pool());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, emrakul).is_none());
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, emrakul).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(13), Some(13)));
    let mut turns = vec![];
    let mut now = s;
    for n in 2..=4 {
        now = advance_until(&now, |s| {
            s.turn.number == n && s.turn.step == mtg_engine::turn::Step::Upkeep
        });
        turns.push((now.turn.active_player, now.decides_for(P1)));
    }
    assert_eq!(turns, [(P1, P0), (P1, P1), (P0, P1)]);
}

/// Protection from instants: an instant can't target it, a sorcery can.
#[test]
fn emrakul_the_promised_end_has_protection_from_instants() {
    let s = Scenario::new()
        .battlefield(P1, &[EMRAKUL_THE_PROMISED_END])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s
        .find_on_battlefield(P1, &EMRAKUL_THE_PROMISED_END)
        .unwrap();
    let on = vec![Target::Object(id)];
    assert!(try_cast(&s, P0, &DOOM_BLADE, on, Payment::from_pool()).is_err());
}
