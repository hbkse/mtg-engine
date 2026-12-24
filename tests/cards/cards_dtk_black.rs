//! Behaviour tests for the black Dragons of Tarkir (DTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

/// Casts an exploit creature, resolves it and its exploit trigger, and
/// sacrifices `victim` (or declines with `None`); the exploited trigger is
/// then on the stack, still unresolved.
fn exploit(s: &GameState, card: &OracleId, victim: Option<ObjectId>) -> GameState {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    choose(&s, P0, victim.into_iter().collect())
}

fn colorless_creature() -> (OracleId, CardDefinition) {
    let id = OracleId::new("test-colorless-creature");
    (
        id.clone(),
        CardDefinition::creature(id, "Test Colorless", "{2}", &["Construct"], 2, 2),
    )
}

fn gold_creature() -> (OracleId, CardDefinition) {
    let id = OracleId::new("test-gold-creature");
    (
        id.clone(),
        CardDefinition::creature(id, "Test Gold", "{R}{G}", &["Bear"], 2, 2),
    )
}

// ----- Acid-Spewer Dragon -------------------------------------------------

#[test]
fn acid_spewer_dragon_megamorph_grows_the_other_dragons() {
    let s = Scenario::new()
        .hand(P0, &[ACID_SPEWER_DRAGON])
        .battlefield(P0, &[NOXIOUS_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[NOXIOUS_DRAGON])
        .mana(P0, ManaType::Black, 10)
        .build();
    let mine = bf(&s, P0, &NOXIOUS_DRAGON);
    let theirs = bf(&s, P1, &NOXIOUS_DRAGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &ACID_SPEWER_DRAGON);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!(counters(&s, id), 1, "its own megamorph counter only");
    assert_eq!(counters(&s, mine), 1);
    assert_eq!(counters(&s, theirs), 0, "you control");
    assert_eq!(counters(&s, bears), 0, "Dragons only");
}

// ----- Blood-Chin Fanatic, Blood-Chin Rager ------------------------------

#[test]
fn blood_chin_fanatic_drains_for_the_sacrificed_warriors_power() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BLOOD_CHIN_FANATIC, BLOODSOAKED_CHAMPION, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let fanatic = bf(&s, P0, &BLOOD_CHIN_FANATIC);
    let champ = bf(&s, P0, &BLOODSOAKED_CHAMPION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, fanatic, "Sacrifice another Warrior");
    let target = vec![Target::Player(P1)];
    assert!(
        activate(&s, P0, fanatic, i, target.clone(), sacrificing(&[bears])).is_err(),
        "a non-Warrior"
    );
    assert!(
        activate(&s, P0, fanatic, i, target.clone(), sacrificing(&[fanatic])).is_err(),
        "another"
    );
    let s = settle(&activate(&s, P0, fanatic, i, target, sacrificing(&[champ])).unwrap());
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

#[test]
fn blood_chin_rager_gives_attacking_warriors_menace() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOOD_CHIN_RAGER, BLOODSOAKED_CHAMPION, GRIZZLY_BEARS])
        .build();
    let rager = bf(&s, P0, &BLOOD_CHIN_RAGER);
    let champ = bf(&s, P0, &BLOODSOAKED_CHAMPION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[rager], P1);
    let s = settle(&s);
    assert!(s.has_keyword(rager, Keyword::Menace));
    assert!(
        s.has_keyword(champ, Keyword::Menace),
        "Warriors you control"
    );
    assert!(!s.has_keyword(bears, Keyword::Menace));
}

// ----- Butcher's Glee, Coat with Venom ------------------------------------

#[test]
fn butchers_glee_pumps_gives_lifelink_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[BUTCHERS_GLEE])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUTCHERS_GLEE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(5), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(bf(&s, P0, &GRIZZLY_BEARS), bears, "regenerated");
}

#[test]
fn coat_with_venom_gives_plus_one_plus_two_and_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[COAT_WITH_VENOM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COAT_WITH_VENOM,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(3), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

// ----- Corpseweft ---------------------------------------------------------

#[test]
fn corpseweft_exiles_creature_cards_for_a_tapped_token_twice_their_number() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSEWEFT])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let corpseweft = bf(&s, P0, &CORPSEWEFT);
    let i = ability_index(&s, corpseweft, "Exile one or more");
    let exile = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::from_pool()
    };
    // At least one card, and only creature cards.
    assert!(activate(&s, P0, corpseweft, i, vec![], exile(vec![])).is_err());
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(activate(&s, P0, corpseweft, i, vec![], exile(vec![shock])).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, corpseweft, i, vec![], exile(vec![bears, cub])).unwrap());
    let horror = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Zombie Horror Token")
        .unwrap();
    assert!(horror.tapped);
    let id = horror.id;
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
    assert!(in_gy(&s, P0, &SHOCK));
}

// ----- Damnable Pact, Death Wind, Flatten, Defeat -------------------------

#[test]
fn damnable_pact_draws_and_loses_x() {
    let s = Scenario::new()
        .hand(P0, &[DAMNABLE_PACT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DAMNABLE_PACT,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn death_wind_gives_minus_x_minus_x() {
    let s = Scenario::new()
        .hand(P0, &[DEATH_WIND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DEATH_WIND,
        vec![obj(angel)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, angel), (Some(1), Some(1)));
}

#[test]
fn flatten_gives_minus_four_minus_four() {
    let s = Scenario::new()
        .hand(P0, &[FLATTEN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLATTEN,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn defeat_only_targets_power_two_or_less() {
    let s = Scenario::new()
        .hand(P0, &[DEFEAT, DEFEAT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &DEFEAT, vec![obj(giant)], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFEAT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
}

// ----- Deadly Wanderings --------------------------------------------------

#[test]
fn deadly_wanderings_only_with_exactly_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADLY_WANDERINGS, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[DEADLY_WANDERINGS, GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}

// ----- Deathbringer Regent ------------------------------------------------

#[test]
fn deathbringer_regent_destroys_all_other_creatures_with_five_others() {
    for (others, destroyed) in [(5usize, true), (4, false)] {
        let board = [
            GRIZZLY_BEARS,
            BEAR_CUB,
            GRIZZLY_BEARS,
            BEAR_CUB,
            SERRA_ANGEL,
        ];
        let s = Scenario::new()
            .hand(P0, &[DEATHBRINGER_REGENT])
            .battlefield(P0, &board[..2])
            .battlefield(P1, &board[2..others])
            .mana(P0, ManaType::Black, 7)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &DEATHBRINGER_REGENT,
            vec![],
            Payment::from_pool(),
        ));
        let s = settle(&s);
        assert!(on_bf(&s, P0, &DEATHBRINGER_REGENT));
        assert_eq!(on_bf(&s, P0, &BEAR_CUB), !destroyed, "{others} others");
    }
}

// ----- Dutiful Attendant --------------------------------------------------

#[test]
fn dutiful_attendant_returns_another_creature_card_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DUTIFUL_ATTENDANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &DUTIFUL_ATTENDANT);
    let s = cast(&s, P0, &SHOCK, vec![obj(me)], Payment::from_pool());
    let s = settle(&s);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(in_gy(&s, P0, &DUTIFUL_ATTENDANT), "not itself");
}

// ----- Foul Renewal -------------------------------------------------------

#[test]
fn foul_renewal_returns_a_card_and_shrinks_by_its_toughness() {
    let s = Scenario::new()
        .hand(P0, &[FOUL_RENEWAL])
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_RENEWAL,
        vec![obj(angel), obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(in_gy(&s, P1, &HILL_GIANT), "-4/-4 on a 3/3");
}

// ----- Foul-Tongue Invocation ---------------------------------------------

#[test]
fn foul_tongue_invocation_gains_four_with_a_dragon() {
    // No Dragon: no life.
    let base = || {
        Scenario::new()
            .hand(P0, &[FOUL_TONGUE_INVOCATION])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
    };
    let s = base().build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_TONGUE_INVOCATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(life(&s, P0), 20);
    // Controlling a Dragon as you cast it.
    let s = base().battlefield(P0, &[NOXIOUS_DRAGON]).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_TONGUE_INVOCATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 24);
    // Revealing a Dragon card from hand as an additional cost.
    let s = base().hand(P0, &[NOXIOUS_DRAGON]).build();
    let dragon = s.find_in_hand(P0, &NOXIOUS_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_TONGUE_INVOCATION,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Reveal(dragon)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(life(&s, P0), 24);
    assert!(
        s.find_in_hand(P0, &NOXIOUS_DRAGON).is_some(),
        "only revealed"
    );
}

// ----- Foul-Tongue Shriek -------------------------------------------------

#[test]
fn foul_tongue_shriek_counts_attacking_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[FOUL_TONGUE_SHRIEK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[a, b], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUL_TONGUE_SHRIEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

// ----- Gravepurge ---------------------------------------------------------

/// Gravepurge: "Put any number of target creature cards from your graveyard
/// on top of your library. Draw a card." Rule 401.4 (ruling: "You choose
/// the order of the cards you put on top of your library"): their owner
/// orders them, then the top one is drawn.
#[test]
fn gravepurge_puts_creature_cards_on_top_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEPURGE])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAVEPURGE,
        vec![obj(bears), obj(cub)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::OrderCards {
            cards,
            bottom: false,
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("the owner orders them: {:?}", s.pending);
    };
    let named = |name: &str| {
        cards
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    // Bear Cub on top: it's the card drawn.
    let s = choose(&s, P0, vec![named("Bear Cub"), named("Grizzly Bears")]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, vec!["Grizzly Bears", "Forest", "Island"]);
    assert!(in_gy(&s, P0, &SHOCK));
}

// ----- Hand of Silumgar, Ukud Cobra, Wandering Tombshell -------------------

#[test]
fn hand_of_silumgar_and_ukud_cobra_have_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[HAND_OF_SILUMGAR, UKUD_COBRA, WANDERING_TOMBSHELL])
        .build();
    let hand = bf(&s, P0, &HAND_OF_SILUMGAR);
    let cobra = bf(&s, P0, &UKUD_COBRA);
    let shell = bf(&s, P0, &WANDERING_TOMBSHELL);
    assert!(s.has_keyword(hand, Keyword::Deathtouch));
    assert!(s.has_keyword(cobra, Keyword::Deathtouch));
    assert!(!s.has_keyword(shell, Keyword::Deathtouch));
    assert_eq!(stats(&s, hand), (Some(2), Some(1)));
    assert_eq!(stats(&s, cobra), (Some(2), Some(5)));
    assert_eq!(stats(&s, shell), (Some(1), Some(6)));
}

// ----- Marang River Skeleton, Marsh Hulk ----------------------------------

#[test]
fn marang_river_skeleton_regenerates_and_megamorphs() {
    let s = Scenario::new()
        .battlefield(P0, &[MARANG_RIVER_SKELETON])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &MARANG_RIVER_SKELETON);
    let i = ability_index(&s, id, "Regenerate");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool()));
    assert_eq!(bf(&s, P0, &MARANG_RIVER_SKELETON), id);

    let s = Scenario::new()
        .hand(P0, &[MARANG_RIVER_SKELETON])
        .mana(P0, ManaType::Black, 7)
        .build();
    let (s, id) = cast_face_down(&s, &MARANG_RIVER_SKELETON);
    let s = turn_up(&s, id);
    assert_eq!(counters(&s, id), 1);
    assert_eq!(stats(&s, id), (Some(2), Some(2)));
}

#[test]
fn marsh_hulk_megamorphs_into_a_five_seven() {
    let s = Scenario::new()
        .hand(P0, &[MARSH_HULK])
        .mana(P0, ManaType::Black, 10)
        .build();
    let (s, id) = cast_face_down(&s, &MARSH_HULK);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(5), Some(7)));
}

// ----- Exploit creatures --------------------------------------------------

#[test]
fn minister_of_pain_shrinks_opposing_creatures_only_when_it_exploits() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[MINISTER_OF_PAIN])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = setup();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&exploit(&s, &MINISTER_OF_PAIN, Some(bears)));
    assert_eq!(stats(&s, angel), (Some(3), Some(3)));
    // Declined: nothing.
    let s = setup();
    let s = settle(&exploit(&s, &MINISTER_OF_PAIN, None));
    assert_eq!(stats(&s, bf(&s, P1, &SERRA_ANGEL)), (Some(4), Some(4)));
}

#[test]
fn qarsi_sadist_drains_two_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[QARSI_SADIST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = exploit(&s, &QARSI_SADIST, Some(bears));
    let s = target_if_asked(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

#[test]
fn rakshasa_gravecaller_makes_two_zombies_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[RAKSHASA_GRAVECALLER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&exploit(&s, &RAKSHASA_GRAVECALLER, Some(bears)));
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 2);
}

#[test]
fn silumgar_butcher_gives_minus_three_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[SILUMGAR_BUTCHER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = exploit(&s, &SILUMGAR_BUTCHER, Some(bears));
    let s = target_if_asked(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert_eq!(stats(&s, angel), (Some(1), Some(1)));
}

#[test]
fn vulturous_aven_draws_two_and_loses_two_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[VULTUROUS_AVEN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&exploit(&s, &VULTUROUS_AVEN, Some(bears)));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(life(&s, P0), 18);
    let aven = bf(&s, P0, &VULTUROUS_AVEN);
    assert!(s.has_keyword(aven, Keyword::Flying));
}

#[test]
fn sidisi_undead_vizier_may_tutor_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[SIDISI_UNDEAD_VIZIER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = exploit(&s, &SIDISI_UNDEAD_VIZIER, Some(bears));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = settle(&choose(&s, P0, vec![shock]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    let sidisi = bf(&s, P0, &SIDISI_UNDEAD_VIZIER);
    assert!(s.has_keyword(sidisi, Keyword::Deathtouch));
}

#[test]
fn exploit_creatures_do_nothing_when_you_decline() {
    let s = Scenario::new()
        .hand(P0, &[RAKSHASA_GRAVECALLER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&exploit(&s, &RAKSHASA_GRAVECALLER, None));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

// ----- Reach-style removal and others --------------------------------------

#[test]
fn ultimate_price_destroys_monocolored_creatures_only() {
    let (gold_id, gold) = gold_creature();
    let (colorless_id, colorless) = colorless_creature();
    let s = Scenario::new()
        .hand(P0, &[ULTIMATE_PRICE, ULTIMATE_PRICE, ULTIMATE_PRICE])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, gold)
        .permanent(P1, colorless)
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let gold_obj = bf(&s, P1, &gold_id);
    let colorless_obj = bf(&s, P1, &colorless_id);
    assert!(
        try_cast(
            &s,
            P0,
            &ULTIMATE_PRICE,
            vec![obj(gold_obj)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &ULTIMATE_PRICE,
            vec![obj(colorless_obj)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULTIMATE_PRICE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn virulent_plague_shrinks_creature_tokens_only() {
    let s = Scenario::new()
        .hand(P0, &[HORDELING_OUTBURST])
        .battlefield(P0, &[VIRULENT_PLAGUE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HORDELING_OUTBURST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.is_creature())
            .count(),
        0,
        "1/1 tokens die at once"
    );
    assert_eq!(stats(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(2), Some(2)));
}

#[test]
fn shambling_goblin_shrinks_an_opposing_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMBLING_GOBLIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = bf(&s, P0, &SHAMBLING_GOBLIN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(goblin)],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert_eq!(stats(&s, angel), (Some(3), Some(3)));
}

#[test]
fn sibsig_icebreakers_makes_each_player_discard() {
    let s = Scenario::new()
        .hand(P0, &[SIBSIG_ICEBREAKERS, FOREST, ISLAND])
        .hand(P1, &[SHOCK, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SIBSIG_ICEBREAKERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &SHOCK).unwrap()]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn self_inflicted_wound_sacrifices_a_green_or_white_creature_and_costs_two() {
    let s = Scenario::new()
        .hand(P0, &[SELF_INFLICTED_WOUND])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELF_INFLICTED_WOUND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, vec![bears]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P1, &SERRA_ANGEL) && s.object(giant).is_some());
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn self_inflicted_wound_does_nothing_without_a_green_or_white_creature() {
    let s = Scenario::new()
        .hand(P0, &[SELF_INFLICTED_WOUND])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELF_INFLICTED_WOUND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &HILL_GIANT));
    assert_eq!(life(&s, P1), 20, "they didn't sacrifice");
}

// ----- Risen Executioner --------------------------------------------------

#[test]
fn risen_executioner_buffs_zombies_and_can_be_cast_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[RISEN_EXECUTIONER, ROTTING_MASTODON])
        .build();
    let me = bf(&s, P0, &RISEN_EXECUTIONER);
    let mastodon = bf(&s, P0, &ROTTING_MASTODON);
    assert!(s.cant_block(me));
    assert_eq!(stats(&s, me), (Some(4), Some(3)), "other Zombies only");
    assert_eq!(stats(&s, mastodon), (Some(3), Some(9)));
}

#[test]
fn risen_executioner_costs_one_more_per_other_creature_card_in_the_graveyard() {
    let build = |mana: u32| {
        Scenario::new()
            .graveyard(P0, &[RISEN_EXECUTIONER, GRIZZLY_BEARS, BEAR_CUB])
            .mana(P0, ManaType::Black, mana)
            .build()
    };
    // {2}{B}{B} plus {1} for each of the two other creature cards.
    let s = build(5);
    let card = s.find_in_graveyard(P0, &RISEN_EXECUTIONER).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = build(6);
    let card = s.find_in_graveyard(P0, &RISEN_EXECUTIONER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(on_bf(&s, P0, &RISEN_EXECUTIONER));
}

// ----- Silumgar Assassin --------------------------------------------------

#[test]
fn silumgar_assassin_cant_be_blocked_by_greater_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SILUMGAR_ASSASSIN])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let assassin = bf(&s, P0, &SILUMGAR_ASSASSIN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[assassin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: assassin,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(angel).is_err(), "power 4 is greater than 2");
    assert!(try_block(bears).is_ok(), "power 2 is not greater");
}

#[test]
fn silumgar_assassin_megamorph_destroys_a_small_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[SILUMGAR_ASSASSIN])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let (s, id) = cast_face_down(&s, &SILUMGAR_ASSASSIN);
    let s = turn_up(&s, id);
    assert_eq!(counters(&s, id), 1);
    // Power 4 and your own creatures aren't legal targets.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P1, &SERRA_ANGEL));
}

/// Rule 702.109a: casts `card` from hand for its dash cost out of `pool`; it
/// has haste and returns to its owner's hand at the beginning of the next
/// end step. Returns the state with it on the battlefield.
fn dash_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let perm = s
        .find_on_battlefield(P0, card)
        .expect("dashed onto the battlefield");
    assert!(s.has_keyword(perm, Keyword::Haste), "dashed: haste");
    let later = through_end_step(&s);
    assert!(later.find_on_battlefield(P0, card).is_none());
    assert!(later.find_in_hand(P0, card).is_some(), "returned to hand");
    s
}

/// Ambuscade Shaman: "Whenever this creature or another creature you
/// control enters, that creature gets +2/+2 until end of turn. Dash
/// {3}{B}."
#[test]
fn ambuscade_shaman_pumps_entering_creatures_and_dashes() {
    let s = dash_check(
        &AMBUSCADE_SHAMAN,
        &[(ManaType::Black, 1), (ManaType::Colorless, 3)],
    );
    let id = s.find_on_battlefield(P0, &AMBUSCADE_SHAMAN).unwrap();
    // Its own enters trigger is on the stack.
    let s = resolve_top(&s);
    assert_eq!(s.power(id), Some(4));
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSCADE_SHAMAN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    let shaman = s.find_on_battlefield(P0, &AMBUSCADE_SHAMAN).unwrap();
    assert_eq!(s.power(shaman), Some(2));
}

/// Kolaghan Skirmisher: "Dash {2}{B}."
#[test]
fn kolaghan_skirmisher_dashes() {
    dash_check(
        &KOLAGHAN_SKIRMISHER,
        &[(ManaType::Black, 1), (ManaType::Colorless, 2)],
    );
}

/// Pitiless Horde: "At the beginning of your upkeep, you lose 2 life. Dash
/// {2}{B}{B}."
#[test]
fn pitiless_horde_costs_life_each_upkeep_and_dashes() {
    dash_check(
        &PITILESS_HORDE,
        &[(ManaType::Black, 2), (ManaType::Colorless, 2)],
    );
    let s = Scenario::new()
        .battlefield(P0, &[PITILESS_HORDE])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

/// Reckless Imp: "Flying. This creature can't block. Dash {1}{B}."
#[test]
fn reckless_imp_cant_block_and_dashes() {
    let s = dash_check(
        &RECKLESS_IMP,
        &[(ManaType::Black, 1), (ManaType::Colorless, 1)],
    );
    let id = s.find_on_battlefield(P0, &RECKLESS_IMP).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RECKLESS_IMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let imp = s.find_on_battlefield(P0, &RECKLESS_IMP).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = GameAction::declare_blockers(
        P0,
        vec![BlockDeclaration {
            blocker: imp,
            attacker: bears,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// Rules 607.2a, 601.3: it exiles an opponent's graveyard; its controller
/// may play lands and cast one spell each turn from among those cards.
#[test]
fn hedonists_trove_exiles_a_graveyard_and_casts_one_spell_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[HEDONISTS_TROVE])
        .graveyard(P1, &[SHOCK, LIGHTNING_BOLT, MOUNTAIN])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Black, 7)
        .build();
    let id = s.find_in_hand(P0, &HEDONISTS_TROVE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = s
        .exile
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(LIGHTNING_BOLT))
        .unwrap();
    let shock = s
        .exile
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(SHOCK))
        .unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[..1]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[1..])
        )
        .is_err(),
        "one spell this way each turn"
    );
}
