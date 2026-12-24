//! Behaviour tests for the white cards of Conspiracy: Take the Crown (CN2): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}
/// Custodi Peacekeeper: the highest number noted is 0 (ruling), so it taps
/// only creatures with power 0 or less.
#[test]
fn custodi_peacekeeper_taps_only_creatures_with_no_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CUSTODI_PEACEKEEPER])
        .battlefield(P1, &[ORNITHOPTER, SAVANNAH_LIONS])
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    assert!(use_ability(&s, P0, &CUSTODI_PEACEKEEPER, "Tap target", vec![obj(lions)]).is_err());
    let s = use_ability(
        &s,
        P0,
        &CUSTODI_PEACEKEEPER,
        "Tap target",
        vec![obj(thopter)],
    );
    assert!(resolve_top(&s.unwrap()).object(thopter).unwrap().tapped);
}

/// Noble Banneret and Paliano Vanguard: nothing was noted, so they pump
/// nothing.
#[test]
fn banneret_and_vanguard_pump_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_BANNERET, PALIANO_VANGUARD, CUSTODI_PEACEKEEPER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &NOBLE_BANNERET)), (3, 3));
    assert!(!s.has_keyword(bf(&s, P0, &NOBLE_BANNERET), Keyword::Lifelink));
    assert_eq!(pt(&s, bf(&s, P0, &CUSTODI_PEACEKEEPER)), (2, 3));
}

/// Sanctum Prelate: noncreature spells with exactly the chosen mana value
/// can't be cast, by anyone.
#[test]
fn sanctum_prelate_stops_the_chosen_mana_value() {
    let prelate = |number| {
        let s = plenty(plenty(Scenario::new(), P0), P1)
            .hand(P0, &[SANCTUM_PRELATE, LIGHTNING_BOLT, GRIZZLY_BEARS, BLAZE])
            .hand(P1, &[COUNTERSPELL, LIGHTNING_BOLT])
            .build();
        let s = play(&s, P0, &SANCTUM_PRELATE, vec![]);
        option(&s, P0, number)
    };
    let face = |s: &GameState, player| {
        let bolt = s.find_in_hand(player, &LIGHTNING_BOLT).unwrap();
        cast_from(
            s,
            player,
            bolt,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let blaze = |s: &GameState, x| {
        let action = GameAction::cast(P0, s.find_in_hand(P0, &BLAZE).unwrap())
            .x(x)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let one = prelate(1);
    assert!(face(&one, P0).is_err());
    let their_turn = act(&one, GameAction::pass(P0));
    assert!(face(&their_turn, P1).is_err(), "the opponent's too");
    assert!(blaze(&one, 0).is_err());
    assert!(blaze(&one, 1).is_ok(), "mana value 2 with X = 1");
    let two = prelate(2);
    assert!(face(&two, P0).is_ok());
    assert!(blaze(&two, 1).is_err());
    let bears = two.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&two, P0, bears, vec![], Payment::from_pool()).is_ok(),
        "a creature spell"
    );
    // "Choose a number": any number, however large.
    assert!(face(&prelate(1_000), P0).is_ok());
}

/// Rule 607.5a: a permanent that became a copy of it chose no number, so
/// it stops nothing, a spell with mana value 0 included.
#[test]
fn sanctum_prelate_with_no_number_chosen_stops_nothing() {
    let free = CardDefinition::sorcery(OracleId::new("test-free"), "Free", "{0}")
        .spell(vec![], Effect::draw(0));
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_PRELATE])
        .card_in_hand(P0, free)
        .build();
    let free = s.find_in_hand_named(P0, "Free").unwrap();
    assert!(cast_from(&s, P0, free, vec![], Payment::default()).is_ok());
}

/// Spectral Grasp: the enchanted creature can't attack you or your
/// planeswalkers, nor block your creatures.
#[test]
fn spectral_grasp_stops_attacks_on_you_and_blocks_of_yours() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DACK_FAYDEN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &SPECTRAL_GRASP, P1, &HILL_GIANT)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let dack = bf(&s, P0, &DACK_FAYDEN);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
    let at_dack = GameAction::declare_attackers(
        P1,
        vec![AttackDeclaration {
            attacker: giant,
            target: AttackTarget::Planeswalker(dack),
        }],
    );
    assert!(apply(&s, at_dack.build(), &ApplyFlags::NONE).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .attached(P0, &SPECTRAL_GRASP, P1, &HILL_GIANT)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    let blocks = |c: OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, &c), bears)]);
    assert!(blocks(HILL_GIANT).is_err());
    assert!(blocks(SAVANNAH_LIONS).is_ok());
}

/// On your own creature, Spectral Grasp stops only blocks of your own
/// creatures and attacks on you: it still attacks the opponent.
#[test]
fn spectral_grasp_on_your_own_creature_attacks_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPECTRAL_GRASP, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[bears], P1).is_ok());
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Custodi Soulcaller: melee's +1/+1, and a creature card with mana value 1
/// or less back for the one opponent attacked.
#[test]
fn custodi_soulcaller_returns_a_creature_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUSTODI_SOULCALLER])
        .graveyard(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .build();
    let caller = bf(&s, P0, &CUSTODI_SOULCALLER);
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[caller], P1);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "mana value 2");
    let s = choose_targets(&s, P0, vec![obj(lions)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(pt(&s, caller), (2, 3));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Palace Jailer: you become the monarch; the exiled creature comes back,
/// under its owner's control, the next time an opponent becomes the monarch,
/// though the Jailer has left by then (ruling).
#[test]
fn palace_jailer_holds_a_creature_until_an_opponent_is_crowned() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PALACE_JAILER, LIGHTNING_BOLT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PALACE_JAILER, vec![]);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.monarch, Some(P0));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let jailer = bf(&s, P0, &PALACE_JAILER);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(jailer)]);
    assert!(s.find_in_graveyard(P0, &PALACE_JAILER).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());

    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P1));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Palace Jailer: ruling: an opponent already the monarch as the second
/// ability resolves doesn't return the creature; the next time one becomes
/// the monarch does.
#[test]
fn palace_jailer_waits_for_the_next_coronation() {
    let s = plenty(Scenario::new(), P0)
        .monarch(P1)
        .hand(P0, &[PALACE_JAILER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PALACE_JAILER, vec![]);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    // Whichever of the two resolves first, the creature stays exiled.
    let first = resolve_top(&s);
    let s = resolve_top(&first);
    assert_eq!(s.monarch, Some(P0));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Palace Sentinels, Throne Warden: you become the monarch, and at your end
/// step the monarch's Warden grows.
#[test]
fn palace_sentinels_crown_you_and_throne_warden_grows() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PALACE_SENTINELS])
        .battlefield(P0, &[THRONE_WARDEN])
        .unknown_library(P0, 3)
        .build();
    let warden = bf(&s, P0, &THRONE_WARDEN);
    assert_eq!(plus(&through_end_step(&s), warden), 0, "no monarch");
    let s = resolve_top(&play(&s, P0, &PALACE_SENTINELS, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let s = through_end_step(&s);
    assert_eq!((plus(&s, warden), s.player(P0).hand.len()), (1, 1));
}

/// Protector of the Crown: damage to you is dealt to it, monarch or not
/// (ruling), so no combat damage takes the crown.
#[test]
fn protector_of_the_crown_takes_your_damage() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PROTECTOR_OF_THE_CROWN, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&play(&s, P0, &PROTECTOR_OF_THE_CROWN, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let protector = bf(&s, P0, &PROTECTOR_OF_THE_CROWN);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(protector).unwrap().damage, 3);
}

/// Wings of the Guard: flying and melee.
#[test]
fn wings_of_the_guard_has_melee() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINGS_OF_THE_GUARD])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let wings = bf(&s, P0, &WINGS_OF_THE_GUARD);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[wings], P1));
    assert_eq!(pt(&s, wings), (2, 2));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, wings)]).is_err());
}

/// Ballot Broker: you may vote an additional time; Lieutenants of the Guard:
/// a counter for each strength vote, a Soldier for each numbers vote.
#[test]
fn ballot_broker_votes_again_for_lieutenants_of_the_guard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIEUTENANTS_OF_THE_GUARD])
        .battlefield(P0, &[BALLOT_BROKER])
        .build();
    let s = resolve_top(&play(&s, P0, &LIEUTENANTS_OF_THE_GUARD, vec![]));
    let voted = option(&s, P0, 1);
    let count = |s: &GameState| {
        let soldiers = ObjectFilter::creature().token(true);
        (
            plus(s, bf(s, P0, &LIEUTENANTS_OF_THE_GUARD)),
            s.objects_matching(&soldiers, P0, None).len(),
        )
    };
    let again = option(&option(&voted, P0, 1), P0, 1);
    assert_eq!(count(&option(&again, P1, 0)), (1, 2));
    let once = option(&voted, P0, 0);
    assert_eq!(count(&option(&once, P1, 0)), (1, 1));
}
