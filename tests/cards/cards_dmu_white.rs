//! Dominaria United, white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Argivian Cavalier: "Enlist. When this creature enters, create a 1/1
/// white Soldier creature token."
#[test]
fn argivian_cavalier_makes_a_soldier_and_enlists() {
    let s = Scenario::new()
        .hand(P0, &[ARGIVIAN_CAVALIER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARGIVIAN_CAVALIER,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(soldiers.len(), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARGIVIAN_CAVALIER, HILL_GIANT])
        .build();
    let cavalier = s.find_on_battlefield(P0, &ARGIVIAN_CAVALIER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&attack_enlisting(
        &s,
        P0,
        &[cavalier],
        &[(cavalier, giant)],
        P1,
    ));
    assert_eq!(s.power(cavalier), Some(5));
    assert_eq!(s.toughness(cavalier), Some(2));
}

/// Benalish Faithbonder: "Vigilance. Enlist": it stays untapped as it
/// attacks, the enlisted creature taps.
#[test]
fn benalish_faithbonder_attacks_untapped_and_enlists() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BENALISH_FAITHBONDER, GRIZZLY_BEARS])
        .build();
    let bonder = s.find_on_battlefield(P0, &BENALISH_FAITHBONDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_enlisting(&s, P0, &[bonder], &[(bonder, bears)], P1);
    assert!(!s.object(bonder).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.power(bonder), Some(3));
}

/// Coalition Skyknight: "Flying. Enlist."
#[test]
fn coalition_skyknight_flies_and_enlists() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COALITION_SKYKNIGHT, GRIZZLY_BEARS])
        .build();
    let knight = s.find_on_battlefield(P0, &COALITION_SKYKNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(knight, Keyword::Flying));
    let s = resolve_top(&attack_enlisting(&s, P0, &[knight], &[(knight, bears)], P1));
    assert_eq!(s.power(knight), Some(4));
}

/// Guardian of New Benalia: "Whenever this creature enlists a creature,
/// scry 2" (only when it does), and "Discard a card: This creature gains
/// indestructible until end of turn. Tap it."
#[test]
fn guardian_of_new_benalia_scries_when_it_enlists() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIAN_OF_NEW_BENALIA, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let guardian = s.find_on_battlefield(P0, &GUARDIAN_OF_NEW_BENALIA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let without = attack_enlisting(&s, P0, &[guardian], &[], P1);
    assert!(without.stack.is_empty());
    let s = attack_enlisting(&s, P0, &[guardian], &[(guardian, bears)], P1);
    assert_eq!(s.stack.len(), 2, "the enlist bonus and the scry");
    // The bonus resolves first, then the scry asks.
    let s = resolve_top(&s);
    assert_eq!(s.power(guardian), Some(4));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.last(), Some(&forest));
}

#[test]
fn guardian_of_new_benalia_discards_to_become_indestructible_and_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_NEW_BENALIA])
        .hand(P0, &[FOREST])
        .build();
    let guardian = s.find_on_battlefield(P0, &GUARDIAN_OF_NEW_BENALIA).unwrap();
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, guardian, "Discard a card");
    let s = activate(
        &s,
        P0,
        guardian,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.has_keyword(guardian, Keyword::Indestructible));
    assert!(s.object(guardian).unwrap().tapped);
}

/// Casts the read-ahead Saga `saga` from P0's hand (paying from the pool),
/// lets it resolve and chooses `chapter` as it enters (rule 702.155b); the
/// chosen chapter's ability is then waiting (its targets, if any, asked).
fn white_read_ahead(s: &GameState, saga: &OracleId, chapter: usize) -> GameState {
    let s = resolve_top(&cast(s, P0, saga, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(3),
                },
                ..
            })
        ),
        "read ahead asks for the chapter: {:?}",
        s.pending
    );
    option(&s, P0, chapter)
}

/// Love Song of Night and Day I: "You and target opponent each draw two
/// cards."
#[test]
fn love_song_of_night_and_day_chapter_one_draws_for_both() {
    let s = Scenario::new()
        .hand(P0, &[LOVE_SONG_OF_NIGHT_AND_DAY])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = white_read_ahead(&s, &LOVE_SONG_OF_NIGHT_AND_DAY, 1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Love Song of Night and Day II: "Create a 1/1 white Bird creature token
/// with flying." Starting at II, chapter I doesn't trigger (702.155a).
#[test]
fn love_song_of_night_and_day_chapter_two_makes_a_bird() {
    let s = Scenario::new()
        .hand(P0, &[LOVE_SONG_OF_NIGHT_AND_DAY])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = white_read_ahead(&s, &LOVE_SONG_OF_NIGHT_AND_DAY, 2);
    assert_eq!(s.stack.len(), 1, "only chapter II");
    let s = resolve_top(&s);
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Token")
        .expect("a Bird token");
    assert_eq!(bird.controller, P0);
    assert!(s.has_keyword(bird.id, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 0, "chapter I was skipped");
}

/// Love Song of Night and Day III: "Put a +1/+1 counter on each of up to
/// two target creatures." Then it's sacrificed (715.4).
#[test]
fn love_song_of_night_and_day_chapter_three_puts_counters_on_up_to_two() {
    let s = Scenario::new()
        .hand(P0, &[LOVE_SONG_OF_NIGHT_AND_DAY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = white_read_ahead(&s, &LOVE_SONG_OF_NIGHT_AND_DAY, 3);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = resolve_top(&s);
    for id in [bears, cub] {
        assert_eq!(
            s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
            1
        );
    }
    assert!(
        s.find_on_battlefield(P0, &LOVE_SONG_OF_NIGHT_AND_DAY)
            .is_none(),
        "sacrificed after III"
    );
}

/// Urza Assembles the Titans I: "Scry 4, then you may reveal the top card
/// of your library. If a planeswalker card is revealed this way, put it into
/// your hand." A non-planeswalker stays on top.
#[test]
fn urza_assembles_the_titans_chapter_one_finds_a_planeswalker() {
    for (top, to_hand) in [(LILIANA_VESS, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .hand(P0, &[URZA_ASSEMBLES_THE_TITANS])
            .mana(P0, ManaType::White, 5)
            .library(P0, std::slice::from_ref(&top))
            .unknown_library(P0, 5)
            .build();
        let s = white_read_ahead(&s, &URZA_ASSEMBLES_THE_TITANS, 1);
        let s = keep_all(&resolve_top(&s));
        let s = option(&s, P0, 1);
        let in_hand = s.find_in_hand(P0, &top).is_some();
        assert_eq!(in_hand, to_hand, "{top:?}");
        if !to_hand {
            let first = s.player(P0).library[0];
            assert_eq!(s.object(first).unwrap().card.oracle_id.as_ref(), Some(&top));
        }
    }
}

/// Urza Assembles the Titans II: "You may put a planeswalker card with mana
/// value 6 or less from your hand onto the battlefield." Mana value 8 can't
/// be chosen.
#[test]
fn urza_assembles_the_titans_chapter_two_puts_a_planeswalker_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                URZA_ASSEMBLES_THE_TITANS,
                LILIANA_VESS,
                UGIN_THE_SPIRIT_DRAGON,
            ],
        )
        .mana(P0, ManaType::White, 5)
        .build();
    let s = white_read_ahead(&s, &URZA_ASSEMBLES_THE_TITANS, 2);
    let s = resolve_top(&s);
    let ugin = s.find_in_hand(P0, &UGIN_THE_SPIRIT_DRAGON).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ugin]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 8"
    );
    let vess = s.find_in_hand(P0, &LILIANA_VESS).unwrap();
    let s = choose(&s, P0, vec![vess]);
    assert!(s.find_on_battlefield(P0, &LILIANA_VESS).is_some());
}

/// Urza Assembles the Titans III: "You may activate the loyalty abilities of
/// planeswalkers you control twice this turn rather than only once" (rules
/// 606.3, 611.2c: also for a planeswalker that enters after it resolves).
#[test]
fn urza_assembles_the_titans_chapter_three_allows_two_loyalty_activations() {
    let s = Scenario::new()
        .hand(P0, &[URZA_ASSEMBLES_THE_TITANS])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&white_read_ahead(&s, &URZA_ASSEMBLES_THE_TITANS, 3));
    let s = Scenario::new().battlefield(P0, &[LILIANA_VESS]).add_to(&s);
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(matches!(
        plus_one(&s),
        Err(InvalidAction::LoyaltyAlreadyActivated { .. })
    ));
}

// ----- Helpers ---------------------------------------------------------------

/// Pays from the mana pool, kicking the kicker costs at `indexes` (702.33f).
fn kick_pool(indexes: &[usize]) -> Payment {
    Payment {
        additional: indexes
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack, choosing `target` for every trigger that asks.
fn settle(s: &GameState, target: Target) -> GameState {
    let mut s = s.clone();
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![target]);
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

fn plus_counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn stun_counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Cards -----------------------------------------------------------------

/// Archangel of Wrath: "Kicker {B} and/or {R}. Flying, lifelink. When this
/// creature enters, if it was kicked, it deals 2 damage to any target. When
/// this creature enters, if it was kicked twice, it deals 2 damage to any
/// target."
#[test]
fn archangel_of_wrath_deals_damage_once_kicked_and_twice_when_kicked_twice() {
    let s = Scenario::new()
        .hand(P0, &[ARCHANGEL_OF_WRATH])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    // Unkicked: no trigger.
    let plain = resolve_top(&cast(
        &s,
        P0,
        &ARCHANGEL_OF_WRATH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
    let angel = on_bf(&plain, P0, &ARCHANGEL_OF_WRATH);
    assert!(plain.has_keyword(angel, Keyword::Flying));
    assert!(plain.has_keyword(angel, Keyword::Lifelink));
    assert_eq!(plain.player(P1).life, 20);
    // Kicked with one kicker (either): one trigger.
    for idx in [0, 1] {
        let one = resolve_top(&cast(
            &s,
            P0,
            &ARCHANGEL_OF_WRATH,
            vec![],
            kick_pool(&[idx]),
        ));
        let one = settle(&one, Target::Player(P1));
        assert_eq!(one.player(P1).life, 18, "kicker {idx}");
    }
    // Kicked twice: both triggers.
    let two = resolve_top(&cast(
        &s,
        P0,
        &ARCHANGEL_OF_WRATH,
        vec![],
        kick_pool(&[0, 1]),
    ));
    let two = settle(&two, Target::Player(P1));
    assert_eq!(two.player(P1).life, 16);
}

/// Argivian Phalanx: "Affinity for creatures. Vigilance."
#[test]
fn argivian_phalanx_costs_one_less_per_creature_and_has_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[ARGIVIAN_PHALANX])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(
        try_cast(&s, P0, &ARGIVIAN_PHALANX, vec![], Payment::from_pool()).is_err(),
        "{{3}}{{W}} needs four mana"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[ARGIVIAN_PHALANX])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARGIVIAN_PHALANX,
        vec![],
        Payment::from_pool(),
    ));
    let phalanx = on_bf(&s, P0, &ARGIVIAN_PHALANX);
    assert!(s.has_keyword(phalanx, Keyword::Vigilance));
    assert_eq!(s.power(phalanx), Some(4));
}

/// Artillery Blast: "Domain — deals X damage to target tapped creature,
/// where X is 1 plus the number of basic land types among lands you
/// control."
#[test]
fn artillery_blast_deals_one_plus_domain_to_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ARTILLERY_BLAST])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &ARTILLERY_BLAST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped creature"
    );
    // Two basic land types: 3 damage kills the 3/3.
    let done = resolve_top(&cast(
        &s,
        P0,
        &ARTILLERY_BLAST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // With no lands: 1 damage only.
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[ARTILLERY_BLAST])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let done = resolve_top(&cast(
        &s,
        P0,
        &ARTILLERY_BLAST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(done.object(giant).unwrap().damage, 1);
}

/// Benalish Sleeper: "Kicker {B}. When this creature enters, if it was
/// kicked, each player sacrifices a creature of their choice."
#[test]
fn benalish_sleeper_makes_each_player_sacrifice_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BENALISH_SLEEPER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BENALISH_SLEEPER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    assert!(plain.find_on_battlefield(P1, &HILL_GIANT).is_some());

    let s = resolve_top(&cast(&s, P0, &BENALISH_SLEEPER, vec![], kick_pool(&[0])));
    let s = resolve_top(&s);
    // P0 has the Sleeper and the Bears: they choose.
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BENALISH_SLEEPER).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Benalish Sleeper: the players sacrifice at the same time (rule 101.4;
/// ruling), so a "whenever another creature dies" creature sacrificed
/// alongside sees the other creature die (603.10a).
#[test]
fn benalish_sleeper_sacrifices_are_simultaneous() {
    let s = Scenario::new()
        .battlefield(P0, &[POISON_TIP_ARCHER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BENALISH_SLEEPER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BENALISH_SLEEPER, vec![], kick_pool(&[0])));
    let s = resolve_top(&s);
    let archer = on_bf(&s, P0, &POISON_TIP_ARCHER);
    let s = choose(&s, P0, vec![archer]);
    assert!(s.find_in_graveyard(P0, &POISON_TIP_ARCHER).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.stack.len(), 1, "the Archer saw the Giant die");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Charismatic Vanguard: "{4}{W}: Creatures you control get +1/+1 until end
/// of turn."
#[test]
fn charismatic_vanguard_pumps_the_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARISMATIC_VANGUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let vanguard = on_bf(&s, P0, &CHARISMATIC_VANGUARD);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let index = ability_index(&s, vanguard, "Creatures you control get");
    let s = resolve_top(&activate(&s, P0, vanguard, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(vanguard), Some(4));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(giant), Some(3), "not the opponent's");
}

/// Citizen's Arrest: "When this enchantment enters, exile target creature or
/// planeswalker an opponent controls until this enchantment leaves the
/// battlefield."
#[test]
fn citizens_arrest_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CITIZENS_ARREST, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &CITIZENS_ARREST, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        targets_refused(&s, vec![Target::Object(bears)]),
        "own creature"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let arrest = on_bf(&s, P0, &CITIZENS_ARREST);
    // Removing the enchantment returns the creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(arrest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // A planeswalker is a legal target too.
    let s = Scenario::new()
        .permanent(P1, test_jace())
        .hand(P0, &[CITIZENS_ARREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let jace = s
        .permanents()
        .find(|o| o.controller == P1)
        .map(|o| o.id)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CITIZENS_ARREST,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s, Target::Object(jace));
    assert!(s.permanents().all(|o| o.controller != P1));
}

/// Cleaving Skyrider: "Flash. Kicker {2}{R}. Flying. When this creature
/// enters, if it was kicked, it deals X damage to any target, where X is the
/// number of attacking creatures."
#[test]
fn cleaving_skyrider_deals_damage_equal_to_attackers_when_kicked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[CLEAVING_SKYRIDER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = settle(&s, Target::Player(P1));
    // Flash: cast during combat.
    let plain = resolve_top(&cast(
        &s,
        P0,
        &CLEAVING_SKYRIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    assert!(plain.has_keyword(on_bf(&plain, P0, &CLEAVING_SKYRIDER), Keyword::Flying));
    let kicked = resolve_top(&cast(&s, P0, &CLEAVING_SKYRIDER, vec![], kick_pool(&[0])));
    let kicked = settle(&kicked, Target::Player(P1));
    assert_eq!(kicked.player(P1).life, 18, "two attacking creatures");
}

/// Clockwork Drawbridge: "Defender. {2}{W}, {T}: Tap target creature."
#[test]
fn clockwork_drawbridge_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_DRAWBRIDGE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let bridge = on_bf(&s, P0, &CLOCKWORK_DRAWBRIDGE);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(bridge, Keyword::Defender));
    let index = ability_index(&s, bridge, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bridge,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(bridge).unwrap().tapped);
}

fn destroy_evil_mode(
    s: &GameState,
    target: ObjectId,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &DESTROY_EVIL).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Destroy Evil: "Choose one — Destroy target creature with toughness 4 or
/// greater; or destroy target enchantment."
#[test]
fn destroy_evil_destroys_a_big_creature_or_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[ARGIVIAN_PHALANX, GRIZZLY_BEARS, CITIZENS_ARREST])
        .hand(P0, &[DESTROY_EVIL])
        .mana(P0, ManaType::White, 2)
        .build();
    let phalanx = on_bf(&s, P1, &ARGIVIAN_PHALANX);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let arrest = on_bf(&s, P1, &CITIZENS_ARREST);
    assert!(
        destroy_evil_mode(&s, bears, 0).is_err(),
        "toughness 2 is too small"
    );
    assert!(destroy_evil_mode(&s, arrest, 0).is_err(), "not a creature");
    assert!(
        destroy_evil_mode(&s, phalanx, 1).is_err(),
        "not an enchantment"
    );
    let done = resolve_top(&destroy_evil_mode(&s, phalanx, 0).unwrap());
    assert!(done.find_in_graveyard(P1, &ARGIVIAN_PHALANX).is_some());
    let done = resolve_top(&destroy_evil_mode(&s, arrest, 1).unwrap());
    assert!(done.find_in_graveyard(P1, &CITIZENS_ARREST).is_some());
}

/// Heroic Charge: "Kicker {1}{R}. Creatures you control get +2/+1 until end
/// of turn. If this spell was kicked, those creatures also gain trample."
#[test]
fn heroic_charge_pumps_and_tramples_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HEROIC_CHARGE])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let plain = resolve_top(&cast(&s, P0, &HEROIC_CHARGE, vec![], Payment::from_pool()));
    assert_eq!(plain.power(bears), Some(4));
    assert_eq!(plain.toughness(bears), Some(3));
    assert!(!plain.has_keyword(bears, Keyword::Trample));
    assert_eq!(plain.power(giant), Some(3));
    let kicked = resolve_top(&cast(&s, P0, &HEROIC_CHARGE, vec![], kick_pool(&[0])));
    assert_eq!(kicked.power(bears), Some(4));
    assert!(kicked.has_keyword(bears, Keyword::Trample));
    assert!(!kicked.has_keyword(giant, Keyword::Trample));
}

/// Join Forces: "Untap up to two target creatures. They each get +2/+2 until
/// end of turn."
#[test]
fn join_forces_untaps_and_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JOIN_FORCES])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let theirs = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &JOIN_FORCES,
            vec![
                Target::Object(bears),
                Target::Object(giant),
                Target::Object(theirs)
            ],
            Payment::from_pool()
        )
        .is_err(),
        "three targets"
    );
    let done = resolve_top(&cast(
        &s,
        P0,
        &JOIN_FORCES,
        vec![Target::Object(bears), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    for id in [bears, theirs] {
        assert!(!done.object(id).unwrap().tapped);
        assert_eq!(done.power(id), Some(4));
        assert_eq!(done.toughness(id), Some(4));
    }
    assert!(done.object(giant).unwrap().tapped);
    assert_eq!(done.power(giant), Some(3));
}

/// Juniper Order Rootweaver: "Kicker {G}. When this creature enters, if it
/// was kicked, put a +1/+1 counter on target creature you control."
#[test]
fn juniper_order_rootweaver_puts_a_counter_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[JUNIPER_ORDER_ROOTWEAVER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &JUNIPER_ORDER_ROOTWEAVER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUNIPER_ORDER_ROOTWEAVER,
        vec![],
        kick_pool(&[0]),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        targets_refused(&s, vec![Target::Object(giant)]),
        "an opponent's creature"
    );
    let s = settle(&s, Target::Object(bears));
    assert_eq!(plus_counters_on(&s, bears), 1);
}

/// Knight of Dawn's Light: "First strike. If you would gain life, you gain
/// that much life plus 1 instead. {1}{W}: This creature gets +1/+1 until end
/// of turn."
#[test]
fn knight_of_dawns_light_gains_extra_life_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_DAWNS_LIGHT])
        .hand(P0, &[MESA_CAVALIER])
        .mana(P0, ManaType::White, 5)
        .build();
    let knight = on_bf(&s, P0, &KNIGHT_OF_DAWNS_LIGHT);
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    let after = settle(
        &cast(&s, P0, &MESA_CAVALIER, vec![], Payment::from_pool()),
        Target::Player(P1),
    );
    assert_eq!(after.player(P0).life, 23, "2 + 1");
    let index = ability_index(&s, knight, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, knight, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(knight), Some(3));
    assert_eq!(s.toughness(knight), Some(3));
    // The opponent's life gain isn't affected.
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_DAWNS_LIGHT])
        .hand(P1, &[MESA_CAVALIER])
        .active_player(P1)
        .mana(P1, ManaType::White, 3)
        .build();
    let s = settle(
        &cast(&s, P1, &MESA_CAVALIER, vec![], Payment::from_pool()),
        Target::Player(P0),
    );
    assert_eq!(s.player(P1).life, 22);
}

/// Leyline Binding: "Flash. Domain — This spell costs {1} less to cast for
/// each basic land type among lands you control. When this enchantment
/// enters, exile target nonland permanent an opponent controls until this
/// enchantment leaves the battlefield."
#[test]
fn leyline_binding_costs_less_with_domain_and_exiles_until_it_leaves() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PLAINS, ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[LEYLINE_BINDING, DISENCHANT]);
    // Two basic land types: {3}{W}, four mana (it also has flash: cast in
    // combat).
    let s = base.clone().mana(P0, ManaType::White, 3).build();
    let s = attack(&s, P0, &[on_bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(
        try_cast(&s, P0, &LEYLINE_BINDING, vec![], Payment::from_pool()).is_err(),
        "three mana isn't enough"
    );
    let s = base.clone().mana(P0, ManaType::White, 6).build();
    let s = attack(&s, P0, &[on_bf(&s, P0, &GRIZZLY_BEARS)], P1);
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let forest = on_bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&s, vec![Target::Object(forest)]), "a land");
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 2, "paid four of six");
    let binding = on_bf(&s, P0, &LEYLINE_BINDING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(binding)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // Five basic land types: it costs {W}.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LEYLINE_BINDING])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(&s, P0, &LEYLINE_BINDING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Mesa Cavalier: "Flying. When this creature enters, you gain 2 life."
#[test]
fn mesa_cavalier_flies_and_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[MESA_CAVALIER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MESA_CAVALIER, vec![], Payment::from_pool()));
    assert!(s.has_keyword(on_bf(&s, P0, &MESA_CAVALIER), Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Phyrexian Missionary: "Kicker {1}{B}. Lifelink. When this creature enters,
/// if it was kicked, return target creature card from your graveyard to your
/// hand."
#[test]
fn phyrexian_missionary_returns_a_creature_card_when_kicked() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, PLAINS])
        .hand(P0, &[PHYREXIAN_MISSIONARY])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_MISSIONARY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
    assert!(plain.has_keyword(on_bf(&plain, P0, &PHYREXIAN_MISSIONARY), Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_MISSIONARY,
        vec![],
        kick_pool(&[0]),
    ));
    assert!(
        targets_refused(&s, vec![Target::Object(plains)]),
        "a land card"
    );
    let s = settle(&s, Target::Object(bears));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Runic Shot: "Kicker {U}. Destroy target tapped creature. If this spell was
/// kicked, scry 2."
#[test]
fn runic_shot_destroys_a_tapped_creature_and_scries_when_kicked() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RUNIC_SHOT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &RUNIC_SHOT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped creature"
    );
    let plain = resolve_top(&cast(
        &s,
        P0,
        &RUNIC_SHOT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(plain.pending.is_none(), "no scry");
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &RUNIC_SHOT,
        vec![Target::Object(giant)],
        kick_pool(&[0]),
    ));
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(matches!(
        kicked.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let _ = keep_all(&kicked);
}

/// Samite Herbalist: "Whenever this creature becomes tapped, you gain 1 life
/// and scry 1."
#[test]
fn samite_herbalist_gains_life_and_scries_when_it_becomes_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAMITE_HERBALIST])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let herbalist = on_bf(&s, P0, &SAMITE_HERBALIST);
    let s = attack(&s, P0, &[herbalist], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Serra Paragon: "Flying. Once during each of your turns, you may play a
/// land from your graveyard or cast a permanent spell with mana value 3 or
/// less from your graveyard. If you do, it gains 'When this permanent is put
/// into a graveyard from the battlefield, exile it and you gain 2 life.'"
#[test]
fn serra_paragon_plays_from_the_graveyard_once_per_turn() {
    let base = Scenario::new()
        .battlefield(P0, &[SERRA_PARAGON])
        .graveyard(P0, &[PLAINS, GRIZZLY_BEARS, ARGIVIAN_PHALANX]);
    let s = base.clone().mana(P0, ManaType::Green, 2).build();
    assert!(s.has_keyword(on_bf(&s, P0, &SERRA_PARAGON), Keyword::Flying));
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let phalanx = s.find_in_graveyard(P0, &ARGIVIAN_PHALANX).unwrap();
    assert!(
        cast_from(&s, P0, phalanx, vec![], Payment::from_pool()).is_err(),
        "mana value 6"
    );
    // A land from the graveyard, then the permission is used up.
    let played = act(&s, GameAction::play_land(P0, plains).build());
    assert!(played.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(
        cast_from(&played, P0, bears, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
    // A spell from the graveyard: the permission is used up for lands too.
    let cast_bears = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(cast_bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        apply(
            &cast_bears,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "once each turn"
    );
    // It dies: exiled instead, and you gain 2 life.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_PARAGON])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s, Target::Player(P1));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.exile.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.name == "Grizzly Bears")
    }));
    assert_eq!(s.player(P0).life, 22);
    // A creature that wasn't played with it goes to the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Shalai's Acolyte: "Kicker {1}{G}. Flying. If this creature was kicked, it
/// enters with two +1/+1 counters on it."
#[test]
fn shalais_acolyte_enters_with_counters_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[SHALAIS_ACOLYTE])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &SHALAIS_ACOLYTE,
        vec![],
        Payment::from_pool(),
    ));
    let acolyte = on_bf(&plain, P0, &SHALAIS_ACOLYTE);
    assert!(plain.has_keyword(acolyte, Keyword::Flying));
    assert_eq!(plain.power(acolyte), Some(3));
    assert_eq!(plus_counters_on(&plain, acolyte), 0);
    let kicked = resolve_top(&cast(&s, P0, &SHALAIS_ACOLYTE, vec![], kick_pool(&[0])));
    let acolyte = on_bf(&kicked, P0, &SHALAIS_ACOLYTE);
    assert_eq!(plus_counters_on(&kicked, acolyte), 2);
    assert_eq!(kicked.power(acolyte), Some(5));
    assert_eq!(kicked.toughness(acolyte), Some(6));
}

/// Stall for Time: "Kicker {1}{U}. Tap up to two target creatures. If this
/// spell was kicked, put a stun counter on each of those creatures. Draw a
/// card."
#[test]
fn stall_for_time_taps_stuns_when_kicked_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[STALL_FOR_TIME])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let targets = vec![Target::Object(bears), Target::Object(giant)];
    let plain = resolve_top(&cast(
        &s,
        P0,
        &STALL_FOR_TIME,
        targets.clone(),
        Payment::from_pool(),
    ));
    for id in [bears, giant] {
        assert!(plain.object(id).unwrap().tapped);
        assert_eq!(stun_counters_on(&plain, id), 0);
    }
    assert!(plain.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    let kicked = resolve_top(&cast(&s, P0, &STALL_FOR_TIME, targets, kick_pool(&[0])));
    for id in [bears, giant] {
        assert!(kicked.object(id).unwrap().tapped);
        assert_eq!(stun_counters_on(&kicked, id), 1);
    }
    assert!(kicked.find_in_hand(P0, &ISLAND).is_some());
    // Up to two: no targets still draws.
    let none = resolve_top(&cast(&s, P0, &STALL_FOR_TIME, vec![], Payment::from_pool()));
    assert!(none.find_in_hand(P0, &ISLAND).is_some());
}

/// Temporary Lockdown: "When this enchantment enters, exile each nonland
/// permanent with mana value 2 or less until this enchantment leaves the
/// battlefield."
#[test]
fn temporary_lockdown_exiles_cheap_nonland_permanents_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, PLAINS])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[TEMPORARY_LOCKDOWN, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPORARY_LOCKDOWN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some(), "a land");
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "a land");
    let lockdown = on_bf(&s, P0, &TEMPORARY_LOCKDOWN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(lockdown)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Valiant Veteran: "Other Soldiers you control get +1/+1. {3}{W}{W}, Exile
/// this card from your graveyard: Put a +1/+1 counter on each Soldier you
/// control."
#[test]
fn valiant_veteran_pumps_other_soldiers_and_adds_counters_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VALIANT_VETERAN, GUARDIAN_OF_NEW_BENALIA, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[GUARDIAN_OF_NEW_BENALIA])
        .graveyard(P0, &[VALIANT_VETERAN])
        .mana(P0, ManaType::White, 5)
        .build();
    let veteran = on_bf(&s, P0, &VALIANT_VETERAN);
    let guardian = on_bf(&s, P0, &GUARDIAN_OF_NEW_BENALIA);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = on_bf(&s, P1, &GUARDIAN_OF_NEW_BENALIA);
    assert_eq!(s.power(veteran), Some(2), "not itself");
    assert_eq!(s.power(guardian), Some(3));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(2));
    let card = s.find_in_graveyard(P0, &VALIANT_VETERAN).unwrap();
    let index = ability_index(&s, card, "Exile this card from your graveyard");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &VALIANT_VETERAN).is_none());
    assert_eq!(plus_counters_on(&s, veteran), 1);
    assert_eq!(plus_counters_on(&s, guardian), 1);
    assert_eq!(plus_counters_on(&s, bears), 0, "not a Soldier");
    assert_eq!(plus_counters_on(&s, theirs), 0, "not yours");
}

/// Wingmantle Chaplain: "Defender. When this creature enters, create a 1/1
/// white Bird creature token with flying for each creature with defender you
/// control. Whenever another creature you control with defender enters,
/// create a 1/1 white Bird creature token with flying."
#[test]
fn wingmantle_chaplain_makes_birds_for_defenders() {
    fn birds(s: &GameState) -> usize {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
            .count()
    }
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_DRAWBRIDGE, GRIZZLY_BEARS])
        .hand(P0, &[WINGMANTLE_CHAPLAIN])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGMANTLE_CHAPLAIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(on_bf(&s, P0, &WINGMANTLE_CHAPLAIN), Keyword::Defender));
    let s = resolve_top(&s);
    assert_eq!(birds(&s), 2, "the Drawbridge and the Chaplain itself");
    // Later defenders each make one; other creatures make none.
    let s = Scenario::new()
        .battlefield(P0, &[WINGMANTLE_CHAPLAIN])
        .hand(P0, &[CLOCKWORK_DRAWBRIDGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(birds(&s), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOCKWORK_DRAWBRIDGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(birds(&s), 1);
}

/// Defiler of Faith: "As an additional cost to cast white permanent spells,
/// you may pay 2 life. Those spells cost {W} less to cast if you paid life
/// this way. ... Whenever you cast a white permanent spell, create a 1/1
/// white Soldier creature token."
#[test]
fn defiler_of_faith_trades_life_for_white_mana_and_makes_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_FAITH])
        .hand(P0, &[SAVANNAH_LIONS, LIGHTNING_BOLT])
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_FAITH).unwrap();
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "{{W}} unpaid"
    );
    let paid = Payment {
        additional: vec![AdditionalCost::LifeForReduction(defiler)],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], paid.clone());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.stack.len(), 2, "the Lions and the Soldier trigger");
    let s = resolve_top(&resolve_top(&s));
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 1);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // A red instant isn't a white permanent spell.
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], paid).is_err());
}

/// Anointed Peacekeeper: "As this creature enters, look at an opponent's
/// hand, then choose any card name. Spells your opponents cast with the
/// chosen name cost {2} more to cast. Activated abilities of sources with
/// the chosen name cost {2} more to activate unless they're mana
/// abilities."
#[test]
fn anointed_peacekeeper_taxes_the_chosen_name() {
    let peacekeeper = |named: &str, p0_mana: u32| {
        let s = Scenario::new()
            .hand(P0, &[ANOINTED_PEACEKEEPER])
            .battlefield(P0, &[PRODIGAL_SORCERER, LLANOWAR_ELVES])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::White, 3 + p0_mana)
            .mana(P1, ManaType::Red, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ANOINTED_PEACEKEEPER,
            vec![],
            Payment::from_pool(),
        ));
        name(&s, P0, named)
    };
    // The Sorcerer's ping costs {2} more; the Elves' mana ability doesn't.
    let s = peacekeeper("Prodigal Sorcerer", 0);
    let sorcerer = s.find_on_battlefield(P0, &PRODIGAL_SORCERER).unwrap();
    let ping = ability_index(&s, sorcerer, "damage");
    assert!(
        activate(
            &s,
            P0,
            sorcerer,
            ping,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s2 = peacekeeper("Prodigal Sorcerer", 2);
    let sorcerer2 = s2.find_on_battlefield(P0, &PRODIGAL_SORCERER).unwrap();
    assert!(
        activate(
            &s2,
            P0,
            sorcerer2,
            ping,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = peacekeeper("Llanowar Elves", 0);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tapped = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        tapped.player(P0).mana_pool.total(),
        1,
        "mana abilities cost no more"
    );
    // The opponent's Shock costs {2} more.
    let s = peacekeeper("Shock", 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s1 = cast_from(
        &s,
        P1,
        shock,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s1.player(P1).mana_pool.total(), 0, "{{R}} and {{2}} more");
}
