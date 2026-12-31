//! Behaviour tests for the red Avacyn Restored (AVR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `card` (a soulbond creature) on P0's battlefield; Grizzly Bears is cast
/// and paired with it (soulbond's second ability, 702.95a). Returns the
/// state, the soulbond creature and the Bears.
fn soulbond_paired_with_bears(card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = option(&resolve_top(&s), P0, 1);
    let me = s.find_on_battlefield(P0, &card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

/// Both paired creatures have `keyword`; neither has it unpaired.
fn soulbond_grants(card: OracleId, keyword: Keyword) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .build();
    let me = s.find_on_battlefield(P0, &card).unwrap();
    assert!(!s.has_keyword(me, keyword), "unpaired");
    let (s, me, bears) = soulbond_paired_with_bears(card);
    assert!(s.has_keyword(me, keyword));
    assert!(s.has_keyword(bears, keyword));
}

/// Hanweir Lancer: paired, both creatures have first strike.
#[test]
fn hanweir_lancer_pair_has_first_strike() {
    soulbond_grants(HANWEIR_LANCER, Keyword::FirstStrike);
}

/// Lightning Mauler: paired, both creatures have haste (the Bears may
/// attack the turn it entered).
#[test]
fn lightning_mauler_pair_has_haste() {
    soulbond_grants(LIGHTNING_MAULER, Keyword::Haste);
    let (s, _, bears) = soulbond_paired_with_bears(LIGHTNING_MAULER);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.object(bears).unwrap().is_attacking());
}

/// Stonewright: paired, each creature has "{R}: This creature gets +1/+0
/// until end of turn."
#[test]
fn stonewright_pair_has_firebreathing() {
    let (mut s, _, bears) = soulbond_paired_with_bears(STONEWRIGHT);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let i = ability_index(&s, bears, "{R}: This creature");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
}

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

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn unblocked_hit(s: &GameState, id: ObjectId) -> GameState {
    settle(&hit_unblocked(s, id))
}

/// P0's draw step on turn 3 with `library` on top and Mountains to pay with;
/// stops at the miracle reveal.
fn miracle_step(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, library)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn miracle_pay(s: &GameState, n: usize) -> Payment {
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&lands[..n])
    }
}

fn reveal(s: &GameState) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::Miracle { .. })),
        "{:?}",
        s.pending
    );
    resolve_top(&option(s, P0, 1))
}

/// Aggravate: 1 damage to each of a player's creatures, which must attack.
#[test]
fn aggravate_pings_and_forces_attacks() {
    let s = Scenario::new()
        .hand(P0, &[AGGRAVATE])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &AGGRAVATE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        try_declare_attack(&s, P0, &[], P1).is_err(),
        "they must attack this turn"
    );
}

/// Archwing Dragon: flying, haste; returns to hand at the end step.
#[test]
fn archwing_dragon_returns_to_hand_at_the_end_step() {
    let s = Scenario::new()
        .hand(P0, &[ARCHWING_DRAGON])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ARCHWING_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let d = s.find_on_battlefield(P0, &ARCHWING_DRAGON).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &ARCHWING_DRAGON).is_some());
}

/// Banners Raised, Battle Hymn, Dangerous Wager, Uncanny Speed, Rush of
/// Blood: the small red instants.
#[test]
fn small_red_instants() {
    let s = Scenario::new()
        .hand(P0, &[BANNERS_RAISED, UNCANNY_SPEED, RUSH_OF_BLOOD])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 8)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(&s, P0, &BANNERS_RAISED, vec![], Payment::from_pool()));
    assert_eq!((s.power(b), s.power(c)), (Some(3), Some(3)));
    let s = settle(&cast(
        &s,
        P0,
        &UNCANNY_SPEED,
        vec![Target::Object(c)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(c), Some(6));
    assert!(s.has_keyword(c, Keyword::Haste));
    let s = settle(&cast(
        &s,
        P0,
        &RUSH_OF_BLOOD,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(b), Some(6), "+X/+0 where X is its power");
    // Battle Hymn adds {R} per creature; Dangerous Wager.
    let s = Scenario::new()
        .hand(P0, &[BATTLE_HYMN, DANGEROUS_WAGER, THUNDERBOLT])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(&s, P0, &BATTLE_HYMN, vec![], Payment::from_pool()));
    // Two Red from Battle Hymn pays Dangerous Wager.
    let s = settle(&cast(
        &s,
        P0,
        &DANGEROUS_WAGER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "Thunderbolt was discarded; two drawn"
    );
    assert!(s.find_in_hand(P0, &THUNDERBOLT).is_none());
}

/// Bonfire of the Damned: X to the player and each of their creatures;
/// miracle {X}{R}.
#[test]
fn bonfire_of_the_damned_burns_a_player_and_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BONFIRE_OF_THE_DAMNED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &BONFIRE_OF_THE_DAMNED,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Miracle with X = 2: {2}{R} from three Mountains.
    let s = miracle_step(&[BONFIRE_OF_THE_DAMNED]);
    let card = s.find_in_hand(P0, &BONFIRE_OF_THE_DAMNED).unwrap();
    let s = reveal(&s);
    let pay = miracle_pay(&s, 3);
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(pay)
            .x(2)
            .build(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Burn at the Stake: three damage per creature tapped.
#[test]
fn burn_at_the_stake_deals_three_per_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[BURN_AT_THE_STAKE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ids = [
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
    ];
    let s = settle(&cast(
        &s,
        P0,
        &BURN_AT_THE_STAKE,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Tap(ids.to_vec())],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.player(P1).life, 14);
}

/// Dual Casting: copy an instant or sorcery you control.
#[test]
fn dual_casting_copies_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DUAL_CASTING, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let i = ability_index(&s, b, "Copy target instant or sorcery");
    let s = activate(
        &s,
        P0,
        b,
        i,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16, "the original and the copy");
}

/// Falkenrath Exterminator: grows; deals damage equal to its counters.
#[test]
fn falkenrath_exterminator_grows_and_shoots() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_EXTERMINATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &FALKENRATH_EXTERMINATOR, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let e = s.find_on_battlefield(P0, &FALKENRATH_EXTERMINATOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "equal to the number of +1/+1 counters");
    let s = settle(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_EXTERMINATOR])
        .unknown_library(P0, 5)
        .build();
    let e = s.find_on_battlefield(P0, &FALKENRATH_EXTERMINATOR).unwrap();
    let s = unblocked_hit(&s, e);
    assert_eq!(plus(&s, e), 1);
}

/// Fervent Cathar: haste; the target can't block.
#[test]
fn fervent_cathar_stops_a_blocker() {
    let s = Scenario::new()
        .hand(P0, &[FERVENT_CATHAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &FERVENT_CATHAR, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    let c = s.find_on_battlefield(P0, &FERVENT_CATHAR).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[c], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, c)]).is_err());
}

/// Gang of Devils: 3 damage divided among up to three targets when it dies.
#[test]
fn gang_of_devils_divides_three_damage_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GANG_OF_DEVILS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = s.find_on_battlefield(P0, &GANG_OF_DEVILS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P1),
        ],
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
    assert_eq!(s.player(P1).life, 19, "1 damage");
}

/// Guise of Fire, Lightning Prowess and Malicious Intent: red Auras.
#[test]
fn red_auras_change_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &GUISE_OF_FIRE, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(3), Some(1)));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GUISE_OF_FIRE, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    // Lightning Prowess: haste and a pinger.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LIGHTNING_PROWESS, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(b, Keyword::Haste));
    let i = ability_index(&s, b, "deals 1 damage to any target");
    let s = settle(&activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    // Malicious Intent.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &MALICIOUS_INTENT, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, b, "can't block this turn");
    assert!(activate(&s, P0, b, i, vec![Target::Object(cub)], Payment::default()).is_ok());
}

/// Havengul Vampire, Heirs of Stromkirk, Hound of Griselbrand, Kruin Striker,
/// Riot Ringleader, Raging Poltergeist.
#[test]
fn red_creatures_with_counters_and_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVENGUL_VAMPIRE, HEIRS_OF_STROMKIRK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let v = s.find_on_battlefield(P0, &HAVENGUL_VAMPIRE).unwrap();
    let h = s.find_on_battlefield(P0, &HEIRS_OF_STROMKIRK).unwrap();
    assert!(s.has_keyword(h, Keyword::Intimidate));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, v), 1, "another creature died");
    let s = unblocked_hit(&s, h);
    assert_eq!(plus(&s, h), 1);
    // Hound of Griselbrand.
    let s = Scenario::new()
        .battlefield(P0, &[HOUND_OF_GRISELBRAND])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let hound = s.find_on_battlefield(P0, &HOUND_OF_GRISELBRAND).unwrap();
    assert!(s.has_keyword(hound, Keyword::DoubleStrike));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(hound)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &HOUND_OF_GRISELBRAND).unwrap();
    assert_eq!(plus(&s, back), 1, "undying");
    // Kruin Striker.
    let s = Scenario::new()
        .battlefield(P0, &[KRUIN_STRIKER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let k = s.find_on_battlefield(P0, &KRUIN_STRIKER).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, k), (Some(3), Some(1)));
    assert!(s.has_keyword(k, Keyword::Trample));
    // Riot Ringleader pumps Humans when it attacks.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIOT_RINGLEADER, KRUIN_STRIKER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let r = s.find_on_battlefield(P0, &RIOT_RINGLEADER).unwrap();
    let k = s.find_on_battlefield(P0, &KRUIN_STRIKER).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&s, P0, &[r], P1));
    assert_eq!(
        (s.power(r), s.power(k), s.power(b)),
        (Some(3), Some(3), Some(2))
    );
    assert_eq!(
        stats(
            &Scenario::new()
                .battlefield(P0, &[RAGING_POLTERGEIST])
                .build(),
            Scenario::new()
                .battlefield(P0, &[RAGING_POLTERGEIST])
                .build()
                .find_on_battlefield(P0, &RAGING_POLTERGEIST)
                .unwrap()
        ),
        (Some(6), Some(1))
    );
}

/// Kessig Malcontents: damage equal to the Humans you control.
#[test]
fn kessig_malcontents_deals_damage_per_human() {
    let s = Scenario::new()
        .hand(P0, &[KESSIG_MALCONTENTS])
        .battlefield(P0, &[DOOMED_TRAVELER, KRUIN_STRIKER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KESSIG_MALCONTENTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17, "three Humans including itself");
}

/// Pillar of Flame, Thunderbolt, Thunderous Wrath, Scalding Devil,
/// Somberwald Vigilante.
#[test]
fn red_burn_spells_and_pingers() {
    let s = Scenario::new()
        .hand(P0, &[PILLAR_OF_FLAME, THUNDERBOLT, THUNDEROUS_WRATH])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 14)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PILLAR_OF_FLAME,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(),
        "exiled instead"
    );
    let s = settle(&cast_mode(
        &s,
        P0,
        &THUNDERBOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage to a flier"
    );
}

#[test]
fn thunderbolt_modes_and_miracle() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERBOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast_mode_err(&s, bears).is_err(), "no flying");
    let s = settle(&cast_mode(
        &s,
        P0,
        &THUNDERBOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 17);
    // Thunderous Wrath for {R}.
    let s = miracle_step(&[THUNDEROUS_WRATH]);
    let card = s.find_in_hand(P0, &THUNDEROUS_WRATH).unwrap();
    let s = reveal(&s);
    let pay = miracle_pay(&s, 1);
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], pay).unwrap());
    assert_eq!(s.player(P1).life, 15);
}

fn try_cast_mode_err(s: &GameState, bad: ObjectId) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &THUNDERBOLT).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bad)])
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn scalding_devil_and_somberwald_vigilante() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALDING_DEVIL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let d = s.find_on_battlefield(P0, &SCALDING_DEVIL).unwrap();
    let i = ability_index(&s, d, "1 damage to target player");
    let s =
        settle(&activate(&s, P0, d, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOMBERWALD_VIGILANTE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let v = s.find_on_battlefield(P0, &SOMBERWALD_VIGILANTE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[v], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, v);
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Reforge the Soul: wheel; miracle {1}{R}.
#[test]
fn reforge_the_soul_wheels_both_hands() {
    let s = Scenario::new()
        .hand(P0, &[REFORGE_THE_SOUL, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &REFORGE_THE_SOUL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (7, 7));
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
    let s = miracle_step(&[REFORGE_THE_SOUL]);
    let card = s.find_in_hand(P0, &REFORGE_THE_SOUL).unwrap();
    let s = reveal(&s);
    let pay = miracle_pay(&s, 2);
    let s = settle(&cast_from(&s, P0, card, vec![], pay).unwrap());
    assert_eq!(s.player(P0).hand.len(), 7);
}

/// Rite of Ruin: each player sacrifices in the chosen order.
#[test]
fn rite_of_ruin_sacrifices_in_the_chosen_order() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_RUIN])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, BEAR_CUB, FOREST, FOREST, FOREST, SOL_RING],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, SOL_RING])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(&s, P0, &RITE_OF_RUIN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // The first order: artifacts, creatures, lands.
    let mut s = option(&s, P0, 0);
    for _ in 0..12 {
        if let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
            let cands = match &s.pending {
                Some(Decision::EffectChoice {
                    choice:
                        EffectChoice::Sacrifice {
                            candidates, count, ..
                        },
                    ..
                }) => candidates.iter().take(*count).cloned().collect::<Vec<_>>(),
                _ => break,
            };
            s = choose(&s, player, cands);
        } else {
            break;
        }
    }
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_none(),
        "one artifact"
    );
    assert_eq!(
        s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len()
            + s.find_all_on_battlefield(P0, &BEAR_CUB).len(),
        0,
        "two creatures"
    );
}

/// Tibalt: loot at random; damage by hand size; steal everything.
#[test]
fn tibalt_the_fiend_blooded_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TIBALT_THE_FIEND_BLOODED])
        .hand(P1, &[SHOCK, SHOCK, MURDER])
        .library(P0, &[FOREST, FOREST])
        .counters(P0, &TIBALT_THE_FIEND_BLOODED, CounterKind::Loyalty, 4)
        .build();
    let t = s
        .find_on_battlefield(P0, &TIBALT_THE_FIEND_BLOODED)
        .unwrap();
    let i = ability_index(&s, t, "Draw a card, then discard");
    let s1 = settle(&activate(&s, P0, t, i, vec![], Payment::default()).unwrap());
    assert_eq!(s1.player(P0).graveyard.len(), 1);
    let j = ability_index(&s, t, "number of cards in target player's hand");
    let s2 = settle(&activate(&s, P0, t, j, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s2.player(P1).life, 17);
    let s = Scenario::new()
        .battlefield(P0, &[TIBALT_THE_FIEND_BLOODED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &TIBALT_THE_FIEND_BLOODED, CounterKind::Loyalty, 4)
        .build();
    let t = s
        .find_on_battlefield(P0, &TIBALT_THE_FIEND_BLOODED)
        .unwrap();
    let k = ability_index(&s, t, "Gain control of all creatures");
    let s = settle(&activate(&s, P0, t, k, vec![], Payment::default()).unwrap());
    let bears = s
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears")
        .unwrap();
    assert_eq!(bears.controller, P0);
    assert!(s.has_keyword(bears.id, Keyword::Haste));
}

/// Tyrant of Discord: random sacrifices repeat while a nonland is sacrificed.
#[test]
fn tyrant_of_discord_repeats_until_a_land() {
    for seed in 0..6 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[TYRANT_OF_DISCORD])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, FOREST, FOREST])
            .mana(P0, ManaType::Red, 7)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TYRANT_OF_DISCORD,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = settle(&s);
        let lands = s.find_all_on_battlefield(P1, &FOREST).len();
        let creatures = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len()
            + s.find_all_on_battlefield(P1, &BEAR_CUB).len();
        assert!(
            lands <= 1 || creatures <= 1,
            "seed {seed}: it kept going until a land: {lands} lands, {creatures} creatures"
        );
        assert!(lands + creatures < 4, "something was sacrificed");
    }
}

/// Vexing Devil: an opponent may take 4 to have it sacrificed.
#[test]
fn vexing_devil_lets_the_opponent_choose() {
    for (take, devil_stays, life) in [(1, false, 16), (0, true, 20)] {
        let s = Scenario::new()
            .hand(P0, &[VEXING_DEVIL])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = settle(&cast(&s, P0, &VEXING_DEVIL, vec![], Payment::from_pool()));
        let s = option(&s, P1, take);
        assert_eq!(
            s.find_on_battlefield(P0, &VEXING_DEVIL).is_some(),
            devil_stays
        );
        assert_eq!(s.player(P1).life, life);
    }
}

/// Vigilante Justice and Zealous Conscripts.
#[test]
fn vigilante_justice_and_zealous_conscripts() {
    let s = Scenario::new()
        .battlefield(P0, &[VIGILANTE_JUSTICE])
        .hand(P0, &[DOOMED_TRAVELER])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = Scenario::new()
        .hand(P0, &[ZEALOUS_CONSCRIPTS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOUS_CONSCRIPTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
}

/// Thatcher Revolt: three hasty Humans, sacrificed at the end step.
#[test]
fn thatcher_revolt_makes_temporary_hasty_humans() {
    let s = Scenario::new()
        .hand(P0, &[THATCHER_REVOLT])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THATCHER_REVOLT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Human Token"), 3);
    let h = s
        .permanents()
        .find(|o| o.card.name == "Human Token")
        .unwrap()
        .id;
    assert!(s.has_keyword(h, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Human Token"), 0);
}

/// Malignus: half the highest opponent life total, rounded up.
#[test]
fn malignus_is_half_the_highest_opponent_life_rounded_up() {
    let s = Scenario::new()
        .life(P1, 15)
        .battlefield(P0, &[MALIGNUS])
        .build();
    let m = s.find_on_battlefield(P0, &MALIGNUS).unwrap();
    assert_eq!((s.power(m), s.toughness(m)), (Some(8), Some(8)));
}

/// Malignus (rulings): its damage can't be prevented: Fog Bank's "prevent
/// all combat damage that would be dealt to it" prevents none of it.
#[test]
fn malignus_damage_cant_be_prevented() {
    let s = Scenario::new()
        .life(P1, 6)
        .battlefield(P0, &[MALIGNUS])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let m = s.find_on_battlefield(P0, &MALIGNUS).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[m], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, fog, m);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(fog).is_none(), "3 damage to the 0/2 Fog Bank");
    assert!(s.find_in_graveyard(P1, &FOG_BANK).is_some());
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn pillar_of_flame_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PILLAR_OF_FLAME, MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &PILLAR_OF_FLAME,
        vec![cho],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}
