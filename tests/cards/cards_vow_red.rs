//! Behaviour tests for the red Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Fearful Villager // Fearsome Werewolf: menace on both faces; daybound /
/// nightbound (rule 702.145b): cast at night, it enters transformed.
#[test]
fn fearful_villager_enters_as_fearsome_werewolf_at_night() {
    let s = Scenario::new()
        .hand(P0, &[FEARFUL_VILLAGER_FEARSOME_WEREWOLF])
        .mana(P0, ManaType::Red, 3)
        .day_night(DayNight::Night)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEARFUL_VILLAGER_FEARSOME_WEREWOLF,
        vec![],
        Payment::from_pool(),
    ));
    let id = s
        .find_on_battlefield(P0, &FEARFUL_VILLAGER_FEARSOME_WEREWOLF)
        .unwrap();
    assert_eq!(face_name(&s, id), "Fearsome Werewolf");
    assert_eq!(s.power(id), Some(4));
    assert!(s.has_keyword(id, Keyword::Menace));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// A daybound card's two faces: the front by day, the back after a turn with no spells.
fn faces(card: &OracleId, front: &str, fpt: (i32, i32), back: &str, bpt: (i32, i32)) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), front);
    assert_eq!(
        (s.power(id), s.toughness(id)),
        (Some(fpt.0), Some(fpt.1)),
        "{front}"
    );
    let n = next_turn(&s);
    assert_eq!(n.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&n, id), back);
    assert_eq!(
        (n.power(id), n.toughness(id)),
        (Some(bpt.0), Some(bpt.1)),
        "{back}"
    );
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

fn blood() -> CardDefinition {
    cards::token(&cards::token_ids::BLOOD).unwrap()
}

/// Sacrifices the Blood token `id` (the {1}, {T}, discard a Forest, sacrifice ability).
fn sac_blood(s: &GameState, id: ObjectId) -> GameState {
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(s, id, "Draw a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    activate(s, P0, id, i, vec![], pay).unwrap()
}

/// Alluring Suitor: transforms when you attack with exactly two creatures, and then makes {R}{R}.
#[test]
fn alluring_suitor_transforms_on_exactly_two_attackers() {
    for (n, transforms) in [(1, false), (2, true), (3, false)] {
        let mut b = Scenario::new().battlefield(P0, &[ALLURING_SUITOR_DEADLY_DANCER]);
        for _ in 1..n {
            b = b.battlefield(P0, &[GRIZZLY_BEARS]);
        }
        let s = b.build();
        let suitor = s
            .find_on_battlefield(P0, &ALLURING_SUITOR_DEADLY_DANCER)
            .unwrap();
        let mut attackers = vec![suitor];
        attackers.extend(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS));
        let s = attack_with(&s, &attackers);
        let s = settle(&s);
        assert_eq!(
            face_name(&s, suitor) == "Deadly Dancer",
            transforms,
            "{n} attackers"
        );
        if transforms {
            assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
            assert!(s.has_keyword(suitor, Keyword::Trample));
        }
    }
}

#[test]
fn deadly_dancer_pumps_itself_and_another_creature() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ALLURING_SUITOR_DEADLY_DANCER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let d = s
        .find_on_battlefield(P0, &ALLURING_SUITOR_DEADLY_DANCER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, d, "each get +1/+0");
    assert!(activate(&s, P0, d, i, vec![Target::Object(d)], Payment::from_pool()).is_err());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(d), Some(4));
    assert_eq!(s.power(bears), Some(3));
}

/// Ballista Watcher // Ballista Wielder.
#[test]
fn ballista_watcher_faces_and_pings() {
    faces(
        &BALLISTA_WATCHER_BALLISTA_WIELDER,
        "Ballista Watcher",
        (4, 3),
        "Ballista Wielder",
        (5, 5),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BALLISTA_WATCHER_BALLISTA_WIELDER])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let b = s
        .find_on_battlefield(P0, &BALLISTA_WATCHER_BALLISTA_WIELDER)
        .unwrap();
    let i = ability_index(&s, b, "deals 1 damage");
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(b).unwrap().tapped);
}

#[test]
fn ballista_wielder_stops_the_damaged_creature_blocking() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[BALLISTA_WATCHER_BALLISTA_WIELDER])
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .day_night(DayNight::Night)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let b = s
        .find_on_battlefield(P0, &BALLISTA_WATCHER_BALLISTA_WIELDER)
        .unwrap();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let i = ability_index(&s, b, "can't block");
    let s = resolve_top(
        &activate(&s, P0, b, i, vec![Target::Object(w)], Payment::from_pool()).unwrap(),
    );
    let s = attack_with(&s, &[b]);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: w,
                    attacker: b
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Belligerent Guest: trample; a Blood token on combat damage to a player.
#[test]
fn belligerent_guest_makes_blood_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLIGERENT_GUEST])
        .build();
    let g = s.find_on_battlefield(P0, &BELLIGERENT_GUEST).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = attack_with(&s, &[g]);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Blood Token"), 1);
}

/// Blood Hypnotist: sacrificing a Blood token stops a creature blocking, once each turn.
#[test]
fn blood_hypnotist_stops_blockers_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_HYPNOTIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, blood())
        .permanent(P0, blood())
        .hand(P0, &[FOREST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bloods: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Blood Token")
        .map(|o| o.id)
        .collect();
    let s = sac_blood(&s, bloods[0]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    // The trigger fires only once each turn: the second sacrifice asks for no target.
    let s = sac_blood(&s, bloods[1]);
    assert!(!matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

/// Blood Hypnotist can't block.
#[test]
fn blood_hypnotist_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOOD_HYPNOTIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let h = s.find_on_battlefield(P0, &BLOOD_HYPNOTIST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: h,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Blood Petal Celebrant: first strike only while attacking; a Blood token when it dies.
#[test]
fn blood_petal_celebrant_has_first_strike_when_attacking_and_leaves_blood() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_PETAL_CELEBRANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &BLOOD_PETAL_CELEBRANT).unwrap();
    assert!(!s.has_keyword(c, Keyword::FirstStrike));
    let attacking = attack_with(&s, &[c]);
    assert!(attacking.has_keyword(c, Keyword::FirstStrike));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(c)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Blood Token"), 1);
}

/// Bloody Betrayal: steal, untap, haste, and a Blood token.
#[test]
fn bloody_betrayal_steals_a_creature_and_makes_blood() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BLOODY_BETRAYAL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODY_BETRAYAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(stolen).unwrap().tapped);
    assert!(s.has_keyword(stolen, Keyword::Haste));
    assert_eq!(count(&s, P0, "Blood Token"), 1);
}

/// Cemetery Gatekeeper: a land play or spell sharing a card type with the exiled card costs that player 2.
#[test]
fn cemetery_gatekeeper_punishes_shared_card_types() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_GATEKEEPER, GRIZZLY_BEARS])
        .graveyard(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let plains = s.find_in_graveyard(P1, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEMETERY_GATEKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    let s = settle(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Plains")
    );
    // A creature spell shares no type with a land.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn cemetery_gatekeeper_hits_a_land_play() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_GATEKEEPER, FOREST])
        .graveyard(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let plains = s.find_in_graveyard(P1, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEMETERY_GATEKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    let s = settle(&s);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).life, 18, "a land shares the Land type");
}

/// Change of Fortune: discard your hand, then draw a card for each card you've discarded this turn.
#[test]
fn change_of_fortune_draws_per_card_discarded_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[CHANGE_OF_FORTUNE, FOREST, FOREST, SHOCK])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANGE_OF_FORTUNE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Creepy Puppeteer: with exactly one other attacker, may make it a 4/3.
#[test]
fn creepy_puppeteer_resizes_a_lone_companion() {
    for (others, fires) in [(0, false), (1, true), (2, false)] {
        let mut b = Scenario::new().battlefield(P0, &[CREEPY_PUPPETEER]);
        for _ in 0..others {
            b = b.battlefield(P0, &[GRIZZLY_BEARS]);
        }
        let s = b.build();
        let p = s.find_on_battlefield(P0, &CREEPY_PUPPETEER).unwrap();
        let mut attackers = vec![p];
        attackers.extend(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS));
        let s = attack_with(&s, &attackers);
        assert_eq!(
            !s.stack.is_empty() || s.pending.is_some(),
            fires,
            "{others} others"
        );
        if fires {
            let s = if s.pending.is_some() {
                s
            } else {
                resolve_top(&s)
            };
            let s = option(&s, P0, 1);
            let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
            assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
        }
    }
}

/// Daybreak Combatants: haste, and +2/+0 to a target creature on entering.
#[test]
fn daybreak_combatants_pumps_a_creature_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DAYBREAK_COMBATANTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAYBREAK_COMBATANTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(4));
    let c = s.find_on_battlefield(P0, &DAYBREAK_COMBATANTS).unwrap();
    assert!(s.has_keyword(c, Keyword::Haste));
}

/// Dominating Vampire: steals a creature with mana value up to the number of Vampires you control.
#[test]
fn dominating_vampire_limits_the_stolen_creature_by_vampires() {
    let s = Scenario::new()
        .hand(P0, &[DOMINATING_VAMPIRE])
        .battlefield(P1, &[GRIZZLY_BEARS, SEA_GATE_COLOSSUS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &SEA_GATE_COLOSSUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOMINATING_VAMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    // One Vampire (itself): mana value 1 or less; the Bears (2) are too expensive.
    for bad in [bears, big] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

#[test]
fn dominating_vampire_steals_with_enough_vampires() {
    let s = Scenario::new()
        .hand(P0, &[DOMINATING_VAMPIRE])
        .battlefield(P0, &[BELLIGERENT_GUEST])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOMINATING_VAMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(stolen).unwrap().tapped);
    assert!(s.has_keyword(stolen, Keyword::Haste));
}

/// End the Festivities: 1 damage to each opponent and each creature and planeswalker they control.
#[test]
fn end_the_festivities_hits_only_the_opponent_side() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, NISSA_OF_SHADOWED_BOUGHS])
        .hand(P0, &[END_THE_FESTIVITIES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let nissa = s
        .find_on_battlefield(P1, &NISSA_OF_SHADOWED_BOUGHS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &END_THE_FESTIVITIES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(theirs).unwrap().damage, 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert_eq!(s.object(nissa).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Falkenrath Celebrants: menace and two Blood tokens.
#[test]
fn falkenrath_celebrants_makes_two_blood() {
    let s = Scenario::new()
        .hand(P0, &[FALKENRATH_CELEBRANTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FALKENRATH_CELEBRANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Blood Token"), 2);
    let c = s.find_on_battlefield(P0, &FALKENRATH_CELEBRANTS).unwrap();
    assert!(s.has_keyword(c, Keyword::Menace));
}

/// Flame-Blessed Bolt: 2 damage to a creature or planeswalker; it's exiled if it would die.
#[test]
fn flame_blessed_bolt_exiles_what_it_kills() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SOARING_THOUGHT_THIEF])
        .hand(P0, &[FLAME_BLESSED_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FLAME_BLESSED_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAME_BLESSED_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Frenzied Devils: haste; +2/+2 for each noncreature spell you cast.
#[test]
fn frenzied_devils_grows_with_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FRENZIED_DEVILS])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let d = s.find_on_battlefield(P0, &FRENZIED_DEVILS).unwrap();
    assert!(s.has_keyword(d, Keyword::Haste));
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(d), Some(3));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.power(d), Some(5));
}

/// Honeymoon Hearse: tapping two creatures makes this Vehicle a 5/5 trampling creature.
#[test]
fn honeymoon_hearse_becomes_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HONEYMOON_HEARSE, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let h = s.find_on_battlefield(P0, &HONEYMOON_HEARSE).unwrap();
    assert!(s.power(h).is_none() || !s.characteristics(h).unwrap().is_creature());
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "becomes an artifact creature");
    let one = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears[0]])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, h, i, vec![], one).is_err());
    let two = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears[0], bears[1]])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, h, i, vec![], two).unwrap());
    assert!(s.characteristics(h).unwrap().is_creature());
    assert_eq!((s.power(h), s.toughness(h)), (Some(5), Some(5)));
    assert!(s.has_keyword(h, Keyword::Trample));
}

/// Hungry Ridgewolf: +1/+0 and trample while you control another Wolf or Werewolf.
#[test]
fn hungry_ridgewolf_needs_another_wolf_or_werewolf() {
    let alone = Scenario::new().battlefield(P0, &[HUNGRY_RIDGEWOLF]).build();
    let w = alone.find_on_battlefield(P0, &HUNGRY_RIDGEWOLF).unwrap();
    assert_eq!(alone.power(w), Some(2));
    assert!(!alone.has_keyword(w, Keyword::Trample));
    let two = Scenario::new()
        .battlefield(P0, &[HUNGRY_RIDGEWOLF, HUNGRY_RIDGEWOLF])
        .build();
    let w = two.find_all_on_battlefield(P0, &HUNGRY_RIDGEWOLF)[0];
    assert_eq!(two.power(w), Some(3));
    assert!(two.has_keyword(w, Keyword::Trample));
    let opp = Scenario::new()
        .battlefield(P0, &[HUNGRY_RIDGEWOLF])
        .battlefield(P1, &[HUNGRY_RIDGEWOLF])
        .build();
    let w = opp.find_on_battlefield(P0, &HUNGRY_RIDGEWOLF).unwrap();
    assert_eq!(opp.power(w), Some(2), "the other must be yours");
}

/// Ill-Tempered Loner: faces; deals damage back; pumps itself.
#[test]
fn ill_tempered_loner_faces_and_redirects_damage() {
    faces(
        &ILL_TEMPERED_LONER_HOWLPACK_AVENGER,
        "Ill-Tempered Loner",
        (3, 3),
        "Howlpack Avenger",
        (4, 4),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ILL_TEMPERED_LONER_HOWLPACK_AVENGER])
        .day_night(DayNight::Day)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let l = s
        .find_on_battlefield(P0, &ILL_TEMPERED_LONER_HOWLPACK_AVENGER)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(l)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "2 damage back");
}

#[test]
fn howlpack_avenger_redirects_damage_dealt_to_any_permanent_you_control() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[ILL_TEMPERED_LONER_HOWLPACK_AVENGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Chandra, Dressed to Kill: +1 mana and damage; +1 reveal a red card to cast; -7 emblem.
#[test]
fn chandra_plus_one_adds_mana_and_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_DRESSED_TO_KILL])
        .build();
    let c = s.find_on_battlefield(P0, &CHANDRA_DRESSED_TO_KILL).unwrap();
    let i = ability_index(&s, c, "Add {R}");
    let ping =
        resolve_top(&activate(&s, P0, c, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(ping.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(ping.player(P1).life, 19);
    // "Up to one": no target is fine too.
    let none = resolve_top(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    assert_eq!(none.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(none.player(P1).life, 20);
}

#[test]
fn chandra_plus_one_lets_you_cast_a_red_card_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_DRESSED_TO_KILL])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &CHANDRA_DRESSED_TO_KILL).unwrap();
    let i = ability_index(&s, c, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    let shock = exiled(&s, &SHOCK);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    // A nonred card on top can't be cast.
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_DRESSED_TO_KILL])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = s.find_on_battlefield(P0, &CHANDRA_DRESSED_TO_KILL).unwrap();
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

#[test]
fn chandra_minus_seven_exiles_five_and_makes_the_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_DRESSED_TO_KILL])
        .counters(P0, &CHANDRA_DRESSED_TO_KILL, CounterKind::Loyalty, 4)
        .library(P0, &[SHOCK, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = s.find_on_battlefield(P0, &CHANDRA_DRESSED_TO_KILL).unwrap();
    let i = ability_index(&s, c, "Exile the top five");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.exile.len(), 5);
    // Cast a red spell: the emblem deals damage equal to the mana spent.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16, "3 from the Bolt, 1 from the emblem");
}

/// Into the Night: it becomes night; discard any number of cards, then draw that many plus one.
#[test]
fn into_the_night_makes_night_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_NIGHT, FOREST, FOREST])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = resolve_top(&cast(&s, P0, &INTO_THE_NIGHT, vec![], Payment::from_pool()));
    assert_eq!(s.day_night, Some(DayNight::Night));
    let s = choose(&s, P0, forests);
    assert_eq!(s.player(P0).hand.len(), 3, "two discarded, three drawn");
}

/// Kessig Flamebreather: 1 damage to each opponent for each noncreature spell.
#[test]
fn kessig_flamebreather_pings_for_noncreature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_FLAMEBREATHER])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Kessig Wolfrider: menace; exile three cards from your graveyard for a 3/2 Wolf.
#[test]
fn kessig_wolfrider_makes_a_wolf_from_three_graveyard_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_WOLFRIDER])
        .graveyard(P0, &[FOREST, FOREST, FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let w = s.find_on_battlefield(P0, &KESSIG_WOLFRIDER).unwrap();
    assert!(s.has_keyword(w, Keyword::Menace));
    let i = ability_index(&s, w, "Create a 3/2 red Wolf");
    let gy: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let two = Payment {
        additional: gy[..2]
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, w, i, vec![], two).is_err());
    let three = Payment {
        additional: gy[..3]
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, w, i, vec![], three).unwrap());
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(3), Some(2)));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Lacerate Flesh: 4 damage to a creature and a Blood token for each point of excess.
#[test]
fn lacerate_flesh_makes_blood_for_excess_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[LACERATE_FLESH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let warrior = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let after = resolve_top(&cast(
        &s,
        P0,
        &LACERATE_FLESH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(
        count(&after, P0, "Blood Token"),
        2,
        "4 damage to a 2-toughness creature"
    );
    let big = resolve_top(&cast(
        &s,
        P0,
        &LACERATE_FLESH,
        vec![Target::Object(warrior)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&big, P0, "Blood Token"), 0, "no excess");
}

/// Lambholt Raconteur // Lambholt Ravager.
#[test]
fn lambholt_raconteur_pings_for_noncreature_spells() {
    faces(
        &LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER,
        "Lambholt Raconteur",
        (2, 4),
        "Lambholt Ravager",
        (4, 4),
    );
    for (transformed, dmg) in [(false, 1), (true, 2)] {
        let mut b = Scenario::new();
        b = if transformed {
            b.battlefield_transformed(P0, &[LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER])
                .day_night(DayNight::Night)
        } else {
            b.battlefield(P0, &[LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER])
                .day_night(DayNight::Day)
        };
        let s = b.hand(P0, &[SHOCK]).mana(P0, ManaType::Red, 1).build();
        let s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, 18 - dmg, "transformed: {transformed}");
    }
}

/// Lightning Wolf: first strike at sorcery speed only.
#[test]
fn lightning_wolf_gains_first_strike_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_WOLF])
        .mana(P0, ManaType::Red, 2)
        .build();
    let w = s.find_on_battlefield(P0, &LIGHTNING_WOLF).unwrap();
    let i = ability_index(&s, w, "first strike");
    let s2 = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert!(s2.has_keyword(w, Keyword::FirstStrike));
    let off = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LIGHTNING_WOLF])
        .mana(P0, ManaType::Red, 2)
        .build();
    let w = off.find_on_battlefield(P0, &LIGHTNING_WOLF).unwrap();
    assert!(activate(&off, P0, w, i, vec![], Payment::from_pool()).is_err());
}

/// Magma Pummeler: enters with X counters; damage is prevented and removes counters, then hits a target.
#[test]
fn magma_pummeler_turns_damage_into_counters_and_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAGMA_PUMMELER])
        .counters(P0, &MAGMA_PUMMELER, CounterKind::PlusOnePlusOne, 3)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let m = s.find_on_battlefield(P0, &MAGMA_PUMMELER).unwrap();
    assert_eq!(s.power(m), Some(3));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(m)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    println!(
        "PENDING {:?} STACK {:?}",
        s.pending,
        s.stack
            .iter()
            .map(|e| format!("{:?}", e.targets))
            .collect::<Vec<_>>()
    );
    let s = settle(&s);
    assert_eq!(s.object(m).unwrap().damage, 0, "the damage was prevented");
    assert_eq!(s.power(m), Some(1), "two counters removed");
    assert_eq!(s.player(P1).life, 18, "and dealt to the opponent");
}

/// Magma Pummeler: with fewer counters than the damage, it removes what it has and deals that much.
#[test]
fn magma_pummeler_removes_only_the_counters_it_has() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAGMA_PUMMELER])
        .counters(P0, &MAGMA_PUMMELER, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let m = s.find_on_battlefield(P0, &MAGMA_PUMMELER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(m)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(
        s.player(P1).life,
        19,
        "one counter removed, one damage dealt"
    );
    // It has no counters left, so it is a 0/0 and dies.
    assert!(s.find_in_graveyard(P0, &MAGMA_PUMMELER).is_some());
}

/// Manaform Hellkite: a flying hasty Dragon Illusion sized by the mana spent, exiled at end of turn.
#[test]
fn manaform_hellkite_makes_a_sized_dragon_illusion() {
    let s = Scenario::new()
        .battlefield(P0, &[MANAFORM_HELLKITE])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let h = s.find_on_battlefield(P0, &MANAFORM_HELLKITE).unwrap();
    assert!(s.has_keyword(h, Keyword::Flying));
    // A creature spell makes nothing.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(count(&s, P0, "Dragon Illusion Token"), 0);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let d = s
        .find_on_battlefield_named(P0, "Dragon Illusion Token")
        .unwrap();
    assert_eq!(
        (s.power(d), s.toughness(d)),
        (Some(1), Some(1)),
        "Shock cost one mana"
    );
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Haste));
    // Exiled at the beginning of the next end step.
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Dragon Illusion Token"), 0);
}

/// Markov Retribution: one or both modes.
#[test]
fn markov_retribution_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BELLIGERENT_GUEST, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MARKOV_RETRIBUTION])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &MARKOV_RETRIBUTION).unwrap();
    let guest = s.find_on_battlefield(P0, &BELLIGERENT_GUEST).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_modes(vec![], vec![]).is_err(), "at least one mode");
    let pump = resolve_top(&cast_modes(vec![0], vec![]).unwrap());
    assert_eq!(pump.power(mine), Some(3));
    // The Bears aren't a Vampire; the Guest is.
    assert!(cast_modes(vec![1], vec![Target::Object(mine), Target::Object(theirs)]).is_err());
    let hit = resolve_top(
        &cast_modes(vec![1], vec![Target::Object(guest), Target::Object(theirs)]).unwrap(),
    );
    assert!(
        hit.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "3 damage"
    );
    // The same Vampire can't be both.
    assert!(cast_modes(vec![1], vec![Target::Object(guest), Target::Object(guest)]).is_err());
    let both = resolve_top(
        &cast_modes(
            vec![0, 1],
            vec![Target::Object(guest), Target::Object(theirs)],
        )
        .unwrap(),
    );
    assert!(both.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(both.power(mine), Some(3));
}

/// Olivia's Attendants: Blood tokens for the damage dealt; {2}{R}: 1 damage.
#[test]
fn olivias_attendants_makes_blood_equal_to_the_damage_it_deals() {
    let s = Scenario::new()
        .battlefield(P0, &[OLIVIAS_ATTENDANTS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let a = s.find_on_battlefield(P0, &OLIVIAS_ATTENDANTS).unwrap();
    let i = ability_index(&s, a, "deals 1 damage");
    let s = resolve_top(
        &activate(&s, P0, a, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(count(&s, P0, "Blood Token"), 1);
    // Combat damage of 6 makes six more.
    let s = attack_with(&s, &[a]);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Blood Token"), 7);
}

/// Pyre Spawn: 3 damage to any target when it dies.
#[test]
fn pyre_spawn_deals_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRE_SPAWN])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let p = s.find_on_battlefield(P0, &PYRE_SPAWN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(p)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(p)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &PYRE_SPAWN).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Reckless Impulse: exile the top two cards; play them until the end of your next turn.
#[test]
fn reckless_impulse_lets_you_play_the_exiled_cards() {
    let s = Scenario::new()
        .hand(P0, &[RECKLESS_IMPULSE])
        .library(P0, &[FOREST, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKLESS_IMPULSE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rending Flame: 5 damage to a creature or planeswalker; 2 more to a Spirit's controller.
#[test]
fn rending_flame_hits_a_spirits_controller_too() {
    let spirit = CardDefinition::creature(
        OracleId::new("test-spirit"),
        "VR Spirit",
        "{1}",
        &["Spirit"],
        1,
        1,
    );
    let s = Scenario::new()
        .permanent(P1, spirit)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RENDING_FLAME, RENDING_FLAME])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sp = s.find_on_battlefield_named(P1, "VR Spirit").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let on_spirit = resolve_top(&cast(
        &s,
        P0,
        &RENDING_FLAME,
        vec![Target::Object(sp)],
        Payment::from_pool(),
    ));
    assert_eq!(on_spirit.player(P1).life, 18);
    let on_bears = resolve_top(&cast(
        &s,
        P0,
        &RENDING_FLAME,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(on_bears.player(P1).life, 20);
    assert!(
        try_cast(
            &s,
            P0,
            &RENDING_FLAME,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Runebound Wolf: damage to target opponent equal to your Wolves and Werewolves.
#[test]
fn runebound_wolf_counts_wolves_and_werewolves() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RUNEBOUND_WOLF,
                HUNGRY_RIDGEWOLF,
                ILL_TEMPERED_LONER_HOWLPACK_AVENGER,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HUNGRY_RIDGEWOLF])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let w = s.find_on_battlefield(P0, &RUNEBOUND_WOLF).unwrap();
    let i = ability_index(&s, w, "deals damage equal to");
    let s = resolve_top(
        &activate(&s, P0, w, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17, "three of yours");
}

/// Sanguine Statuette: a Blood token on entering; sacrificing Blood may animate it.
#[test]
fn sanguine_statuette_becomes_a_creature_when_blood_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[SANGUINE_STATUETTE, FOREST])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SANGUINE_STATUETTE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Blood Token"), 1);
    let blood = s.find_on_battlefield_named(P0, "Blood Token").unwrap();
    let st = s.find_on_battlefield(P0, &SANGUINE_STATUETTE).unwrap();
    let s = sac_blood(&s, blood);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!((s.power(st), s.toughness(st)), (Some(3), Some(3)));
    assert!(s.has_keyword(st, Keyword::Haste));
    assert!(s.characteristics(st).unwrap().has_subtype("Vampire"));
}

/// Stensia Uprising: a 1/1 Human each end step; with exactly thirteen permanents, sacrifice for 7.
#[test]
fn stensia_uprising_makes_a_human_and_can_blast_at_thirteen() {
    let s = Scenario::new()
        .battlefield(P0, &[STENSIA_UPRISING])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Human Token"), 1);
    assert!(s.find_on_battlefield(P0, &STENSIA_UPRISING).is_some());
    // Thirteen after the token: Uprising + 11 Forests + the Human.
    let mut b = Scenario::new().battlefield(P0, &[STENSIA_UPRISING]);
    for _ in 0..11 {
        b = b.battlefield(P0, &[FOREST]);
    }
    let s = b
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = resolve_top(&s);
    let uprising = s.find_on_battlefield(P0, &STENSIA_UPRISING).unwrap();
    let s = choose(&s, P0, vec![uprising]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &STENSIA_UPRISING).is_none());
    assert_eq!(s.player(P1).life, 13);
}

/// Vampires' Vengeance: 2 damage to each non-Vampire creature; a Blood token.
#[test]
fn vampires_vengeance_spares_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLIGERENT_GUEST])
        .battlefield(P1, &[GRIZZLY_BEARS, VOLDAREN_EPICURE])
        .hand(P0, &[VAMPIRES_VENGEANCE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAMPIRES_VENGEANCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &VOLDAREN_EPICURE).is_some());
    assert!(s.find_on_battlefield(P0, &BELLIGERENT_GUEST).is_some());
    assert_eq!(count(&s, P0, "Blood Token"), 1);
}

/// Voldaren Epicure: 1 damage to each opponent and a Blood token.
#[test]
fn voldaren_epicure_pings_and_makes_blood() {
    let s = Scenario::new()
        .hand(P0, &[VOLDAREN_EPICURE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &VOLDAREN_EPICURE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(count(&s, P0, "Blood Token"), 1);
}

/// Volatile Arsonist: menace, haste; hits up to one creature, player and planeswalker when attacking.
#[test]
fn volatile_arsonist_faces_and_attack_damage() {
    faces(
        &VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST,
        "Volatile Arsonist",
        (4, 4),
        "Dire-Strain Anarchist",
        (5, 5),
    );
    let s = Scenario::new()
        .battlefield(P0, &[VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST])
        .battlefield(P1, &[GRIZZLY_BEARS, NISSA_OF_SHADOWED_BOUGHS])
        .day_night(DayNight::Day)
        .build();
    let a = s
        .find_on_battlefield(P0, &VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let nissa = s
        .find_on_battlefield(P1, &NISSA_OF_SHADOWED_BOUGHS)
        .unwrap();
    assert!(s.has_keyword(a, Keyword::Menace) && s.has_keyword(a, Keyword::Haste));
    let s = attack_with(&s, &[a]);
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(bears),
            Target::Player(P1),
            Target::Object(nissa),
        ],
    );
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(nissa).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Weary Prisoner // Wrathful Jailbreaker: defender by day; attacks each combat at night.
#[test]
fn weary_prisoner_faces_and_defender() {
    faces(
        &WEARY_PRISONER_WRATHFUL_JAILBREAKER,
        "Weary Prisoner",
        (2, 6),
        "Wrathful Jailbreaker",
        (6, 6),
    );
    let s = Scenario::new()
        .battlefield(P0, &[WEARY_PRISONER_WRATHFUL_JAILBREAKER])
        .day_night(DayNight::Day)
        .build();
    let p = s
        .find_on_battlefield(P0, &WEARY_PRISONER_WRATHFUL_JAILBREAKER)
        .unwrap();
    assert!(s.has_keyword(p, Keyword::Defender));
    let night = Scenario::new()
        .battlefield_transformed(P0, &[WEARY_PRISONER_WRATHFUL_JAILBREAKER])
        .day_night(DayNight::Night)
        .build();
    let j = night
        .find_on_battlefield(P0, &WEARY_PRISONER_WRATHFUL_JAILBREAKER)
        .unwrap();
    assert!(!night.has_keyword(j, Keyword::Defender));
    // It must attack: declaring no attackers is refused.
    let s = advance_until(&night, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Curse of Hospitality: "Creatures attacking enchanted player have
/// trample." and "Whenever a creature deals combat damage to enchanted
/// player, that player exiles the top card of their library. Until end of
/// turn, that creature's controller may play that card ..." (rules 508.1b,
/// 702.5d)
#[test]
fn curse_of_hospitality_gives_trample_and_lets_the_attacker_play_their_card() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_HOSPITALITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_HOSPITALITY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let forest = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(
        s.find_all_on_battlefield(P0, &FOREST).len(),
        1,
        "P0 played P1's Forest"
    );
}

#[test]
fn voltaic_visionary_transforms_when_its_exiled_card_is_played() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLTAIC_VISIONARY_VOLT_CHARGED_BERSERKER])
        .library(P0, &[MOUNTAIN])
        .build();
    let id = s
        .find_on_battlefield(P0, &VOLTAIC_VISIONARY_VOLT_CHARGED_BERSERKER)
        .unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, life - 2);
    let mountain = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Exile && o.card.name == "Mountain")
        .unwrap()
        .id;
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert_eq!(s.stack.len(), 1, "playing the exiled card triggers");
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Volt-Charged Berserker");
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
}

/// Hungry Ridgewolf: "another Wolf or Werewolf you control" counts any
/// Wolf or Werewolf permanent, a noncreature changeling artifact too.
#[test]
fn hungry_ridgewolf_counts_a_noncreature_wolf() {
    let alone = Scenario::new().battlefield(P0, &[HUNGRY_RIDGEWOLF]).build();
    let wolf = alone.find_on_battlefield(P0, &HUNGRY_RIDGEWOLF).unwrap();
    assert!(!alone.has_keyword(wolf, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[HUNGRY_RIDGEWOLF, FIRDOCH_CORE])
        .build();
    let wolf = s.find_on_battlefield(P0, &HUNGRY_RIDGEWOLF).unwrap();
    assert!(s.has_keyword(wolf, Keyword::Trample));
    assert_eq!(s.power(wolf), Some(3));
}

/// Alchemist's Gambit, cast for `cleave` or its mana cost: in the extra
/// turn, before combat.
fn alchemists_extra_turn(cleave: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ALCHEMISTS_GAMBIT, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = pool_for(s, P0, if cleave { "{4}{U}{U}{R}" } else { "{1}{R}{R}" }).build();
    let payment = Payment {
        alternative: cleave.then_some(AlternativeCost::Cleave),
        ..Payment::from_pool()
    };
    let turn = s.turn.number;
    let s = settle(&cast(&s, P0, &ALCHEMISTS_GAMBIT, vec![], payment));
    // Rule 608.2n: exiled as it resolves.
    exiled(&s, &ALCHEMISTS_GAMBIT);
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.turn.active_player, P0);
    s
}

/// Alchemist's Gambit: an extra turn during which damage can't be
/// prevented; you lose at its end step, unless it was cleaved.
#[test]
fn alchemists_gambit_loses_at_the_extra_turns_end_unless_cleaved() {
    for cleave in [false, true] {
        let s = alchemists_extra_turn(cleave);
        // P1's Healing Salve prevents nothing.
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::White, 1)
            .hand(P1, &[HEALING_SALVE])
            .add_to(&s);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = act(&s, GameAction::pass(P0));
        let salve = s.find_in_hand(P1, &HEALING_SALVE).unwrap();
        let s = act(
            &s,
            GameAction::cast(P1, salve)
                .mode(1)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
        );
        let s = settle(&s);
        assert_eq!(s.player(P1).life, 17);
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = settle(&s);
        assert_eq!(s.player(P0).in_game(), cleave);
        if cleave {
            // Damage can be prevented again afterwards.
            let s = advance_until(&s, |s| {
                s.turn.active_player == P1
                    && s.turn.step == Step::PrecombatMain
                    && s.priority.is_some()
            });
            assert!(s.player(P0).in_game());
        }
    }
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, and can still block.
#[test]
fn ballista_wielder_lets_a_creature_it_dealt_no_damage_block() {
    for (creature, blocks) in [(CHO_MANNO_REVOLUTIONARY, true), (HILL_GIANT, false)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield_transformed(P0, &[BALLISTA_WATCHER_BALLISTA_WIELDER])
            .battlefield(P1, std::slice::from_ref(&creature))
            .build();
        let wielder = bf(&s, P0, &BALLISTA_WATCHER_BALLISTA_WIELDER);
        let target = bf(&s, P1, &creature);
        let at = vec![Target::Object(target)];
        let s = resolve_top(&activate(&s, P0, wielder, 0, at, Payment::from_pool()).unwrap());
        let asked = |s: &GameState, attackers: bool| match &s.pending {
            Some(Decision::DeclareAttackers { .. }) => attackers,
            Some(Decision::DeclareBlockers { .. }) => !attackers,
            _ => s.turn.step == Step::EndOfCombat,
        };
        let s = attack(&advance_until(&s, |s| asked(s, true)), P0, &[wielder], P1);
        let s = advance_until(&s, |s| asked(s, false));
        let options = queries::block_options(&s, P1);
        let can = options
            .iter()
            .any(|o| o.blocker == target && !o.attackers.is_empty());
        assert_eq!(can, blocks);
    }
}
