//! Behaviour tests for the white Odyssey (ODY) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Aegis of Honor: only the next instant or sorcery, and its whole damage
/// goes to its controller.
#[test]
fn aegis_of_honor_turns_one_burn_spell_back() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AEGIS_OF_HONOR])
        .mana(P0, ManaType::White, 1)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let aegis = s.find_on_battlefield(P0, &AEGIS_OF_HONOR).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, aegis, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 17));
}

/// Balancing Act: both players come down to the lesser number of permanents,
/// then of cards in hand.
#[test]
fn balancing_act_evens_permanents_and_hands() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[ISLAND, WIND_DRAKE])
            .hand(P0, &[BALANCING_ACT, SHOCK])
            .hand(P1, &[ISLAND, OPT, PONDER]),
        P0,
        "{2}{W}{W}",
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let s = resolve_top(&cast(&s, P0, &BALANCING_ACT, vec![], Payment::from_pool()));
    let mut s = choose(&s, P0, vec![bears, giant]);
    while let Some(d) = &s.pending {
        let Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        } = d
        else {
            panic!("{d:?}")
        };
        let pick = if candidates.contains(&opt) {
            vec![opt]
        } else {
            candidates.clone()
        };
        s = choose(&s, *player, pick);
    }
    assert_eq!(
        s.objects_matching(&ObjectFilter::permanent().you_control(), P0, None),
        vec![bears, giant]
    );
    assert_eq!(
        s.objects_matching(&ObjectFilter::permanent().you_control(), P1, None)
            .len(),
        2
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand, vec![opt]);
}

/// Graceful Antelope: the land is a Plains only while the Antelope stays,
/// past the end of the turn.
#[test]
fn graceful_antelope_makes_a_plains_while_it_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[GRACEFUL_ANTELOPE])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P1, &[MURDER])
        .build();
    let antelope = s.find_on_battlefield(P0, &GRACEFUL_ANTELOPE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let is_plains = |s: &GameState| {
        let c = s.characteristics(forest).unwrap();
        (c.has_subtype("Plains"), c.has_subtype("Forest"))
    };
    let s = attack(&to_declare_attackers(&s), P0, &[antelope], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(is_plains(&s), (true, false));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(is_plains(&s), (true, false));
    let s = pool_for(Scenario::new(), P1, "{1}{B}{B}").add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(antelope)],
        Payment::from_pool(),
    ));
    assert_eq!(is_plains(&s), (false, true));
}

/// Karmic Justice sees its own destruction by an opponent's spell; a
/// creature's destruction doesn't count.
#[test]
fn karmic_justice_answers_its_own_destruction() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KARMIC_JUSTICE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[NATURALIZE, MURDER])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let justice = s.find_on_battlefield(P0, &KARMIC_JUSTICE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let black = Payment::from_pool();
    let s = resolve_top(&cast(&s, P1, &MURDER, vec![obj(bears)], black));
    assert!(s.pending.is_none() && s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P1,
        &NATURALIZE,
        vec![obj(justice)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Delaying Shield: damage becomes counters; at upkeep each counter costs
/// {1}{W} or 1 life.
#[test]
fn delaying_shield_puts_damage_off() {
    let s = Scenario::new()
        .battlefield(P0, &[DELAYING_SHIELD, PLAINS, PLAINS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shield = s.find_on_battlefield(P0, &DELAYING_SHIELD).unwrap();
    let delay = CounterKind::Named("delay".into());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(shield).unwrap().counter(&delay), 2);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let lands: Vec<_> = s.objects_matching(
        &ObjectFilter::permanent().with_type(CardType::Land),
        P0,
        None,
    );
    assert_eq!(s.object(shield).unwrap().counter(&delay), 0);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 19);
}

/// Spiritualize: the creature chosen as it's cast, whatever it damages.
#[test]
fn spiritualize_gains_life_for_the_targets_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SPIRITUALIZE])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRITUALIZE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 15));
}

/// Tattoo Ward keeps itself on; another Aura falls off.
#[test]
fn tattoo_ward_stays_on_but_other_auras_go() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TATTOO_WARD, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &TATTOO_WARD).is_some());
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert_eq!(s.power(bears), Some(3));
}

/// Wayward Angel with seven cards in the graveyard is black only, bigger,
/// and eats a creature each upkeep.
#[test]
fn wayward_angel_turns_at_threshold() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WAYWARD_ANGEL])
        .graveyard(P0, &[FOREST; 7])
        .unknown_library(P0, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &WAYWARD_ANGEL).unwrap();
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(7), Some(7)));
    assert!(s.has_keyword(angel, Keyword::Trample) && s.has_keyword(angel, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &WAYWARD_ANGEL).is_some());
}

/// Earnest Fellowship: a creature has protection from its own colors, and
/// from nothing when it has none.
#[test]
fn earnest_fellowship_protects_from_their_own_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[EARNEST_FELLOWSHIP])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, ORNITHOPTER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = |card: &OracleId| {
        let id = s.find_on_battlefield(P1, card).unwrap();
        try_cast(&s, P0, &SHOCK, vec![obj(id)], Payment::from_pool()).is_ok()
    };
    assert!(!shock(&HILL_GIANT));
    assert!(shock(&GRIZZLY_BEARS));
    assert!(shock(&ORNITHOPTER));
}

/// Embolden: the four prevented are divided as it's cast.
#[test]
fn embolden_divides_its_prevention() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[EMBOLDEN, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let you = Target::Player(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMBOLDEN,
        vec![obj(bears), obj(bears), obj(bears), you],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![you], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Pilgrim of Justice: a red spell on the stack is a red source, and what it
/// would damage doesn't matter.
#[test]
fn pilgrim_of_justice_stops_a_red_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[PILGRIM_OF_JUSTICE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let pilgrim = s.find_on_battlefield(P0, &PILGRIM_OF_JUSTICE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let shock = spell_at(&s, 0);
    let i = ability_index(&s, pilgrim, "red source");
    let s = resolve_top(&activate(&s, P0, pilgrim, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&choose(&s, P0, vec![shock]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Testament of Faith: an X/X Wall with defender, still an enchantment.
#[test]
fn testament_of_faith_becomes_an_x_x_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[TESTAMENT_OF_FAITH])
        .mana(P0, ManaType::White, 3)
        .build();
    let wall = s.find_on_battlefield(P0, &TESTAMENT_OF_FAITH).unwrap();
    let s = activate_x(&s, P0, wall, 0, vec![], Payment::from_pool(), 3).unwrap();
    let s = resolve_top(&s);
    let c = s.characteristics(wall).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_type(CardType::Enchantment));
    assert!(c.has_subtype("Wall") && s.has_keyword(wall, Keyword::Defender));
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(3), Some(3)));
}

/// Life Burst counts every graveyard, not itself.
#[test]
fn life_burst_counts_all_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[LIFE_BURST])
        .graveyard(P0, &[LIFE_BURST])
        .graveyard(P1, &[LIFE_BURST])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFE_BURST,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 32);
}

/// Nomad Decoy's second ability: only at threshold, and two different
/// creatures.
#[test]
fn nomad_decoy_taps_two_at_threshold() {
    let at = |cards: usize| {
        Scenario::new()
            .battlefield(P0, &[NOMAD_DECOY])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .graveyard(P0, &vec![FOREST; cards])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let go = |s: &GameState, same: bool| {
        let decoy = s.find_on_battlefield(P0, &NOMAD_DECOY).unwrap();
        let a = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let i = ability_index(s, decoy, "two target creatures");
        let targets = vec![obj(a), obj(if same { a } else { b })];
        activate(s, P0, decoy, i, targets, Payment::from_pool())
    };
    assert!(go(&at(6), false).is_err());
    assert!(go(&at(7), true).is_err());
    let s = resolve_top(&go(&at(7), false).unwrap());
    let tapped = ObjectFilter::creature().tapped(true).opponent_controls();
    assert_eq!(s.objects_matching(&tapped, P0, None).len(), 2);
}
