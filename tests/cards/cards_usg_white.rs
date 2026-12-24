//! Urza's Saga (USG): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't on the battlefield"))
}

/// An opponent's black and red creature spell gives Opal Titan protection
/// from both colors, for good, and it's an enchantment no longer.
#[test]
fn opal_titan_has_protection_from_each_of_the_spells_colors() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAKDOS_CACKLER])
        .battlefield(P1, &[OPAL_TITAN])
        .build();
    let titan = on(&s, P1, &OPAL_TITAN);
    let s = cast(&s, P0, &RAKDOS_CACKLER, vec![], Payment::from_pool());
    // Its ability resolves before the spell.
    let s = resolve_top(&s);
    let now = s.characteristics(titan).unwrap();
    assert_eq!(now.types, [CardType::Creature]);
    assert_eq!((s.power(titan), s.toughness(titan)), (Some(4), Some(4)));
    let protections = now
        .abilities
        .iter()
        .filter(|a| matches!(a, Ability::ProtectionFrom(_)))
        .count();
    assert_eq!(protections, 2);
}

/// It becomes an enchantment again for {0}, with no creature type left, and
/// may wake again.
#[test]
fn opal_acrolith_wakes_and_sleeps() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[OPAL_ACROLITH])
        .build();
    let id = on(&s, P1, &OPAL_ACROLITH);
    let wake = |s: &GameState| resolve_stack(&cast(s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = wake(&s);
    assert!(s.is_creature(id));
    let s = act(&s, GameAction::pass(P0));
    let sleep = ability_index(&s, id, "{0}");
    let s = resolve_top(&activate(&s, P1, id, sleep, vec![], Payment::default()).unwrap());
    let now = s.characteristics(id).unwrap();
    assert_eq!(now.types, [CardType::Enchantment]);
    assert!(!now.has_subtype("Soldier"));
    assert!(wake(&s).is_creature(id));
}

/// As many different targets as there were verse counters, sharing that much
/// damage to prevent.
#[test]
fn serras_hymn_divides_what_it_prevents() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SERRAS_HYMN, BEAR_CUB])
        .counters(P0, &SERRAS_HYMN, CounterKind::Named("verse".into()), 3)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let hymn = on(&s, P0, &SERRAS_HYMN);
    let targets = vec![
        Target::Object(bear),
        Target::Object(bear),
        Target::Player(P0),
    ];
    let index = ability_index(&s, hymn, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, hymn, index, targets, Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

/// An enchantment without abilities until a player casts a creature spell.
#[test]
fn soul_sculptor_lasts_until_a_creature_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SOUL_SCULPTOR])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let sculptor = on(&s, P0, &SOUL_SCULPTOR);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sculptor,
            0,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let still = |s: &GameState| {
        let c = s.characteristics(angel).unwrap();
        c.types == [CardType::Enchantment] && c.abilities.is_empty() && c.subtypes.is_empty()
    };
    assert!(still(&s));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(still(&s));
    let s = cast(
        &resolve_top(&s),
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    );
    assert!(s.is_creature(angel) && s.has_keyword(angel, Keyword::Flying));
}

/// The nontoken creature's name is found; a token's death does nothing.
#[test]
fn remembrance_finds_the_same_name() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[REMEMBRANCE, BEAR_CUB])
        .library(P0, &[FOREST, BEAR_CUB, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let twin = s.player(P0).library[1];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![twin]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// The next damage from the chosen red spell is prevented, not another
/// one's.
#[test]
fn rune_of_protection_red_stops_one_red_source() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[RUNE_OF_PROTECTION_RED])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let rune = on(&s, P0, &RUNE_OF_PROTECTION_RED);
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&s);
    let spell = s.stack[0].source_object();
    let s = resolve_top(&activate(&s, P0, rune, 0, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![spell])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(resolve_top(&bolt(&s)).player(P0).life, 17);
}

/// The tokens are gone at the next cleanup step.
#[test]
fn waylay_exiles_its_knights_at_cleanup() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WAYLAY])
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WAYLAY, vec![], Payment::from_pool()));
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    let s = advance_until(&s, |s| s.permanents_controlled_by(P0).is_empty());
    assert_eq!(s.turn.active_player, P0);
}

/// Which of the two is chosen as it resolves.
#[test]
fn catastrophe_destroys_lands_or_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .hand(P0, &[CATASTROPHE])
        .build();
    let s = resolve_top(&cast(&s, P0, &CATASTROPHE, vec![], Payment::from_pool()));
    for (choice, left) in [(0, &BEAR_CUB), (1, &FOREST)] {
        let s = option(&s, P0, choice);
        assert_eq!(s.battlefield.len(), 1);
        assert!(s.find_on_battlefield(P1, left).is_some());
    }
}
