//! Behaviour tests for the colourless Commander 2014 (C14) cards: the
//! artifacts and lands, checked against their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// Unstable Obelisk: "{7}, {T}, Sacrifice this artifact: Destroy target
/// permanent."
#[test]
fn unstable_obelisk_destroys_any_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSTABLE_OBELISK])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = use_ability(
        &s,
        P0,
        &UNSTABLE_OBELISK,
        "Destroy target permanent",
        vec![Target::Object(forest)],
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &UNSTABLE_OBELISK).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Commander's Sphere: without a commander its first ability produces no
/// mana (the ruling); "Sacrifice this artifact: Draw a card", even tapped.
#[test]
fn commanders_sphere_is_sacrificed_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMANDERS_SPHERE])
        .unknown_library(P0, 2)
        .build();
    let sphere = bf(&s, P0, &COMMANDERS_SPHERE);
    let s = activate(&s, P0, sphere, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(sphere).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = use_ability(&s, P0, &COMMANDERS_SPHERE, "Draw a card", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &COMMANDERS_SPHERE).is_some());
}

/// Loreseeker's Stone: {3} and {1} more for each card in its controller's
/// hand, counted as it's activated (the ruling), not after the draw.
#[test]
fn loreseekers_stone_costs_more_for_each_card_in_hand() {
    let with = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[LORESEEKERS_STONE])
            .hand(P0, &[FOREST, FOREST])
            .hand(P1, &[FOREST, FOREST, FOREST])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let draw = |s: &GameState| use_ability(s, P0, &LORESEEKERS_STONE, "Draw three cards", vec![]);
    assert!(draw(&with(4)).is_err(), "{{3}} and two more");
    let s = resolve_top(&draw(&with(5)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 5);
}

/// Crown of Doom: whatever attacks its controller gets +2/+0.
#[test]
fn crown_of_doom_pumps_what_attacks_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CROWN_OF_DOOM])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = resolve_stack(&attack(&s, P1, &[bears, giant], P0));
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((4, 2), (5, 3)));
}

/// Crown of Doom: "Target player other than this artifact's owner gains
/// control of it. Activate only during your turn." Its new controller can't
/// hand it back (the ruling).
#[test]
fn crown_of_doom_is_handed_to_a_player_who_isnt_its_owner() {
    let start = Scenario::new()
        .battlefield(P0, &[CROWN_OF_DOOM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .battlefield(P1, &[WASTES, WASTES]);
    let s = plenty(start, P0).build();
    let to = |s: &GameState, by, whom| {
        use_ability(
            s,
            by,
            &CROWN_OF_DOOM,
            "Target player",
            vec![Target::Player(whom)],
        )
    };
    assert!(to(&s, P0, P0).is_err(), "its owner");
    let s = resolve_top(&to(&s, P0, P1).unwrap());
    let crown = bf(&s, P1, &CROWN_OF_DOOM);
    // It pumps what attacks P1 now.
    let s = to_declare_attackers(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&s, bears), (4, 2));
    // P1, on their own turn, can't give it back to its owner.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let i = ability_index(&s, crown, "Target player");
    let pay = Payment::tap(&s.find_all_on_battlefield(P1, &WASTES));
    let give = |whom| activate(&s, P1, crown, i, vec![Target::Player(whom)], pay.clone());
    assert!(give(P0).is_err(), "its owner");
    assert!(give(P1).is_ok(), "\"target player\": P1 isn't its owner");
}

/// Crown of Doom: not on another player's turn.
#[test]
fn crown_of_doom_only_on_your_turn() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[CROWN_OF_DOOM]),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let give = use_ability(
        &s,
        P0,
        &CROWN_OF_DOOM,
        "Target player",
        vec![Target::Player(P1)],
    );
    assert!(give.is_err());
}

/// Masterwork of Ingenuity enters as a copy of an Equipment, unattached
/// (the ruling), or as itself.
#[test]
fn masterwork_of_ingenuity_copies_an_equipment() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &BONESPLITTER, P1, &GRIZZLY_BEARS)
        .hand(P0, &[MASTERWORK_OF_INGENUITY])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let splitter = bf(&s, P1, &BONESPLITTER);
    let s = play(&s, P0, &MASTERWORK_OF_INGENUITY, vec![]);
    let copied = choose(&s, P0, vec![splitter]);
    let copy = bf(&copied, P0, &BONESPLITTER);
    assert!(copied.object(copy).unwrap().attached_to.is_none());
    assert_eq!(pt(&copied, bf(&copied, P1, &GRIZZLY_BEARS)), (4, 2));
    let not = choose(&s, P0, vec![]);
    assert!(
        not.find_on_battlefield(P0, &MASTERWORK_OF_INGENUITY)
            .is_some()
    );
}

/// P0's Assault Suit on P0's Grizzly Bears (tapped), as P1's upkeep begins.
fn assault_suit_at_their_upkeep(scenario: Scenario) -> (GameState, ObjectId) {
    let s = at_upkeep_of(
        scenario
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &ASSAULT_SUIT, P0, &GRIZZLY_BEARS),
        P1,
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    (s, bears)
}

/// Assault Suit: at each opponent's upkeep its controller may lend them the
/// creature, untapped; there it can't attack the Suit's controller.
#[test]
fn assault_suit_lends_the_creature_for_the_turn() {
    let (s, bears) = assault_suit_at_their_upkeep(Scenario::new());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P1, &[bears], P0).is_err(),
        "\"can't attack you\": the Suit's controller"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.object(bears).unwrap().controller, P0);
    // Back with its owner it attacks P1.
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Assault Suit: declining keeps the creature.
#[test]
fn assault_suit_may_keep_the_creature() {
    let (s, bears) = assault_suit_at_their_upkeep(Scenario::new());
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(s.stack.is_empty());
}

/// Assault Suit's "if you do, untap it": a tapped creature is untapped as
/// the opponent gains control of it.
#[test]
fn assault_suit_untaps_the_creature_it_lends() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .attached(P0, &ASSAULT_SUIT, P0, &GRIZZLY_BEARS),
        P1,
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(tapped(&s, bears));
    let s = option(&resolve_top(&s), P0, 1);
    assert!(!tapped(&s, bears));
}

/// Assault Suit: the equipped creature can't be sacrificed; another is
/// (the ruling), and with no other nothing is.
#[test]
fn assault_suit_keeps_the_creature_from_being_sacrificed() {
    let edict = |others: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .battlefield(P1, &[GRIZZLY_BEARS])
                .battlefield(P1, others)
                .attached(P1, &ASSAULT_SUIT, P1, &GRIZZLY_BEARS)
                .hand(P0, &[DIABOLIC_EDICT]),
            P0,
        )
        .build();
        play(&s, P0, &DIABOLIC_EDICT, vec![Target::Player(P1)])
    };
    let s = edict(&[HILL_GIANT]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = edict(&[]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Arcane Lighthouse: the opponents' creatures lose hexproof and can't get
/// it again this turn, by a spell (whose other effects apply); creatures
/// that enter later are unaffected; it ends with the turn.
#[test]
fn arcane_lighthouse_takes_hexproof_from_what_they_control_now() {
    let flash =
        CardDefinition::creature(OracleId::new("test-late"), "Late", "{0}", &["Test"], 1, 1)
            .with_keywords(&[Keyword::Flash, Keyword::Hexproof, Keyword::Shroud]);
    let start = Scenario::new()
        .battlefield(P0, &[ARCANE_LIGHTHOUSE, SLIPPERY_BOGLE])
        .battlefield(P1, &[SLIPPERY_BOGLE, GRIZZLY_BEARS])
        .permanent(P1, flash.clone())
        .card_in_hand(P1, flash)
        .hand(P1, &[BLOSSOMING_DEFENSE])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P1, 2);
    let s = plenty(plenty(start, P0), P1).build();
    let bogle = bf(&s, P1, &SLIPPERY_BOGLE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let shrouded = s.find_on_battlefield_named(P1, "Late").unwrap();
    let bolt = |s: &GameState, at| {
        try_cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&s, bogle).is_err());
    let s = use_ability(&s, P0, &ARCANE_LIGHTHOUSE, "lose hexproof", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.has_keyword(bf(&s, P0, &SLIPPERY_BOGLE), Keyword::Hexproof),
        "P0's own"
    );
    assert!(!s.has_keyword(shrouded, Keyword::Shroud));
    // P1, in response to nothing, enters another and defends the Bears.
    let s = act(&s, GameAction::pass(P0));
    let late = s.find_in_hand_named(P1, "Late").unwrap();
    let s = resolve_top(&cast_from(&s, P1, late, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = play_from(&s, P1, &BLOSSOMING_DEFENSE, bears);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    assert!(bolt(&s, bogle).is_ok());
    assert!(bolt(&s, bears).is_ok());
    assert!(bolt(&s, shrouded).is_ok());
    let entered = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| *id != shrouded && s.object(*id).unwrap().card.name == "Late")
        .unwrap();
    assert!(bolt(&s, entered).is_err(), "it entered later");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(s.has_keyword(bogle, Keyword::Hexproof));
}

fn play_from(s: &GameState, player: PlayerId, card: &OracleId, at: ObjectId) -> GameState {
    play(s, player, card, vec![Target::Object(at)])
}

/// Myriad Landscape enters tapped, and finds up to two basic lands that
/// share a land type (one alone is fine: the ruling), tapped.
#[test]
fn myriad_landscape_finds_basics_that_share_a_type() {
    let s = Scenario::new().hand(P0, &[MYRIAD_LANDSCAPE]).build();
    let s = play_land(&s, P0, &MYRIAD_LANDSCAPE);
    assert!(tapped(&s, bf(&s, P0, &MYRIAD_LANDSCAPE)));

    let s = Scenario::new()
        .battlefield(P0, &[MYRIAD_LANDSCAPE])
        .library(P0, &[FOREST, ISLAND, FOREST, WASTELAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &MYRIAD_LANDSCAPE, "Search", vec![]).unwrap());
    let library = s.player(P0).library.clone();
    let find = |picks: &[usize]| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: picks.iter().map(|i| library[*i]).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(find(&[0, 1]).is_err(), "a Forest and an Island");
    assert!(find(&[3]).is_err(), "not basic");
    let one = find(&[1]).unwrap();
    assert!(tapped(&one, bf(&one, P0, &ISLAND)));
    let two = find(&[0, 2]).unwrap();
    let forests = two.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|f| tapped(&two, *f)));
}

/// Flamekin Village enters tapped unless an Elemental card is revealed from
/// hand; {R}, {T}: haste.
#[test]
fn flamekin_village_wants_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[FLAMEKIN_VILLAGE, FLAMEKIN_BRAWLER])
        .build();
    let asked = play_land(&s, P0, &FLAMEKIN_VILLAGE);
    let shown = option(&asked, P0, 1);
    assert!(!tapped(&shown, bf(&shown, P0, &FLAMEKIN_VILLAGE)));
    let not = option(&asked, P0, 0);
    assert!(tapped(&not, bf(&not, P0, &FLAMEKIN_VILLAGE)));
    let s = Scenario::new()
        .hand(P0, &[FLAMEKIN_VILLAGE, GRIZZLY_BEARS])
        .build();
    let s = play_land(&s, P0, &FLAMEKIN_VILLAGE);
    assert!(s.pending.is_none());
    assert!(tapped(&s, bf(&s, P0, &FLAMEKIN_VILLAGE)));
}

#[test]
fn flamekin_village_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEKIN_VILLAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let targets = vec![Target::Object(bears)];
    let s = resolve_top(&use_ability(&s, P0, &FLAMEKIN_VILLAGE, "haste", targets).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste));
}
