//! Behaviour tests for the colorless Innistrad (ISD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Blazing Torch: can't be blocked by Vampires or Zombies; {T}, sacrifice
/// the Torch: 2 damage to any target.
#[test]
fn blazing_torch_equips_deals_damage_and_evades_vampires_and_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAZING_TORCH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let torch = s.find_on_battlefield(P0, &BLAZING_TORCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let eq = ability_index(&s, torch, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            torch,
            eq,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let i = ability_index(&s, bears, "Sacrifice Blazing Torch");
    let s = settle(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(torch)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &BLAZING_TORCH).is_none());

    // Evasion: attack with the equipped creature.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ADANTO_VANGUARD, ABATTOIR_GHOUL, BEAR_CUB])
        .attached(P0, &BLAZING_TORCH, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vamp = s.find_on_battlefield(P1, &ADANTO_VANGUARD).unwrap();
    let zombie = s.find_on_battlefield(P1, &ABATTOIR_GHOUL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(vamp, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(zombie, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cub, bears)]).is_ok());
}

/// Butcher's Cleaver: +3/+0; lifelink only on a Human.
#[test]
fn butchers_cleaver_gives_lifelink_to_humans() {
    for (target, power, lifelink) in [(GRIZZLY_BEARS, 5, false), (DOOMED_TRAVELER, 4, true)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&target))
            .attached(P0, &BUTCHERS_CLEAVER, P0, &target)
            .build();
        let c = s.find_on_battlefield(P0, &target).unwrap();
        assert_eq!(s.power(c), Some(power));
        assert_eq!(s.has_keyword(c, Keyword::Lifelink), lifelink);
    }
    let _ = stats;
}

/// Cellar Door: the bottom card goes to the graveyard; a creature card
/// makes you a Zombie.
#[test]
fn cellar_door_makes_a_zombie_for_a_creature_card() {
    for (bottom, zombies) in [(GRIZZLY_BEARS, 1), (SHOCK, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[CELLAR_DOOR])
            .library(P1, &[FOREST, bottom.clone()])
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let d = s.find_on_battlefield(P0, &CELLAR_DOOR).unwrap();
        let i = ability_index(&s, d, "bottom card");
        let s = settle(
            &activate(&s, P0, d, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
        );
        assert!(s.find_in_graveyard(P1, &bottom).is_some());
        let n = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
            .count();
        assert_eq!(n, zombies, "{bottom:?}");
    }
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Creepy Doll: indestructible; a coin flip when it damages a creature.
#[test]
fn creepy_doll_flips_a_coin_to_destroy_what_it_damages() {
    let mut destroyed = 0;
    let mut survived = 0;
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CREEPY_DOLL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let doll = s.find_on_battlefield(P0, &CREEPY_DOLL).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(doll, Keyword::Indestructible));
        let s = attack(&s, P0, &[doll], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, bears, doll);
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = settle(&s);
        assert!(
            s.find_on_battlefield(P0, &CREEPY_DOLL).is_some(),
            "indestructible"
        );
        if s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none() {
            destroyed += 1;
        } else {
            survived += 1;
        }
    }
    assert!(destroyed > 0 && survived > 0, "{destroyed} / {survived}");
}

/// Demonmail Hauberk: equip by sacrificing a creature.
#[test]
fn demonmail_hauberk_equips_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMONMAIL_HAUBERK, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let h = s.find_on_battlefield(P0, &DEMONMAIL_HAUBERK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, h, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(cub)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(6), Some(4)));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Galvanic Juggernaut: must attack, stays tapped, untaps when another
/// creature dies.
#[test]
fn galvanic_juggernaut_untaps_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[GALVANIC_JUGGERNAUT])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let j = s.find_on_battlefield(P0, &GALVANIC_JUGGERNAUT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(j).unwrap().tapped);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(j).unwrap().tapped);

    let s = Scenario::new()
        .battlefield_tapped(P0, &[GALVANIC_JUGGERNAUT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let j = s.find_on_battlefield(P0, &GALVANIC_JUGGERNAUT).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(j).unwrap().tapped, "doesn't untap");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GALVANIC_JUGGERNAUT])
        .build();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
}

/// Geistcatcher's Rig: may deal 4 damage to a creature with flying.
#[test]
fn geistcatchers_rig_may_shoot_a_flier() {
    for (accept, dies) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[GEISTCATCHERS_RIG])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Colorless, 6)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GEISTCATCHERS_RIG,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, accept);
        assert_eq!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), dies);
    }
}

/// Ghoulcaller's Bell and Graveyard Shovel.
#[test]
fn ghoulcallers_bell_mills_everyone_and_graveyard_shovel_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOULCALLERS_BELL, GRAVEYARD_SHOVEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bell = s.find_on_battlefield(P0, &GHOULCALLERS_BELL).unwrap();
    let shovel = s.find_on_battlefield(P0, &GRAVEYARD_SHOVEL).unwrap();
    let s = settle(&activate(&s, P0, bell, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let i = ability_index(&s, shovel, "exiles a card from their graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shovel,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P0).life, 22, "a creature card was exiled");
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Grimoire of the Dead: study counters, then reanimate everything as
/// black Zombies.
#[test]
fn grimoire_of_the_dead_reanimates_all_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIMOIRE_OF_THE_DEAD])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = s.find_on_battlefield(P0, &GRIMOIRE_OF_THE_DEAD).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, g, "Put a study counter");
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(g)
            .unwrap()
            .counter(&CounterKind::Named("study".into())),
        1
    );

    let s = Scenario::new()
        .battlefield(P0, &[GRIMOIRE_OF_THE_DEAD])
        .counters(
            P0,
            &GRIMOIRE_OF_THE_DEAD,
            CounterKind::Named("study".into()),
            3,
        )
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let g = s.find_on_battlefield(P0, &GRIMOIRE_OF_THE_DEAD).unwrap();
    let i = ability_index(&s, g, "Put all creature cards");
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    g,
                    CounterKind::Named("study".into()),
                    3,
                )])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(named(&s, P0, "Grizzly Bears"), 1);
    assert_eq!(
        named(&s, P0, "Serra Angel"),
        1,
        "from the opponent's graveyard"
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.characteristics(angel).unwrap().has_subtype("Zombie"));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Inquisitor's Flail: doubles combat damage dealt by and to the creature.
#[test]
fn inquisitors_flail_doubles_damage_to_and_from_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &INQUISITORS_FLAIL, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&hit_unblocked(&s, b));
    assert_eq!(s.player(P1).life, 16);

    // A 2-power attacker deals 4 to a 4-toughness blocker with the Flail.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .turn(2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &INQUISITORS_FLAIL, P0, &SERRA_ANGEL)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, angel, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_none(),
        "4 damage"
    );
}

/// The stat-boosting equipment: Mask, Pike, Pitchfork, Dagger, Cleaver-like.
#[test]
fn equipment_stat_bonuses() {
    // Mask of Avacyn.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MASK_OF_AVACYN, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(3), Some(4)));
    assert!(s.has_keyword(b, Keyword::Hexproof));
    // Runechanter's Pike.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &RUNECHANTERS_PIKE, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[SHOCK, MURDER, BEAR_CUB])
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(4), Some(2)));
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    // Sharpened Pitchfork and Silver-Inlaid Dagger on a Human and a non-Human.
    for (target, pitchfork, dagger) in [
        (GRIZZLY_BEARS, (2, 2), (4, 2)),
        (DOOMED_TRAVELER, (2, 2), (4, 1)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&target))
            .attached(P0, &SHARPENED_PITCHFORK, P0, &target)
            .build();
        let c = s.find_on_battlefield(P0, &target).unwrap();
        assert!(s.has_keyword(c, Keyword::FirstStrike));
        assert_eq!(
            stats(&s, c),
            (Some(pitchfork.0), Some(pitchfork.1)),
            "{target:?}"
        );
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&target))
            .attached(P0, &SILVER_INLAID_DAGGER, P0, &target)
            .build();
        let c = s.find_on_battlefield(P0, &target).unwrap();
        assert_eq!(stats(&s, c), (Some(dagger.0), Some(dagger.1)), "{target:?}");
    }
}

/// One-Eyed Scarecrow: opposing fliers get -1/-0.
#[test]
fn one_eyed_scarecrow_shrinks_opposing_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[ONE_EYED_SCARECROW, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(4));
    assert_eq!(s.power(theirs), Some(3));
    assert_eq!(s.power(bears), Some(2));
}

/// Trepanation Blade: reveal until a land; +1/+0 per card; they go to the
/// graveyard.
#[test]
fn trepanation_blade_pumps_by_the_cards_revealed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TREPANATION_BLADE, P0, &GRIZZLY_BEARS)
        .library(P1, &[SHOCK, MURDER, FOREST, SHOCK])
        .unknown_library(P0, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[b], P1);
    let s = settle(&s);
    assert_eq!(stats(&s, b), (Some(5), Some(2)), "the land counts");
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Witchbane Orb: destroys Curses attached to you; you have hexproof.
#[test]
fn witchbane_orb_destroys_curses_and_gives_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_OBLIVION, WITCHBANE_ORB])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_OBLIVION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CURSE_OF_OBLIVION).is_some());
    let s = settle(&cast(&s, P0, &WITCHBANE_ORB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &CURSE_OF_OBLIVION).is_none());
    let s = Scenario::new()
        .battlefield(P0, &[WITCHBANE_ORB])
        .hand(P1, &[BUMP_IN_THE_NIGHT])
        .active_player(P1)
        .mana(P1, ManaType::Black, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &BUMP_IN_THE_NIGHT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Wooden Stake: +1/+0; destroys a Vampire that blocks or is blocked.
#[test]
fn wooden_stake_destroys_vampires_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ADANTO_VANGUARD])
        .attached(P0, &WOODEN_STAKE, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let v = s.find_on_battlefield(P1, &ADANTO_VANGUARD).unwrap();
    assert_eq!(s.power(b), Some(3));
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, v, b);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &ADANTO_VANGUARD).is_none());
}

/// The utility lands.
#[test]
fn utility_lands_work() {
    // Gavony Township.
    let s = Scenario::new()
        .battlefield(P0, &[GAVONY_TOWNSHIP, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = s.find_on_battlefield(P0, &GAVONY_TOWNSHIP).unwrap();
    let i = ability_index(&s, t, "+1/+1 counter on each creature");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((plus(&s, b), plus(&s, c)), (1, 1));
    // Kessig Wolf Run: X = 2.
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_WOLF_RUN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let w = s.find_on_battlefield(P0, &KESSIG_WOLF_RUN).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, w, "+X/+0");
    let s = settle(
        &activate_x(
            &s,
            P0,
            w,
            i,
            vec![Target::Object(b)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, b), (Some(4), Some(2)));
    assert!(s.has_keyword(b, Keyword::Trample));
    // Moorland Haunt.
    let s = Scenario::new()
        .battlefield(P0, &[MOORLAND_HAUNT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let h = s.find_on_battlefield(P0, &MOORLAND_HAUNT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, h, "Spirit");
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(named(&s, P0, "Spirit Token"), 1);
    // Nephalia Drownyard and Stensia Bloodhall.
    let s = Scenario::new()
        .battlefield(P0, &[NEPHALIA_DROWNYARD, STENSIA_BLOODHALL])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let d = s.find_on_battlefield(P0, &NEPHALIA_DROWNYARD).unwrap();
    let b = s.find_on_battlefield(P0, &STENSIA_BLOODHALL).unwrap();
    let i = ability_index(&s, d, "mills three");
    let s =
        settle(&activate(&s, P0, d, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let j = ability_index(&s, b, "2 damage");
    let s =
        settle(&activate(&s, P0, b, j, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Ghost Quarter: destroys a land; its controller may fetch a basic.
#[test]
fn ghost_quarter_destroys_a_land_and_lets_its_controller_search() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GHOST_QUARTER])
            .battlefield(P1, &[FOREST])
            .library(P1, &[ISLAND, GRIZZLY_BEARS])
            .build()
    };
    let s = build();
    let q = s.find_on_battlefield(P0, &GHOST_QUARTER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, q, "Destroy target land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            q,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = option(&s, P1, 0);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none(), "declined");
    assert!(
        s.find_on_battlefield(P0, &GHOST_QUARTER).is_none(),
        "sacrificed"
    );
}

/// Manor Gargoyle with Doom Blade in P0's hand, mana for both.
fn gargoyle_and_blade() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[MANOR_GARGOYLE])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = s.find_on_battlefield(P0, &MANOR_GARGOYLE).unwrap();
    (s, g)
}

/// Manor Gargoyle: with defender it has indestructible, so destroying it
/// does nothing.
#[test]
fn manor_gargoyle_with_defender_is_indestructible() {
    let (s, g) = gargoyle_and_blade();
    assert!(s.has_keyword(g, Keyword::Indestructible));
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.object(g).is_some_and(|o| o.is_on_battlefield()));
}

/// Manor Gargoyle ruling: once its ability makes it lose defender (and gain
/// flying) it loses indestructible too, and can be destroyed (rules 611.3a,
/// 613.8a).
#[test]
fn manor_gargoyle_without_defender_can_be_destroyed() {
    let (s, g) = gargoyle_and_blade();
    let i = ability_index(&s, g, "loses defender");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(g, Keyword::Defender));
    assert!(s.has_keyword(g, Keyword::Flying));
    assert!(!s.has_keyword(g, Keyword::Indestructible));
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MANOR_GARGOYLE).is_some());
}

/// Manor Gargoyle: at end of turn it has defender, and indestructible, again.
#[test]
fn manor_gargoyle_regains_indestructible_next_turn() {
    let (s, g) = gargoyle_and_blade();
    let i = ability_index(&s, g, "loses defender");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.has_keyword(g, Keyword::Defender));
    assert!(!s.has_keyword(g, Keyword::Flying));
    assert!(s.has_keyword(g, Keyword::Indestructible));
}

#[test]
fn grimoire_of_the_dead_brings_them_in_as_zombies() {
    // Rule 611.2e: they're Zombies as they enter, so Wayward Servant sees
    // two Zombies enter.
    let study = CounterKind::Named("study".into());
    let s = Scenario::new()
        .battlefield(P0, &[GRIMOIRE_OF_THE_DEAD, WAYWARD_SERVANT])
        .counters(P0, &GRIMOIRE_OF_THE_DEAD, study.clone(), 3)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let g = s.find_on_battlefield(P0, &GRIMOIRE_OF_THE_DEAD).unwrap();
    let i = ability_index(&s, g, "Put all creature cards");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(g, study, 3)])],
        ..Payment::default()
    };
    let s = resolve_stack(&activate(&s, P0, g, i, vec![], payment).unwrap());
    assert_eq!(s.player(P1).life, 18);
}
