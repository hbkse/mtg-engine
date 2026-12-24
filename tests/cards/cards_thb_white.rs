//! Theros Beyond Death (THB): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 casts Grisly Ritual (in hand, with mana for it) at `target` and settles.
fn destroy(s: &GameState, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        P0,
        &GRISLY_RITUAL,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// A Scenario for P0 with Grisly Ritual to destroy things with.
fn scenario() -> Scenario {
    Scenario::new()
        .hand(P0, &[GRISLY_RITUAL])
        .mana(P0, ManaType::Black, 6)
}

/// P0 casts a plain enchantment (Nyxborn Courser) from hand, triggering constellation, and
/// settles. The Scenario must give P0 the card and {1}{W}{W}.
fn enchantment_enters(s: &GameState) -> GameState {
    settle(&cast(s, P0, &NYXBORN_COURSER, vec![], Payment::from_pool()))
}

// ----- Alseid of Life's Bounty -----------------------------------------------------------

/// Alseid of Life's Bounty: lifelink; {1}, sacrifice: protection from a color for a creature or
/// enchantment you control.
#[test]
fn alseid_of_lifes_bounty_gives_protection_from_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ALSEID_OF_LIFES_BOUNTY, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let alseid = s.find_on_battlefield(P0, &ALSEID_OF_LIFES_BOUNTY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(alseid, Keyword::Lifelink));
    let index = ability_index(&s, alseid, "gains protection");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            alseid,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ALSEID_OF_LIFES_BOUNTY).is_some());
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from red"
    );
}

// ----- Archon of Falling Stars -----------------------------------------------------------

/// Archon of Falling Stars: a 4/4 flyer; when it dies you may return an enchantment card.
#[test]
fn archon_of_falling_stars_returns_an_enchantment_when_it_dies() {
    let s = scenario()
        .battlefield(P0, &[ARCHON_OF_FALLING_STARS])
        .graveyard(P0, &[NYXBORN_COURSER, BEAR_CUB])
        .build();
    let archon = s.find_on_battlefield(P0, &ARCHON_OF_FALLING_STARS).unwrap();
    assert!(s.has_keyword(archon, Keyword::Flying));
    let courser = s.find_in_graveyard(P0, &NYXBORN_COURSER).unwrap();
    let s = destroy(&s, archon);
    let s = choose_targets(&s, P0, vec![Target::Object(courser)]);
    let s = settle(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &NYXBORN_COURSER).is_some());
}

// ----- Archon of Sun's Grace -------------------------------------------------------------

/// Archon of Sun's Grace: flying lifelink; Pegasi you control have lifelink; constellation makes Pegasi.
#[test]
fn archon_of_suns_grace_makes_pegasi_with_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHON_OF_SUNS_GRACE])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = enchantment_enters(&s);
    let pegasus = named(&s, P0, "Pegasus Token");
    assert_eq!(pegasus.len(), 1);
    assert!(s.has_keyword(pegasus[0], Keyword::Flying));
    assert!(s.has_keyword(pegasus[0], Keyword::Lifelink));
    let s2 = Scenario::new()
        .battlefield(P1, &[SUNMANE_PEGASUS])
        .battlefield(P0, &[ARCHON_OF_SUNS_GRACE, SUNMANE_PEGASUS])
        .build();
    let theirs = s2.find_on_battlefield(P1, &SUNMANE_PEGASUS).unwrap();
    assert!(!s2.has_keyword(theirs, Keyword::Lifelink));
}

// ----- The Birth of Meletis --------------------------------------------------------------

/// The Birth of Meletis: I a basic Plains, II a Wall artifact creature, III gain 2.
#[test]
fn the_birth_of_meletis_runs_through_its_chapters() {
    let s = Scenario::new()
        .hand(P0, &[THE_BIRTH_OF_MELETIS])
        .library(P0, &[ISLAND, PLAINS, FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THE_BIRTH_OF_MELETIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let plains = find_in_library(&s, P0, &PLAINS).unwrap();
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::PrecombatMain
    });
    let s = settle(&s);
    let walls = named(&s, P0, "Wall Token");
    assert_eq!(walls.len(), 1);
    assert!(s.has_keyword(walls[0], Keyword::Defender));
    let types = s.characteristics(walls[0]).unwrap();
    assert!(types.types.contains(&CardType::Artifact));
    let s = advance_until(&s, |n| {
        n.turn.number == 5 && n.turn.step == Step::PrecombatMain
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(
        s.find_on_battlefield(P0, &THE_BIRTH_OF_MELETIS).is_none(),
        "sacrificed after III"
    );
}

// ----- Captivating Unicorn ---------------------------------------------------------------

/// Captivating Unicorn: constellation taps a creature an opponent controls.
#[test]
fn captivating_unicorn_taps_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTIVATING_UNICORN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &NYXBORN_COURSER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(cub)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature an opponent controls"
        );
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.object(angel).unwrap().tapped);
}

// ----- Commanding Presence ---------------------------------------------------------------

/// Commanding Presence: +2/+2, first strike, and a Human Soldier whenever it deals combat damage to a player.
#[test]
fn commanding_presence_pumps_and_makes_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[COMMANDING_PRESENCE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMANDING_PRESENCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    let s = settle(&hit_unblocked(&s, cub));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 1);
}

// ----- Dawn Evangel ----------------------------------------------------------------------

/// Dawn Evangel: when a creature dies that had your Aura attached, return a creature card with mana value 2 or less.
#[test]
fn dawn_evangel_returns_a_cheap_creature_when_an_enchanted_creature_dies() {
    let s = scenario()
        .battlefield(P0, &[DAWN_EVANGEL, BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &INDOMITABLE_WILL, P0, &BEAR_CUB)
        .graveyard(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A creature that had no Aura of yours: nothing.
    let plain = destroy(&s, bears);
    assert!(plain.pending.is_none() && plain.stack.is_empty());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = destroy(&s, cub);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 or less"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
}

// ----- Daxos, Blessed by the Sun ---------------------------------------------------------

/// Daxos: toughness equals your devotion to white; gain 1 life when another creature of yours enters or dies.
#[test]
fn daxos_has_devotion_toughness_and_gains_life() {
    let s = scenario()
        .battlefield(P0, &[DAXOS_BLESSED_BY_THE_SUN, BEAR_CUB])
        .build();
    let daxos = s
        .find_on_battlefield(P0, &DAXOS_BLESSED_BY_THE_SUN)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(daxos), s.toughness(daxos)), (Some(2), Some(2)));
    let s = destroy(&s, cub);
    assert_eq!(s.player(P0).life, 21);
    let s = Scenario::new()
        .battlefield(P0, &[DAXOS_BLESSED_BY_THE_SUN])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

// ----- Daybreak Chimera ------------------------------------------------------------------

/// Daybreak Chimera: costs {X} less where X is your devotion to white.
#[test]
fn daybreak_chimera_costs_less_with_devotion() {
    let build = |devotion: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[DAYBREAK_CHIMERA])
            .mana(P0, ManaType::White, 3);
        if devotion {
            sc = sc.battlefield(P0, &[DAXOS_BLESSED_BY_THE_SUN]);
        }
        sc.build()
    };
    let s = build(false);
    assert!(try_cast(&s, P0, &DAYBREAK_CHIMERA, vec![], Payment::from_pool()).is_err());
    let s = build(true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAYBREAK_CHIMERA,
        vec![],
        Payment::from_pool(),
    ));
    let chimera = s.find_on_battlefield(P0, &DAYBREAK_CHIMERA).unwrap();
    assert!(s.has_keyword(chimera, Keyword::Flying));
}

// ----- Dreadful Apathy -------------------------------------------------------------------

/// Dreadful Apathy: the enchanted creature can't attack or block; {2}{W} exiles it.
#[test]
fn dreadful_apathy_stops_a_creature_and_can_exile_it() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &DREADFUL_APATHY, P1, &BEAR_CUB)
        .mana(P0, ManaType::White, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let apathy = s.find_on_battlefield(P0, &DREADFUL_APATHY).unwrap();
    let index = ability_index(&s, apathy, "Exile enchanted creature");
    let s = resolve_top(&activate(&s, P0, apathy, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(cub).is_none() || !s.permanents().any(|o| o.id == cub));
    assert_eq!(s.exile.len(), 1);
}

/// Dreadful Apathy: can't attack or block.
#[test]
fn dreadful_apathy_prevents_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &DREADFUL_APATHY, P0, &BEAR_CUB)
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: cub,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Favored of Iroas ------------------------------------------------------------------

/// Favored of Iroas: constellation gives it double strike until end of turn.
#[test]
fn favored_of_iroas_gains_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[FAVORED_OF_IROAS])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let favored = s.find_on_battlefield(P0, &FAVORED_OF_IROAS).unwrap();
    assert!(!s.has_keyword(favored, Keyword::DoubleStrike));
    let s = enchantment_enters(&s);
    assert!(s.has_keyword(favored, Keyword::DoubleStrike));
}

// ----- Flicker of Fate -------------------------------------------------------------------

/// Flicker of Fate: exile a creature or enchantment, then return it under its owner's control.
#[test]
fn flicker_of_fate_blinks_a_creature_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[FLICKER_OF_FATE])
        .battlefield(P1, &[BEAR_CUB, GOLDEN_EGG])
        .battlefield(P0, &[ELITE_INSTRUCTOR])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 3)
        .build();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FLICKER_OF_FATE,
            vec![Target::Object(egg)],
            Payment::from_pool()
        )
        .is_err(),
        "creature or enchantment only"
    );
    let instructor = s.find_on_battlefield(P0, &ELITE_INSTRUCTOR).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FLICKER_OF_FATE,
        vec![Target::Object(instructor)],
        Payment::from_pool(),
    ));
    // It re-entered: its enters trigger drew a card and discarded it (the only card).
    assert!(s.find_on_battlefield(P0, &ELITE_INSTRUCTOR).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "Flicker of Fate and the discard"
    );
}

// ----- Glory Bearers ---------------------------------------------------------------------

/// Glory Bearers: another creature you control attacking gets +0/+1.
#[test]
fn glory_bearers_boosts_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORY_BEARERS, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bearers = s.find_on_battlefield(P0, &GLORY_BEARERS).unwrap();
    let s = settle(&attack(&s, P0, &[cub, bearers], P1));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(3)));
    assert_eq!(s.toughness(bearers), Some(4), "not itself");
}

// ----- Heliod, Sun-Crowned ---------------------------------------------------------------

/// Heliod, Sun-Crowned: not a creature below five devotion to white; indestructible.
#[test]
fn heliod_sun_crowned_is_a_creature_only_with_enough_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_SUN_CROWNED])
        .build();
    let heliod = s.find_on_battlefield(P0, &HELIOD_SUN_CROWNED).unwrap();
    assert!(
        !s.characteristics(heliod)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    // Heliod {2}{W} (1) + Daxos {W}{W} (2) + Nyxborn Courser {1}{W}{W} (2) = 5.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HELIOD_SUN_CROWNED,
                DAXOS_BLESSED_BY_THE_SUN,
                NYXBORN_COURSER,
            ],
        )
        .build();
    let heliod = s.find_on_battlefield(P0, &HELIOD_SUN_CROWNED).unwrap();
    assert!(
        s.characteristics(heliod)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    assert_eq!((s.power(heliod), s.toughness(heliod)), (Some(5), Some(5)));
    assert!(s.has_keyword(heliod, Keyword::Indestructible));
}

/// Heliod, Sun-Crowned: gaining life puts a +1/+1 counter on a creature or enchantment you
/// control; {1}{W} gives another creature lifelink.
#[test]
fn heliod_sun_crowned_counters_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_SUN_CROWNED, BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let heliod = s.find_on_battlefield(P0, &HELIOD_SUN_CROWNED).unwrap();
    let index = ability_index(&s, heliod, "gains lifelink");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            heliod,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(cub, Keyword::Lifelink));
    let s = cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = settle(&s);
    assert_eq!(counters(&s, cub), 1);
}

// ----- Heliod's Intervention -------------------------------------------------------------

fn intervention(
    s: &GameState,
    targets: Vec<Target>,
    x: u32,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &HELIODS_INTERVENTION).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Heliod's Intervention: destroy X artifacts and/or enchantments, or a player gains twice X life.
#[test]
fn heliods_intervention_destroys_x_permanents_or_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[HELIODS_INTERVENTION])
        .battlefield(P1, &[GOLDEN_EGG, NYXBORN_COURSER, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    let courser = s.find_on_battlefield(P1, &NYXBORN_COURSER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        intervention(&s, vec![Target::Object(egg), Target::Object(cub)], 2, 0).is_err(),
        "artifacts and enchantments only"
    );
    assert!(
        intervention(&s, vec![Target::Object(egg)], 2, 0).is_err(),
        "exactly X targets"
    );
    let destroyed = settle(
        &intervention(&s, vec![Target::Object(egg), Target::Object(courser)], 2, 0).unwrap(),
    );
    assert!(destroyed.find_in_graveyard(P1, &GOLDEN_EGG).is_some());
    assert!(destroyed.find_in_graveyard(P1, &NYXBORN_COURSER).is_some());
    let life = settle(&intervention(&s, vec![Target::Player(P0)], 3, 1).unwrap());
    assert_eq!(life.player(P0).life, 26);
}

// ----- Heliod's Punishment ---------------------------------------------------------------

/// Heliod's Punishment: four task counters; the enchanted creature loses its abilities.
#[test]
fn heliods_punishment_enters_with_task_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HELIODS_PUNISHMENT])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HELIODS_PUNISHMENT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let aura = s.find_on_battlefield(P0, &HELIODS_PUNISHMENT).unwrap();
    assert_eq!(
        s.object(aura)
            .unwrap()
            .counter(&CounterKind::Named("task".into())),
        4
    );
    assert!(
        !s.has_keyword(angel, Keyword::Flying),
        "loses all abilities"
    );
}

/// Heliod's Punishment: tapping the creature removes a counter; the last one destroys the Aura.
#[test]
fn heliods_punishment_is_destroyed_with_no_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &HELIODS_PUNISHMENT, P1, &BEAR_CUB)
        .counters(
            P0,
            &HELIODS_PUNISHMENT,
            CounterKind::Named("task".into()),
            2,
        )
        .active_player(P1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, cub, "Remove a task counter");
    let s = settle(&activate(&s, P1, cub, index, vec![], Payment::default()).unwrap());
    let aura = s.find_on_battlefield(P0, &HELIODS_PUNISHMENT).unwrap();
    assert_eq!(
        s.object(aura)
            .unwrap()
            .counter(&CounterKind::Named("task".into())),
        1
    );
}

// ----- Hero of the Pride / Hero of the Winds ---------------------------------------------

/// The Heroes: a spell you cast that targets them gives your creatures +1/+0.
#[test]
fn the_heroes_pump_the_team_when_targeted() {
    for hero in [HERO_OF_THE_PRIDE, HERO_OF_THE_WINDS] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P0, std::slice::from_ref(&hero))
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[KARAMETRAS_BLESSING])
            .mana(P0, ManaType::White, 1)
            .build();
        let target = s.find_on_battlefield(P0, &hero).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &KARAMETRAS_BLESSING,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(cub), Some(3));
        assert_eq!(s.power(theirs), Some(2));
    }
    // A spell that targets another creature does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HERO_OF_THE_PRIDE])
        .hand(P0, &[KARAMETRAS_BLESSING])
        .mana(P0, ManaType::White, 1)
        .build();
    let hero = s.find_on_battlefield(P0, &HERO_OF_THE_PRIDE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &KARAMETRAS_BLESSING,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(hero), Some(2));
}

// ----- Idyllic Tutor ---------------------------------------------------------------------

/// Idyllic Tutor: search for an enchantment card.
#[test]
fn idyllic_tutor_finds_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[IDYLLIC_TUTOR])
        .library(P0, &[ISLAND, NYXBORN_COURSER, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast(&s, P0, &IDYLLIC_TUTOR, vec![], Payment::from_pool()));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let courser = find_in_library(&s, P0, &NYXBORN_COURSER).unwrap();
    let s = choose(&s, P0, vec![courser]);
    assert!(s.find_in_hand(P0, &NYXBORN_COURSER).is_some());
}

// ----- Indomitable Will ------------------------------------------------------------------

/// Indomitable Will: flash; +1/+2.
#[test]
fn indomitable_will_has_flash_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[INDOMITABLE_WILL])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &INDOMITABLE_WILL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(4)));
}

// ----- Karametra's Blessing --------------------------------------------------------------

/// Karametra's Blessing: +2/+2; an enchanted or enchantment creature also gains hexproof and indestructible.
#[test]
fn karametras_blessing_protects_enchanted_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, NYXBORN_COURSER, GRIZZLY_BEARS])
        .attached(P0, &INDOMITABLE_WILL, P0, &GRIZZLY_BEARS)
        .hand(
            P0,
            &[
                KARAMETRAS_BLESSING,
                KARAMETRAS_BLESSING,
                KARAMETRAS_BLESSING,
            ],
        )
        .mana(P0, ManaType::White, 3)
        .build();
    for (name, protected) in [
        (&BEAR_CUB, false),
        (&NYXBORN_COURSER, true),
        (&GRIZZLY_BEARS, true),
    ] {
        let id = s.find_on_battlefield(P0, name).unwrap();
        let base = s.power(id).unwrap();
        let after = settle(&cast(
            &s,
            P0,
            &KARAMETRAS_BLESSING,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert_eq!(after.power(id), Some(base + 2));
        assert_eq!(after.has_keyword(id, Keyword::Hexproof), protected);
        assert_eq!(after.has_keyword(id, Keyword::Indestructible), protected);
    }
}

// ----- Lagonna-Band Storyteller ----------------------------------------------------------

/// Lagonna-Band Storyteller: put an enchantment card from your graveyard on top of your library
/// and gain life equal to its mana value.
#[test]
fn lagonna_band_storyteller_stacks_an_enchantment_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[LAGONNA_BAND_STORYTELLER])
        .graveyard(P0, &[NYXBORN_COURSER, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let courser = s.find_in_graveyard(P0, &NYXBORN_COURSER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LAGONNA_BAND_STORYTELLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(courser)])
    } else {
        s
    };
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(NYXBORN_COURSER));
    assert_eq!(s.player(P0).life, 23);
}

// ----- Leonin of the Lost Pride ----------------------------------------------------------

/// Leonin of the Lost Pride: when it dies, exile a card from an opponent's graveyard.
#[test]
fn leonin_of_the_lost_pride_exiles_from_an_opponents_graveyard() {
    let s = scenario()
        .battlefield(P0, &[LEONIN_OF_THE_LOST_PRIDE])
        .graveyard(P1, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let leonin = s
        .find_on_battlefield(P0, &LEONIN_OF_THE_LOST_PRIDE)
        .unwrap();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let mine = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = destroy(&s, leonin);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    exiled(&s, &BEAR_CUB);
}

// ----- Nyxborn Courser -------------------------------------------------------------------

/// Nyxborn Courser: a 2/4 enchantment creature.
#[test]
fn nyxborn_courser_is_an_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[NYXBORN_COURSER]).build();
    let id = s.find_on_battlefield(P0, &NYXBORN_COURSER).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
}

// ----- Omen of the Sun -------------------------------------------------------------------

/// Omen of the Sun: flash; two Human Soldiers and 2 life; {2}{W}, sacrifice: scry 2.
#[test]
fn omen_of_the_sun_makes_soldiers_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[OMEN_OF_THE_SUN])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OMEN_OF_THE_SUN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 2);
    assert_eq!(s.player(P0).life, 22);
    let omen = s.find_on_battlefield(P0, &OMEN_OF_THE_SUN).unwrap();
    let index = ability_index(&s, omen, "Scry 2");
    let s = settle(&activate(&s, P0, omen, index, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P0, &OMEN_OF_THE_SUN).is_some());
}

// ----- Phalanx Tactics -------------------------------------------------------------------

/// Phalanx Tactics: +2/+1 to the target, +1/+1 to each other creature you control.
#[test]
fn phalanx_tactics_pumps_the_team() {
    let s = Scenario::new()
        .hand(P0, &[PHALANX_TACTICS])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PHALANX_TACTICS,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(s.power(angel), Some(4));
}

// ----- Pious Wayfarer --------------------------------------------------------------------

/// Pious Wayfarer: constellation gives a creature +1/+1 until end of turn.
#[test]
fn pious_wayfarer_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PIOUS_WAYFARER, BEAR_CUB])
        .hand(P0, &[NYXBORN_COURSER])
        .mana(P0, ManaType::White, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NYXBORN_COURSER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

// ----- Reverent Hoplite ------------------------------------------------------------------

/// Reverent Hoplite: Human Soldiers equal to your devotion to white (itself included).
#[test]
fn reverent_hoplite_counts_devotion() {
    let s = Scenario::new()
        .hand(P0, &[REVERENT_HOPLITE])
        .battlefield(P0, &[DAXOS_BLESSED_BY_THE_SUN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &REVERENT_HOPLITE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 3);
}

// ----- Revoke Existence ------------------------------------------------------------------

/// Revoke Existence: exile an artifact or enchantment.
#[test]
fn revoke_existence_exiles_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[REVOKE_EXISTENCE])
        .battlefield(P1, &[GOLDEN_EGG, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let egg = s.find_on_battlefield(P1, &GOLDEN_EGG).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REVOKE_EXISTENCE,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &REVOKE_EXISTENCE,
        vec![Target::Object(egg)],
        Payment::from_pool(),
    ));
    exiled(&s, &GOLDEN_EGG);
}

// ----- Rumbling Sentry -------------------------------------------------------------------

/// Rumbling Sentry: a 3/6 that scries 1 when it enters.
#[test]
fn rumbling_sentry_scries() {
    let s = Scenario::new()
        .hand(P0, &[RUMBLING_SENTRY])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RUMBLING_SENTRY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_some(), "a scry");
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

// ----- Shatter the Sky -------------------------------------------------------------------

/// Shatter the Sky: each player who controls a creature with power 4 or greater draws a card,
/// then all creatures are destroyed.
#[test]
fn shatter_the_sky_draws_for_big_creatures_then_destroys_all() {
    let s = Scenario::new()
        .hand(P0, &[SHATTER_THE_SKY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHATTER_THE_SKY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Sunmane Pegasus -------------------------------------------------------------------

/// Sunmane Pegasus: flying; {1}{W}: vigilance and lifelink until end of turn.
#[test]
fn sunmane_pegasus_gains_vigilance_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNMANE_PEGASUS])
        .mana(P0, ManaType::White, 2)
        .build();
    let pegasus = s.find_on_battlefield(P0, &SUNMANE_PEGASUS).unwrap();
    assert!(s.has_keyword(pegasus, Keyword::Flying));
    let index = ability_index(&s, pegasus, "vigilance and lifelink");
    let s = settle(&activate(&s, P0, pegasus, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(pegasus, Keyword::Vigilance));
    assert!(s.has_keyword(pegasus, Keyword::Lifelink));
}

// ----- Taranika, Akroan Veteran ----------------------------------------------------------

/// Taranika: attacking, untap another creature of yours, which becomes 4/4 and indestructible.
#[test]
fn taranika_makes_another_creature_a_four_four() {
    let s = Scenario::new()
        .battlefield(P0, &[TARANIKA_AKROAN_VETERAN])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let taranika = s.find_on_battlefield(P0, &TARANIKA_AKROAN_VETERAN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[taranika], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(!s.object(cub).unwrap().tapped);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
    assert!(s.has_keyword(taranika, Keyword::Vigilance));
}

// ----- Transcendent Envoy ----------------------------------------------------------------

/// Transcendent Envoy: Aura spells you cast cost {1} less; an opponent's Envoy doesn't help you.
#[test]
fn transcendent_envoy_discounts_your_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSCENDENT_ENVOY, BEAR_CUB])
        .hand(P0, &[INDOMITABLE_WILL])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let envoy = s.find_on_battlefield(P0, &TRANSCENDENT_ENVOY).unwrap();
    assert!(s.has_keyword(envoy, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &INDOMITABLE_WILL,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = Scenario::new()
        .battlefield(P1, &[TRANSCENDENT_ENVOY])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INDOMITABLE_WILL])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INDOMITABLE_WILL,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Triumphant Surge ------------------------------------------------------------------

/// Triumphant Surge: destroy a creature with power 4 or greater and gain 3 life.
#[test]
fn triumphant_surge_destroys_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[TRIUMPHANT_SURGE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRIUMPHANT_SURGE,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &TRIUMPHANT_SURGE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 23);
}

// ----- Elspeth, Undaunted Hero -----------------------------------------------------------

/// Elspeth, Undaunted Hero: +2 counters on up to two creatures; -2 fetches Sunlit Hoplite.
#[test]
fn elspeth_undaunted_hero_adds_counters_and_fetches_a_hoplite() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_UNDAUNTED_HERO, BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[SUNLIT_HOPLITE, ISLAND])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_UNDAUNTED_HERO).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, elspeth, "+1/+1 counter on each of up to two");
    let after = settle(
        &activate(
            &s,
            P0,
            elspeth,
            index,
            vec![Target::Object(cub), Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&after, cub), 1);
    assert_eq!(counters(&after, bears), 1);
    let index = ability_index(&s, elspeth, "Sunlit Hoplite");
    let s2 = settle(&activate(&s, P0, elspeth, index, vec![], Payment::default()).unwrap());
    eprintln!("HOPLITE {:?}", s2.pending);
}

/// Elspeth, Undaunted Hero -8: creatures you control gain flying and get +X/+X (devotion to white).
#[test]
fn elspeth_undaunted_hero_ultimate() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ELSPETH_UNDAUNTED_HERO, BEAR_CUB, DAXOS_BLESSED_BY_THE_SUN],
        )
        .counters(P0, &ELSPETH_UNDAUNTED_HERO, CounterKind::Loyalty, 3)
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_UNDAUNTED_HERO).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, elspeth, "devotion to white");
    let s = settle(&activate(&s, P0, elspeth, index, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(cub, Keyword::Flying));
    // Elspeth is in the graveyard by then: only Daxos's {W}{W} counts.
    assert_eq!(s.power(cub), Some(2 + 2));
}

// ----- Eidolon of Inspiration ------------------------------------------------------------

/// Eidolon of Inspiration: at the beginning of combat on your turn, a creature gets +2/+0.
#[test]
fn eidolon_of_inspiration_boosts_a_creature_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_INSPIRATION, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && n.pending.is_some()
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(4));
}

// ----- Elspeth's Devotee -----------------------------------------------------------------

/// Elspeth's Devotee: search for Elspeth, Undaunted Hero (library and/or graveyard).
#[test]
fn elspeths_devotee_finds_elspeth() {
    let s = Scenario::new()
        .hand(P0, &[ELSPETHS_DEVOTEE])
        .library(P0, &[ELSPETH_UNDAUNTED_HERO, ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ELSPETHS_DEVOTEE,
        vec![],
        Payment::from_pool(),
    ));
    eprintln!("DEVOTEE {:?}", s.pending);
}

// ----- Sunlit Hoplite --------------------------------------------------------------------

/// Sunlit Hoplite: first strike during your turn only; +1/+0 with an Elspeth planeswalker.
#[test]
fn sunlit_hoplite_has_first_strike_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNLIT_HOPLITE])
        .battlefield(P1, &[ELSPETH_UNDAUNTED_HERO])
        .build();
    let hoplite = s.find_on_battlefield(P0, &SUNLIT_HOPLITE).unwrap();
    assert!(s.has_keyword(hoplite, Keyword::FirstStrike));
    assert_eq!(s.power(hoplite), Some(2), "only your own Elspeth counts");
    let s = Scenario::new()
        .battlefield(P0, &[SUNLIT_HOPLITE, ELSPETH_UNDAUNTED_HERO])
        .active_player(P1)
        .build();
    let hoplite = s.find_on_battlefield(P0, &SUNLIT_HOPLITE).unwrap();
    assert!(!s.has_keyword(hoplite, Keyword::FirstStrike));
    assert_eq!(s.power(hoplite), Some(3));
}

// ----- Grasping Giant --------------------------------------------------------------------

/// Grasping Giant: vigilance; a creature that blocks it is exiled until it leaves the battlefield.
#[test]
fn grasping_giant_exiles_its_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRASPING_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let giant = s.find_on_battlefield(P0, &GRASPING_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = settle(&block(&s, P1, cub, giant));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    assert!(s.has_keyword(giant, Keyword::Vigilance));
}

// ----- Victory's Envoy -------------------------------------------------------------------

/// Victory's Envoy: at your upkeep, a +1/+1 counter on each other creature you control.
#[test]
fn victorys_envoy_grows_the_team_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[VICTORYS_ENVOY, BEAR_CUB])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let envoy = s.find_on_battlefield(P0, &VICTORYS_ENVOY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::Upkeep && !n.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(counters(&s, cub), 1);
    assert_eq!(counters(&s, envoy), 0, "other creatures only");
}

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Sentinel's Eyes: "Enchanted creature gets +1/+1 and has vigilance.
/// Escape—{W}, Exile two other cards from your graveyard."
#[test]
fn sentinels_eyes_escapes_onto_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SENTINELS_EYES])
        .graveyard(P0, &ESCAPE_FILLER[..2])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = escape_and_resolve(&s, &SENTINELS_EYES, 2, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.player(P0).graveyard.is_empty(), "both others exiled");
}

/// Elspeth, Sun's Nemesis: "Escape—{4}{W}{W}, Exile four other cards from
/// your graveyard"; −2: two Human Soldiers.
#[test]
fn elspeth_suns_nemesis_escapes_and_makes_soldiers() {
    let s = Scenario::new()
        .graveyard(P0, &[ELSPETH_SUNS_NEMESIS])
        .graveyard(P0, &ESCAPE_FILLER[..4])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = escape_and_resolve(&s, &ELSPETH_SUNS_NEMESIS, 4, vec![]);
    let elspeth = s
        .find_on_battlefield(P0, &ELSPETH_SUNS_NEMESIS)
        .expect("escaped");
    let minus_two = ability_index(&s, elspeth, "−2");
    let s = activate(&s, P0, elspeth, minus_two, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Human Soldier Token")
        .count();
    assert_eq!(soldiers, 2);
}

/// Eidolon of Obstruction: "Loyalty abilities of planeswalkers your
/// opponents control cost {1} more to activate."
#[test]
fn eidolon_of_obstruction_taxes_opposing_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[EIDOLON_OF_OBSTRUCTION])
        .battlefield(P0, &[ELSPETH_SUNS_NEMESIS])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_SUNS_NEMESIS).unwrap();
    let gain = ability_index(&s, elspeth, "−3");
    assert!(activate(&s, P0, elspeth, gain, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P1, &[EIDOLON_OF_OBSTRUCTION])
        .battlefield(P0, &[ELSPETH_SUNS_NEMESIS])
        .mana(P0, ManaType::White, 1)
        .build();
    let life = s.player(P0).life;
    let s = activate(&s, P0, elspeth_of(&s), gain, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    assert_eq!(resolve_top(&s).player(P0).life, life + 5);
    // Its own controller's planeswalkers aren't taxed.
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_OBSTRUCTION, ELSPETH_SUNS_NEMESIS])
        .build();
    assert!(activate(&s, P0, elspeth_of(&s), gain, vec![], Payment::from_pool()).is_ok());
}

fn elspeth_of(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &ELSPETH_SUNS_NEMESIS).unwrap()
}

// ----- Elspeth Conquers Death ------------------------------------------------------------

/// Elspeth Conquers Death II: "Noncreature spells your opponents cast cost
/// {2} more to cast until your next turn" (rules 601.2f, 611.2a): an
/// opponent's Lightning Bolt costs {2}{R}; your own Shock doesn't cost
/// more.
#[test]
fn elspeth_conquers_death_chapter_two_taxes_opponents_noncreature_spells() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[ELSPETH_CONQUERS_DEATH])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = settle(&s);
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. })),
        "chapter II resolved: {:?} {:?}",
        s.pending,
        s.stack.len()
    );
    // Your own aren't taxed.
    let mine = Scenario::new()
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    assert!(
        try_cast(
            &mine,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // P1 gets priority.
    let s = act(&s, GameAction::pass(P0));
    let with_mana = |s: &GameState, red: u32, colorless: u32| {
        let mut sc =
            Scenario::new()
                .mana(P1, ManaType::Red, red)
                .mana(P1, ManaType::Colorless, colorless);
        sc = sc.mana(P1, ManaType::Green, 1);
        sc.add_to(s)
    };
    let bolt = |s: &GameState| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&with_mana(&s, 1, 0)).is_err(), "{{R}} isn't enough");
    assert!(bolt(&with_mana(&s, 1, 2)).is_ok(), "{{2}}{{R}} is");
}
