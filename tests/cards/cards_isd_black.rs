//! Behaviour tests for the black Innistrad (ISD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Permanents named `name` that `p` controls.
fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Turn 1 is P1's end step ... it is P1's turn 2 at its end step, so the next
/// upkeep is P0's with libraries to draw from.
fn before_p0_upkeep() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// Abattoir Ghoul: first strike; life equal to the toughness of a creature
/// it damaged this turn that dies (even after the Ghoul is gone).
#[test]
fn abattoir_ghoul_gains_life_when_a_damaged_creature_dies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABATTOIR_GHOUL])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ghoul = s.find_on_battlefield(P0, &ABATTOIR_GHOUL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[ghoul], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, ghoul);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // 3 first-strike damage, then the Angel (4 toughness) deals 4 and kills
    // the Ghoul: the Angel survived, so no life yet.
    assert_eq!(s.player(P0).life, 20);

    // A 2/2 that dies to its first-strike damage.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABATTOIR_GHOUL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ghoul = s.find_on_battlefield(P0, &ABATTOIR_GHOUL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[ghoul], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, ghoul);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22, "the Bears' toughness");
}

/// Abattoir Ghoul: a creature it never damaged dies: no life.
#[test]
fn abattoir_ghoul_ignores_creatures_it_did_not_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ABATTOIR_GHOUL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    // The Ghoul is the damage source: no way to deal damage with it here
    // outside combat, so check the refused case: a creature it never
    // damaged dying gains nothing.
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

/// Army of the Damned: thirteen tapped Zombies; flashback.
#[test]
fn army_of_the_damned_makes_thirteen_tapped_zombies() {
    let s = Scenario::new()
        .hand(P0, &[ARMY_OF_THE_DAMNED])
        .mana(P0, ManaType::Black, 8)
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ARMY_OF_THE_DAMNED,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Zombie Token"), 13);
    assert!(
        s.permanents()
            .filter(|o| o.card.name == "Zombie Token")
            .all(|o| o.tapped)
    );
    let card = s.find_in_graveyard(P0, &ARMY_OF_THE_DAMNED).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(named(&s, P0, "Zombie Token"), 26);
    assert!(s.find_in_graveyard(P0, &ARMY_OF_THE_DAMNED).is_none());
}

/// Bloodgift Demon: at your upkeep target player draws a card and loses 1.
#[test]
fn bloodgift_demon_drains_the_targeted_player_each_upkeep() {
    let s = before_p0_upkeep()
        .battlefield(P0, &[BLOODGIFT_DEMON])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let hand = s.player(P1).hand.len();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).hand.len(), hand + 1);
}

/// Bloodline Keeper: {T}: a 2/2 flying Vampire; transforms only with five
/// Vampires; Lord of Lineage pumps the others.
#[test]
fn bloodline_keeper_makes_vampires_and_transforms_with_five() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLINE_KEEPER_LORD_OF_LINEAGE])
        .build();
    let keeper = s
        .find_on_battlefield(P0, &BLOODLINE_KEEPER_LORD_OF_LINEAGE)
        .unwrap();
    let i = ability_index(&s, keeper, "Create a 2/2 black Vampire");
    let s = settle(&activate(&s, P0, keeper, i, vec![], Payment::default()).unwrap());
    assert_eq!(named(&s, P0, "Vampire Token"), 1);

    // One Vampire is not enough to transform.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLINE_KEEPER_LORD_OF_LINEAGE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let keeper = s
        .find_on_battlefield(P0, &BLOODLINE_KEEPER_LORD_OF_LINEAGE)
        .unwrap();
    let t = ability_index(&s, keeper, "Transform this creature");
    assert!(activate(&s, P0, keeper, t, vec![], Payment::from_pool()).is_err());

    // Keeper plus four Vampires: transform; the lord pumps the others.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BLOODLINE_KEEPER_LORD_OF_LINEAGE,
                ADANTO_VANGUARD,
                ADANTO_VANGUARD,
                ADANTO_VANGUARD,
                ADANTO_VANGUARD,
            ],
        )
        .mana(P0, ManaType::Black, 1)
        .build();
    let keeper = s
        .find_on_battlefield(P0, &BLOODLINE_KEEPER_LORD_OF_LINEAGE)
        .unwrap();
    let vanguard = s.find_on_battlefield(P0, &ADANTO_VANGUARD).unwrap();
    let before = s.power(vanguard).unwrap();
    let t = ability_index(&s, keeper, "Transform this creature");
    let s = settle(&activate(&s, P0, keeper, t, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, keeper), "Lord of Lineage");
    assert_eq!(s.power(vanguard), Some(before + 2));
    assert_eq!(s.power(keeper), Some(5));
}

/// Brain Weevil: intimidate; sacrifice for two discards, as a sorcery.
#[test]
fn brain_weevil_sacrifices_to_make_a_player_discard_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAIN_WEEVIL])
        .hand(P1, &[SHOCK, SHOCK, MURDER])
        .build();
    let weevil = s.find_on_battlefield(P0, &BRAIN_WEEVIL).unwrap();
    assert!(s.has_keyword(weevil, Keyword::Intimidate));
    let i = ability_index(&s, weevil, "Target player discards two cards");
    let s2 = settle(
        &activate(
            &s,
            P0,
            weevil,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s2.find_on_battlefield(P0, &BRAIN_WEEVIL).is_none());
    let shock = s2.find_in_hand(P1, &SHOCK).unwrap();
    let murder = s2.find_in_hand(P1, &MURDER).unwrap();
    let s2 = choose(&s2, P1, vec![shock, murder]);
    assert_eq!(s2.player(P1).hand.len(), 1);
    assert_eq!(s2.player(P1).graveyard.len(), 2);

    // Only as a sorcery: not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRAIN_WEEVIL])
        .hand(P1, &[SHOCK, SHOCK])
        .build();
    let weevil = s.find_on_battlefield(P0, &BRAIN_WEEVIL).unwrap();
    let i = ability_index(&s, weevil, "Target player discards two cards");
    assert!(
        activate(
            &s,
            P0,
            weevil,
            i,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
}

/// Bump in the Night: target opponent loses 3; flashback {5}{R}.
#[test]
fn bump_in_the_night_drains_an_opponent_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[BUMP_IN_THE_NIGHT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &BUMP_IN_THE_NIGHT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "only an opponent"
    );
    let s = settle(&cast(
        &s,
        P0,
        &BUMP_IN_THE_NIGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let card = s.find_in_graveyard(P0, &BUMP_IN_THE_NIGHT).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_graveyard(P0, &BUMP_IN_THE_NIGHT).is_none());
}

/// Corpse Lunge: exile a creature card from your graveyard; damage equal to
/// its power.
#[test]
fn corpse_lunge_deals_the_exiled_cards_power() {
    let s = Scenario::new()
        .hand(P0, &[CORPSE_LUNGE])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let target = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let pay_shock = Payment {
        additional: vec![AdditionalCost::Exile(shock)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &CORPSE_LUNGE,
            vec![Target::Object(target)],
            pay_shock
        )
        .is_err(),
        "not a creature card"
    );
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CORPSE_LUNGE,
        vec![Target::Object(target)],
        Payment {
            additional: vec![AdditionalCost::Exile(angel)],
            ..Payment::from_pool()
        },
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage"
    );

    // A 2-power card isn't enough for a 4-toughness creature.
    let s = Scenario::new()
        .hand(P0, &[CORPSE_LUNGE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let target = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CORPSE_LUNGE,
        vec![Target::Object(target)],
        Payment {
            additional: vec![AdditionalCost::Exile(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Curse of Oblivion: at the enchanted player's upkeep they exile two cards
/// from their graveyard (their choice; all of them if fewer).
#[test]
fn curse_of_oblivion_exiles_two_cards_from_the_enchanted_players_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_OBLIVION])
        .graveyard(P1, &[SHOCK, MURDER, FOREST])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_OBLIVION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![shock, forest]);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P1, &MURDER).is_some());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);

    // With a single card, it is exiled.
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_OBLIVION])
        .graveyard(P1, &[SHOCK])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_OBLIVION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.pending.is_none() || matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = if s.pending.is_some() {
        let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
        choose(&s, P1, vec![shock])
    } else {
        s
    };
    assert_eq!(s.player(P1).graveyard.len(), 0);
}

/// Disciple of Griselbrand: {1}, sacrifice a creature: gain life equal to its
/// toughness.
#[test]
fn disciple_of_griselbrand_gains_the_sacrificed_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCIPLE_OF_GRISELBRAND, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let disciple = s.find_on_battlefield(P0, &DISCIPLE_OF_GRISELBRAND).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, disciple, "gain life equal");
    let s = settle(
        &activate(
            &s,
            P0,
            disciple,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(angel)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Endless Ranks of the Dead: half the Zombies you control, rounded down.
#[test]
fn endless_ranks_of_the_dead_makes_half_the_zombies_rounded_down() {
    for (zombies, made) in [(1usize, 0usize), (3, 1), (4, 2)] {
        let ghouls = vec![ABATTOIR_GHOUL; zombies];
        let s = before_p0_upkeep()
            .battlefield(P0, &ghouls)
            .battlefield(P0, &[ENDLESS_RANKS_OF_THE_DEAD])
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = settle(&s);
        assert_eq!(named(&s, P0, "Zombie Token"), made, "{zombies} Zombies");
    }
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn is_name(s: &GameState, id: ObjectId, name: &str) -> bool {
    face_name(s, id) == name
}

/// Falkenrath Noble: whenever any creature dies, target player loses 1 and
/// you gain 1 (also when it dies itself).
#[test]
fn falkenrath_noble_drains_when_any_creature_dies() {
    for victim in [GRIZZLY_BEARS, FALKENRATH_NOBLE] {
        let s = Scenario::new()
            .battlefield(P0, &[FALKENRATH_NOBLE, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let v = s.find_on_battlefield(P0, &victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(v)],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = settle(&s);
        assert_eq!(s.player(P1).life, 19, "{victim:?}");
        assert_eq!(s.player(P0).life, 21);
    }
}

/// Ghoulcaller's Chant: either one creature card, or two Zombie cards.
#[test]
fn ghoulcallers_chant_returns_a_creature_or_two_zombies() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GHOULCALLERS_CHANT])
            .graveyard(P0, &[GRIZZLY_BEARS, ABATTOIR_GHOUL, ARMORED_SKAAB, SHOCK])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ghoul = s.find_in_graveyard(P0, &ABATTOIR_GHOUL).unwrap();
    let skaab = s.find_in_graveyard(P0, &ARMORED_SKAAB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast_mode(&s, shock).is_err(),
        "not a creature card (mode 1)"
    );
    let s1 = settle(&cast_mode(
        &s,
        P0,
        &GHOULCALLERS_CHANT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s1.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // Mode 2: needs two Zombie cards.
    let s2 = settle(&cast_mode(
        &s,
        P0,
        &GHOULCALLERS_CHANT,
        vec![Target::Object(ghoul), Target::Object(skaab)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s2.find_in_hand(P0, &ABATTOIR_GHOUL).is_some());
    assert!(s2.find_in_hand(P0, &ARMORED_SKAAB).is_some());
    assert!(s2.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

fn try_cast_mode(s: &GameState, bad: ObjectId) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &GHOULCALLERS_CHANT).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bad)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Ghoulraiser: returns a Zombie card at random; nothing without one.
#[test]
fn ghoulraiser_returns_a_zombie_card_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GHOULRAISER])
        .graveyard(P0, &[ABATTOIR_GHOUL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(&s, P0, &GHOULRAISER, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &ABATTOIR_GHOUL).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .hand(P0, &[GHOULRAISER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(&s, P0, &GHOULRAISER, vec![], Payment::from_pool()));
    assert!(s.player(P0).hand.is_empty());
}

/// Gruesome Deformity and Skeletal Grimace: auras on a creature.
#[test]
fn black_auras_grant_intimidate_and_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &GRUESOME_DEFORMITY, P0, &GRIZZLY_BEARS)
        .attached(P0, &SKELETAL_GRIMACE, P0, &BEAR_CUB)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    assert_eq!(stats(&s, cub), (Some(3), Some(3)));
    let i = ability_index(&s, cub, "Regenerate");
    let s = settle(&activate(&s, P0, cub, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Heartless Summoning: creature spells cost {2} less; creatures get -1/-1.
#[test]
fn heartless_summoning_reduces_costs_and_shrinks_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTLESS_SUMMONING, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, mine), (Some(1), Some(1)));
    assert_eq!(stats(&s, theirs), (Some(2), Some(2)), "only yours");
    let s = settle(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Manor Skeleton: haste; {1}{B}: regenerate.
#[test]
fn manor_skeleton_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[MANOR_SKELETON])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let sk = s.find_on_battlefield(P0, &MANOR_SKELETON).unwrap();
    assert!(s.has_keyword(sk, Keyword::Haste));
    let i = ability_index(&s, sk, "Regenerate");
    let s = settle(&activate(&s, P0, sk, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(sk)],
        Payment::from_pool(),
    ));
    let sk = s.find_on_battlefield(P0, &MANOR_SKELETON).unwrap();
    assert!(s.object(sk).unwrap().tapped, "regenerated");
}

/// Markov Patrician and Rotting Fensnake: bodies.
#[test]
fn markov_patrician_and_rotting_fensnake_are_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_PATRICIAN, ROTTING_FENSNAKE])
        .build();
    let p = s.find_on_battlefield(P0, &MARKOV_PATRICIAN).unwrap();
    let f = s.find_on_battlefield(P0, &ROTTING_FENSNAKE).unwrap();
    assert!(s.has_keyword(p, Keyword::Lifelink));
    assert_eq!(stats(&s, p), (Some(3), Some(1)));
    assert_eq!(stats(&s, f), (Some(5), Some(1)));
}

/// Maw of the Mire: destroy target land, gain 4 life.
#[test]
fn maw_of_the_mire_destroys_a_land_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[MAW_OF_THE_MIRE])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MAW_OF_THE_MIRE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MAW_OF_THE_MIRE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(s.player(P0).life, 24);
}

/// Moan of the Unhallowed: two Zombies; flashback.
#[test]
fn moan_of_the_unhallowed_makes_zombies_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[MOAN_OF_THE_UNHALLOWED])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MOAN_OF_THE_UNHALLOWED,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Zombie Token"), 2);
    let card = s.find_in_graveyard(P0, &MOAN_OF_THE_UNHALLOWED).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(named(&s, P0, "Zombie Token"), 4);
}

/// Morkrut Banshee: morbid -4/-4 only if a creature died this turn.
#[test]
fn morkrut_banshee_needs_morbid() {
    let build = |died: bool| {
        Scenario::new()
            .hand(P0, &[MORKRUT_BANSHEE])
            .battlefield(P1, &[SERRA_ANGEL])
            .creature_died_this_turn(died)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build(true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORKRUT_BANSHEE,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4/4 gets -4/-4"
    );
    let s = build(false);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORKRUT_BANSHEE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Night Terrors: exile a nonland card from the revealed hand.
#[test]
fn night_terrors_exiles_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[NIGHT_TERRORS])
        .hand(P1, &[FOREST, SHOCK, MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHT_TERRORS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a candidate"
    );
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Reaper from the Abyss: morbid, at each end step destroy a non-Demon.
#[test]
fn reaper_from_the_abyss_destroys_a_non_demon_at_end_step_after_a_death() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[REAPER_FROM_THE_ABYSS, GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // No death: nothing at the end step.
    let s = advance_until(&build(), |s| {
        s.turn.step == Step::End && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    // A death this turn: target chosen at the end step; Demons are illegal.
    let s = build();
    let victim = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(victim)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let reaper = s.find_on_battlefield(P0, &REAPER_FROM_THE_ABYSS).unwrap();
    assert!(choose_targets_result(&s, Target::Object(reaper)).is_err());
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

fn choose_targets_result(s: &GameState, t: Target) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![t],
        },
        &ApplyFlags::NONE,
    )
}

/// Screeching Bat: pay {2}{B}{B} at your upkeep to transform (both faces).
#[test]
fn screeching_bat_transforms_when_you_pay() {
    let build = || {
        before_p0_upkeep()
            .battlefield(
                P0,
                &[SCREECHING_BAT_STALKING_VAMPIRE, SWAMP, SWAMP, SWAMP, SWAMP],
            )
            .build()
    };
    let s = advance_until(&build(), |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
            || (s.turn.number == 3 && !s.stack.is_empty())
    });
    let s = if s.pending.is_none() { settle(&s) } else { s };
    let bat = s
        .find_on_battlefield(P0, &SCREECHING_BAT_STALKING_VAMPIRE)
        .unwrap();
    let swamps: Vec<ObjectId> = s.find_all_on_battlefield(P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let s = settle(&s);
    assert!(is_name(&s, bat, "Stalking Vampire"));
    assert_eq!(stats(&s, bat), (Some(5), Some(5)));
    // Declining leaves it alone.
    let s = advance_until(&build(), |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
            || (s.turn.number == 3 && !s.stack.is_empty())
    });
    let s = if s.pending.is_none() { settle(&s) } else { s };
    let s = pay(&s, P0, None);
    let s = settle(&s);
    let bat = s
        .find_on_battlefield(P0, &SCREECHING_BAT_STALKING_VAMPIRE)
        .unwrap();
    assert!(is_name(&s, bat, "Screeching Bat"));
}

/// Sever the Bloodline: exile the target and every creature with its name;
/// flashback.
#[test]
fn sever_the_bloodline_exiles_every_creature_with_the_name() {
    let s = Scenario::new()
        .hand(P0, &[SEVER_THE_BLOODLINE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SEVER_THE_BLOODLINE,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let card = s.find_in_graveyard(P0, &SEVER_THE_BLOODLINE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Skirsdag High Priest: morbid, tap two creatures: a 5/5 flying Demon.
#[test]
fn skirsdag_high_priest_needs_a_death_and_two_tapped_creatures() {
    let build = |died: bool| {
        Scenario::new()
            .battlefield(P0, &[SKIRSDAG_HIGH_PRIEST, GRIZZLY_BEARS, BEAR_CUB])
            .creature_died_this_turn(died)
            .build()
    };
    let s = build(true);
    let p = s.find_on_battlefield(P0, &SKIRSDAG_HIGH_PRIEST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, p, "Create a 5/5");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, p, i, vec![], tap(vec![bears])).is_err());
    let s2 = settle(&activate(&s, P0, p, i, vec![], tap(vec![bears, cub])).unwrap());
    assert_eq!(named(&s2, P0, "Demon Token"), 1);
    let s = build(false);
    let p = s.find_on_battlefield(P0, &SKIRSDAG_HIGH_PRIEST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(activate(&s, P0, p, i, vec![], tap(vec![bears, cub])).is_err());
}

/// Stromkirk Patrol: a counter when it hits a player.
#[test]
fn stromkirk_patrol_grows_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STROMKIRK_PATROL])
        .unknown_library(P0, 5)
        .build();
    let p = s.find_on_battlefield(P0, &STROMKIRK_PATROL).unwrap();
    let s = settle(&hit_unblocked(&s, p));
    assert_eq!(stats(&s, p), (Some(5), Some(4)));
    assert_eq!(s.player(P1).life, 16);
}

/// Unbreathing Horde: enters with a counter per other Zombie and Zombie card
/// in your graveyard; damage is prevented and removes a counter.
#[test]
fn unbreathing_horde_counts_zombies_and_absorbs_damage() {
    let s = Scenario::new()
        .hand(P0, &[UNBREATHING_HORDE, SHOCK])
        .battlefield(P0, &[ABATTOIR_GHOUL])
        .graveyard(P0, &[ABATTOIR_GHOUL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &UNBREATHING_HORDE,
        vec![],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &UNBREATHING_HORDE).unwrap();
    assert_eq!(plus(&s, h), 2);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(h)],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &UNBREATHING_HORDE).unwrap();
    assert_eq!(plus(&s, h), 1, "one counter removed, damage prevented");
    assert_eq!(stats(&s, h), (Some(1), Some(1)));
}

/// Unburial Rites: reanimate; flashback {3}{W}.
#[test]
fn unburial_rites_reanimates_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[UNBURIAL_RITES])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNBURIAL_RITES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &UNBURIAL_RITES).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Victim of Night: not Vampires, Werewolves or Zombies.
#[test]
fn victim_of_night_spares_vampires_werewolves_and_zombies() {
    let s = Scenario::new()
        .hand(P0, &[VICTIM_OF_NIGHT])
        .battlefield(P1, &[ABATTOIR_GHOUL, ADANTO_VANGUARD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    for spared in [ABATTOIR_GHOUL, ADANTO_VANGUARD] {
        let t = s.find_on_battlefield(P1, &spared).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &VICTIM_OF_NIGHT,
                vec![Target::Object(t)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &VICTIM_OF_NIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Village Cannibals: another Human creature dying adds a counter.
#[test]
fn village_cannibals_grows_when_another_human_dies() {
    for (victim, grows) in [
        (DOOMED_TRAVELER, 1),
        (GRIZZLY_BEARS, 0),
        (VILLAGE_CANNIBALS, 0),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[VILLAGE_CANNIBALS])
            .battlefield(P1, std::slice::from_ref(&victim))
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let target = if victim == VILLAGE_CANNIBALS {
            s.find_on_battlefield(P0, &VILLAGE_CANNIBALS).unwrap()
        } else {
            s.find_on_battlefield(P1, &victim).unwrap()
        };
        let s = settle(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        if victim != VILLAGE_CANNIBALS {
            let c = s.find_on_battlefield(P0, &VILLAGE_CANNIBALS).unwrap();
            assert_eq!(plus(&s, c), grows, "{victim:?}");
        }
    }
}

/// Bitterheart Witch: when it dies, you may search for a Curse card and
/// put it onto the battlefield attached to target player.
#[test]
fn bitterheart_witch_fetches_a_curse_onto_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BITTERHEART_WITCH])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[TRESPASSERS_CURSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &BITTERHEART_WITCH).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(witch)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = option(&resolve_top(&s), P0, 1);
    let curse = s.player(P0).library[0];
    let s = choose(&s, P0, vec![curse]);
    let curse = s.find_on_battlefield(P0, &TRESPASSERS_CURSE).unwrap();
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    assert_eq!(s.player(P0).library.len(), 1);
}
