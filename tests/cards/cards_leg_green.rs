//! Behaviour tests for the green Legends (LEG) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Whether P0's Bears can attack P1 (and P1's planeswalker) after P1's last
/// turn, in which P1 did `act_on` it.
fn after_p1s_turn(hand: &[OracleId], act_on: impl Fn(&GameState) -> GameState) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(P0, &[ARBORIA, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .hand(P1, hand)
        .mana(P1, ManaType::Red, 1)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-nope"), "Nope", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::spell())],
                Effect::counter(0),
            ),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act_on(&s);
    advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Arboria: a player who neither cast a spell nor put a nontoken permanent
/// onto the battlefield during their last turn can't be attacked; their
/// planeswalkers can.
#[test]
fn arboria_protects_the_idle() {
    let attacks = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        try_declare_attack(s, P0, &[bears], P1).is_ok()
    };
    let idle = after_p1s_turn(&[], |s| s.clone());
    assert!(!attacks(&idle));
    let bears = idle.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let jace = idle.find_on_battlefield(P1, &JACE_BELEREN).unwrap();
    let at_jace = vec![AttackDeclaration {
        attacker: bears,
        target: AttackTarget::Planeswalker(jace),
    }];
    act(&idle, GameAction::declare_attackers(P0, at_jace).build());
    let cast_one = after_p1s_turn(&[SHOCK], |s| {
        resolve_top(&cast(
            s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ))
    });
    assert!(attacks(&cast_one));
    let land = after_p1s_turn(&[FOREST], |s| play_land(s, P1, &FOREST));
    assert!(attacks(&land));
    let discarded = after_p1s_turn(&[FOREST], |s| s.clone());
    assert!(!attacks(&discarded));
}

/// Wood Elemental: its power and toughness are the number of untapped
/// Forests sacrificed as it entered, fixed from then on.
#[test]
fn wood_elemental_is_as_big_as_the_forests_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[WOOD_ELEMENTAL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .battlefield_tapped(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WOOD_ELEMENTAL, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 3);
    let s = choose(&s, P0, candidates[..2].to_vec());
    let id = s.find_on_battlefield(P0, &WOOD_ELEMENTAL).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Arboria's rulings: a spell that was countered was still cast, and a
/// permanent that left again was still put onto the battlefield; a token
/// isn't put there by a player.
#[test]
fn arboria_counts_actions_not_results() {
    let attacks = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        try_declare_attack(s, P0, &[bears], P1).is_ok()
    };
    let countered = after_p1s_turn(&[SHOCK], |s| {
        let to = vec![Target::Player(P0)];
        let s = cast(s, P1, &SHOCK, to, Payment::from_pool());
        let shock = vec![Target::Object(spell_at(&s, 0))];
        let s = act(&s, GameAction::pass(P1));
        let nope = s.find_in_hand_named(P0, "Nope").unwrap();
        let s = resolve_stack(&cast_from(&s, P0, nope, shock, Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, 20);
        s
    });
    assert!(attacks(&countered));
    // Evolving Wilds, sacrificed the turn it came; nothing else happened.
    let gone = after_p1s_turn(&[EVOLVING_WILDS], |s| {
        let s = play_land(s, P1, &EVOLVING_WILDS);
        let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
        let i = ability_index(&s, wilds, "Search");
        let s = activate(&s, P1, wilds, i, vec![], Payment::default()).unwrap();
        assert!(s.find_on_battlefield(P1, &EVOLVING_WILDS).is_none());
        s
    });
    assert!(attacks(&gone));
}

#[test]
fn eureka_goes_round_until_everyone_declines() {
    let s = Scenario::new()
        .hand(P0, &[EUREKA, CRAW_WURM])
        .hand(P1, &[HILL_GIANT, FOREST, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &EUREKA, vec![], Payment::from_pool()));
    let put =
        |s: &GameState, p, card: &OracleId| choose(s, p, vec![s.find_in_hand(p, card).unwrap()]);
    // P0 declines first, and is asked again as P1 put something.
    let s = choose(&s, P0, vec![]);
    let s = put(&s, P1, &HILL_GIANT);
    let s = put(&s, P0, &CRAW_WURM);
    let s = put(&s, P1, &FOREST);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn cocoon_hatches_when_its_counters_run_out() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &COCOON, P0, &GRIZZLY_BEARS)
            .counters(P0, &COCOON, CounterKind::Named("pupa".into()), 1),
        P0,
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &COCOON).is_some());
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &COCOON).is_none());
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// The caster chooses the card; the creature's owner gets it.
#[test]
fn reincarnation_brings_back_a_creature_for_the_owner() {
    let s = Scenario::new()
        .hand(P0, &[REINCARNATION, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let green = Payment {
        pool: Some(vec![0, 1, 2]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &REINCARNATION, bears.clone(), green));
    let s = resolve_stack(&cast(&s, P0, &MURDER, bears, Payment::from_pool()));
    let s = choose(&s, P0, vec![s.find_in_graveyard(P1, &HILL_GIANT).unwrap()]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn typhoon_counts_each_opponents_islands() {
    let s = Scenario::new()
        .hand(P0, &[TYPHOON])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND, STEAM_VENTS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TYPHOON, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Only creatures that Wall blocked this turn; as many come back from the
/// attacking player's graveyard.
#[test]
fn glyph_of_reincarnation_trades_what_the_wall_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, HILL_GIANT])
        .graveyard(P0, &[CRAW_WURM])
        .hand(P1, &[GLYPH_OF_REINCARNATION])
        .battlefield(P1, &[WALL_OF_AIR, FOREST])
        .build();
    let (angel, giant) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P0, &HILL_GIANT));
    let wall = bf(&s, P1, &WALL_OF_AIR);
    let forest = bf(&s, P1, &FOREST);
    let s = to_declare_blockers(&attack(&s, P0, &[angel, giant], P1));
    let s = block(&s, P1, wall, angel);
    let target = vec![Target::Object(wall)];
    let early = act(&s, GameAction::pass(P0));
    let pay = Payment::tap(&[forest]);
    assert!(
        try_cast(
            &early,
            P1,
            &GLYPH_OF_REINCARNATION,
            target.clone(),
            pay.clone()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &GLYPH_OF_REINCARNATION, target, pay));
    let s = choose(&s, P1, vec![s.find_in_graveyard(P0, &CRAW_WURM).unwrap()]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.object(giant).is_some());
}

#[test]
fn giant_turtle_rests_every_other_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GIANT_TURTLE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let turtle = bf(&s, P0, &GIANT_TURTLE);
    let mut s = attack(&s, P0, &[turtle], P1);
    for (turn, able) in [(3, false), (5, true)] {
        s = advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert_eq!(try_declare_attack(&s, P0, &[turtle], P1).is_ok(), able);
    }
}

#[test]
fn willow_satyr_takes_a_legend_while_it_stays_tapped() {
    let s = Scenario::new()
        .hand(P0, &[TWIDDLE])
        .battlefield(P0, &[WILLOW_SATYR])
        .battlefield(P1, &[JEDIT_OJANEN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let satyr = bf(&s, P0, &WILLOW_SATYR);
    let jedit = bf(&s, P1, &JEDIT_OJANEN);
    let i = ability_index(&s, satyr, "Gain control");
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    assert!(activate(&s, P0, satyr, i, bears, Payment::default()).is_err());
    let s = use_ability(
        &s,
        P0,
        &WILLOW_SATYR,
        "Gain control",
        vec![Target::Object(jedit)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(jedit).unwrap().controller, P0);
    let twiddle = cast(
        &s,
        P0,
        &TWIDDLE,
        vec![Target::Object(satyr)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&twiddle);
    // Yes, untap it.
    for _ in 0..2 {
        s = option(&s, P0, 1);
    }
    assert!(!s.object(satyr).unwrap().tapped);
    assert_eq!(s.object(jedit).unwrap().controller, P1);
}

/// Master of the Hunt: the Wolves of the Hunt band with each other, any
/// number of them, and with no other creature; it can be used more than
/// once a turn (its ruling).
#[test]
fn master_of_the_hunts_wolves_band_together() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_THE_HUNT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 12)
        .build();
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&use_ability(&s, P0, &MASTER_OF_THE_HUNT, "Wolf", vec![]).unwrap());
    }
    let wolves: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Wolves of the Hunt")
        .map(|o| o.id)
        .collect();
    assert_eq!(wolves.len(), 3);
    let wolf = s.characteristics(wolves[0]).unwrap();
    assert_eq!((wolf.power, wolf.toughness), (Some(1), Some(1)));
    assert_eq!(wolf.colors, [Color::Green]);
    assert_eq!(wolf.subtypes, ["Wolf"]);
    // Next turn, when they can attack.
    let haste = CardDefinition::enchantment(OracleId::new("test-haste"), "Haste", "{0}")
        .with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Haste));
    let s = Scenario::new().permanent(P0, haste).add_to(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let all = [wolves[0], wolves[1], wolves[2], bears];
    let ok = |band: &[ObjectId]| try_attack_banding(&s, P0, &all, &[band], P1).is_ok();
    assert!(ok(&wolves));
    assert!(!ok(&[wolves[0], bears]));
}

/// Shelkin Brownie's ruling: it removes "bands with other", not banding.
#[test]
fn shelkin_brownie_takes_only_bands_with_other() {
    let s = Scenario::new()
        .battlefield(P0, &[SHELKIN_BROWNIE, TIMBER_WOLVES])
        .battlefield(P1, &[TORSTEN_VON_URSUS, ADVENTURERS_GUILDHOUSE])
        .build();
    let on = |card: OracleId, player| {
        let id = bf(&s, player, &card);
        let at = vec![Target::Object(id)];
        let s = resolve_top(&use_ability(&s, P0, &SHELKIN_BROWNIE, "loses", at).unwrap());
        let c = s.characteristics(id).unwrap();
        let other = c
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::BandsWithOther(_)));
        (other, s.has_keyword(id, Keyword::Banding))
    };
    assert_eq!(on(TORSTEN_VON_URSUS, P1), (false, false));
    assert_eq!(on(TIMBER_WOLVES, P0), (false, true));
}
