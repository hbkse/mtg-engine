//! Behaviour tests for the white Ice Age (ICE) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// A creature with these keywords and no mana cost.
fn plain(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

/// General Jarkeld: the attackers exchange their blockers without any
/// ability triggering, except a creature blocking both; not if a blocker
/// couldn't block the other attacker.
#[test]
fn general_jarkeld_exchanges_blockers() {
    let run = |one: &[Keyword]| {
        let s = Scenario::new()
            .battlefield(P0, &[GENERAL_JARKELD])
            .permanent(P0, plain("One", 3, 9, one))
            .permanent(
                P0,
                plain("Two", 3, 9, &[]).with_ability(Ability::bushido(1)),
            )
            .permanent(P1, plain("Left", 1, 9, &[Keyword::Reach]))
            .permanent(P1, plain("Right", 1, 9, &[]))
            .build();
        let [one, two] = ["One", "Two"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
        let [l, r] = ["Left", "Right"].map(|n| s.find_on_battlefield_named(P1, n).unwrap());
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[one, two], P1));
        let s = try_declare_blocks(&s, P1, &[(l, one), (r, two)]).unwrap();
        let s = resolve_stack(&s);
        let general = s.find_on_battlefield(P0, &GENERAL_JARKELD).unwrap();
        let i = ability_index(&s, general, "Choose two target");
        let targets = vec![Target::Object(one), Target::Object(two)];
        let s = resolve_top(&activate(&s, P0, general, i, targets, Payment::default()).unwrap());
        assert!(
            s.stack.is_empty() && s.pending_triggers.is_empty(),
            "nothing triggers"
        );
        s.object(l).unwrap().blocking == [two] && s.object(r).unwrap().blocking == [one]
    };
    assert!(run(&[]));
    assert!(!run(&[Keyword::Flying]));
}

/// General Jarkeld: a creature blocking both attackers keeps blocking both,
/// and one attacker may have no blockers left (its blocker died); it stays
/// blocked.
#[test]
fn general_jarkeld_with_a_shared_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[GENERAL_JARKELD])
        .permanent(P0, plain("One", 3, 9, &[]))
        .permanent(P0, plain("Two", 3, 9, &[]))
        .permanent(
            P1,
            plain("Both", 1, 9, &[]).with_ability(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::block_additional(1),
            })),
        )
        .permanent(P1, plain("Left", 1, 9, &[]))
        .build();
    let [one, two] = ["One", "Two"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
    let [both, left] = ["Both", "Left"].map(|n| s.find_on_battlefield_named(P1, n).unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[one, two], P1));
    let s = try_declare_blocks(&s, P1, &[(both, one), (both, two), (left, one)]).unwrap();
    let general = s.find_on_battlefield(P0, &GENERAL_JARKELD).unwrap();
    let i = ability_index(&s, general, "Choose two target");
    let to = |a, b| vec![Target::Object(a), Target::Object(b)];
    assert!(activate(&s, P0, general, i, to(one, one), Payment::default()).is_err());
    let s = resolve_top(&activate(&s, P0, general, i, to(one, two), Payment::default()).unwrap());
    assert_eq!(s.object(both).unwrap().blocking, [one, two]);
    assert_eq!(s.object(left).unwrap().blocking, [two]);
}

/// Adarkar Unicorn: "{T}: Add {U} or {C}{U}. Spend this mana only to pay
/// cumulative upkeep costs."
#[test]
fn adarkar_unicorn_pays_cumulative_upkeep_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ADARKAR_UNICORN, HIBERNATIONS_END])
        .counters(P0, &HIBERNATIONS_END, CounterKind::age(), 1)
        .hand(P0, &[OPT])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let unicorn = s.find_on_battlefield(P0, &ADARKAR_UNICORN).unwrap();
    let blue = activate(&s, P0, unicorn, 0, vec![], Payment::default()).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(blue.player(P0).mana_pool.total(), 1);
    assert!(try_cast(&blue, P0, &OPT, vec![], Payment::from_pool()).is_err());
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let both = activate(&s, P0, unicorn, 1, vec![], Payment::default());
    assert!(both.is_err(), "only with the payment while it's asked for");
    let payment = Payment {
        mana_sources: vec![ManaSource::new(unicorn, 1, None)],
        ..Payment::default()
    };
    let s = pay(&s, P0, Some(payment));
    assert!(s.find_on_battlefield(P0, &HIBERNATIONS_END).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Cooperation's creature has banding, and Formation gives it until end of
/// turn and draws at the next turn's upkeep.
#[test]
fn cooperation_and_formation_give_banding() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[COOPERATION, FORMATION])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [bears, giant] = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let s = play(&s, P0, &COOPERATION, vec![Target::Object(bears)]);
    let s = play(&s, P0, &FORMATION, vec![Target::Object(giant)]);
    let has = |s: &GameState| [bears, giant].map(|c| s.has_keyword(c, Keyword::Banding));
    assert_eq!(has(&s), [true, true]);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(has(&s), [true, false]);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
}

/// Kjeldoran Knight's two pumps.
#[test]
fn kjeldoran_knight_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_KNIGHT])
        .mana(P0, ManaType::White, 4)
        .build();
    let id = bf(&s, P0, &KJELDORAN_KNIGHT);
    let s = resolve_top(&use_ability(&s, P0, &KJELDORAN_KNIGHT, "+1/+0", vec![]).unwrap());
    assert_eq!(pt(&s, id), (2, 1));
    let s = resolve_top(&use_ability(&s, P0, &KJELDORAN_KNIGHT, "+0/+2", vec![]).unwrap());
    assert_eq!(pt(&s, id), (2, 3));
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Arctic Foxes: "can't be blocked by creatures with power 2 or greater as
/// long as defending player controls a snow land."
#[test]
fn arctic_foxes_slip_past_strong_creatures_over_snow() {
    for (land, blocked) in [(SNOW_COVERED_PLAINS, false), (PLAINS, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[ARCTIC_FOXES, SNOW_COVERED_PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS, RAGING_GOBLIN, land])
            .step(Step::DeclareAttackers)
            .build();
        let foxes = on(&s, P0, &ARCTIC_FOXES);
        let s = to_declare_blockers(&attack(&s, P0, &[foxes], P1));
        let by = |card: &OracleId| try_declare_blocks(&s, P1, &[(on(&s, P1, card), foxes)]).is_ok();
        assert_eq!(by(&GRIZZLY_BEARS), blocked);
        assert!(by(&RAGING_GOBLIN));
    }
}

/// Battle Cry untaps your white creatures, and every creature that blocks
/// later this turn gets +0/+1, whoever's it is.
#[test]
fn battle_cry_untaps_white_creatures_and_steels_blockers() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[RAGING_GOBLIN])
        .hand(P0, &[BATTLE_CRY])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BATTLE_CRY, vec![], Payment::from_pool()));
    let tapped = |card: &OracleId| s.object(on(&s, P0, card)).unwrap().tapped;
    assert!(!tapped(&SAVANNAH_LIONS) && tapped(&GRIZZLY_BEARS));
    let (giant, goblin) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &RAGING_GOBLIN));
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = resolve_top(&block(&to_declare_blockers(&s), P1, goblin, giant));
    assert_eq!((size(&s, goblin), size(&s, giant)), ((1, 2), (3, 3)));
}

/// The Scarabs: +2/+2 only while an opponent controls a permanent of the
/// color (a land that is one counts, your own doesn't), and no blocks by it.
#[test]
fn black_scarab_guards_against_black() {
    for (theirs, sizes) in [(SCATHE_ZOMBIES, (4, 4)), (HILL_GIANT, (2, 2))] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SCATHE_ZOMBIES])
            .battlefield(P1, std::slice::from_ref(&theirs))
            .attached(P0, &BLACK_SCARAB, P0, &GRIZZLY_BEARS)
            .step(Step::DeclareAttackers)
            .build();
        let bears = on(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(size(&s, bears), sizes);
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        let blocks = try_declare_blocks(&s, P1, &[(on(&s, P1, &theirs), bears)]);
        assert_eq!(blocks.is_ok(), theirs == HILL_GIANT);
    }
}

/// Cold Snap: each player's upkeep, by that player's snow lands; its own
/// cumulative upkeep only in yours.
#[test]
fn cold_snap_hurts_each_player_by_their_snow_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[COLD_SNAP, SNOW_COVERED_PLAINS, PLAINS])
        .battlefield(P1, &[SNOW_COVERED_PLAINS, SNOW_COVERED_PLAINS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::PostcombatMain)
        .build();
    let s = next_upkeep(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    let mut s = next_upkeep(&s);
    assert_eq!(s.stack.len(), 2);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if s.pending.is_some() {
            s = pay(&s, P0, None);
        }
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    assert!(s.find_in_graveyard(P0, &COLD_SNAP).is_some());
}

/// Drought: a Swamp for each black mana symbol, of a spell or of an
/// activation, whoever pays; {W}{W} each upkeep or it goes.
#[test]
fn drought_takes_a_swamp_for_each_black_symbol() {
    let s = Scenario::new()
        .battlefield(P1, &[DROUGHT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, HOAR_SHADE, PLAINS])
        .hand(P0, &[SIGN_IN_BLOOD, DARK_RITUAL, OPT])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 3)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let paying = |swamps: &[ObjectId]| Payment {
        additional: swamps
            .iter()
            .map(|w| AdditionalCost::Sacrifice(*w))
            .collect(),
        ..Payment::from_pool()
    };
    let hymn = |n: usize| {
        let at = vec![Target::Player(P1)];
        try_cast(&s, P0, &SIGN_IN_BLOOD, at, paying(&swamps[..n]))
    };
    assert!(hymn(1).is_err());
    assert_eq!(
        hymn(2).unwrap().find_all_on_battlefield(P0, &SWAMP).len(),
        1
    );
    assert!(try_cast(&s, P0, &DARK_RITUAL, vec![], paying(&swamps[..0])).is_err());
    assert!(try_cast(&s, P0, &OPT, vec![], paying(&[])).is_ok());
    let shade = on(&s, P0, &HOAR_SHADE);
    let pump = |cost| activated(&s, P0, shade, "+1/+1", &[], cost);
    assert!(pump(vec![]).is_err());
    let s = pump(vec![AdditionalCost::Sacrifice(swamps[0])]).unwrap();
    assert_eq!(size(&resolve_top(&s), shade), (2, 3));
}

/// Elvish Healer: 1 damage, or 2 instead for a green creature.
#[test]
fn elvish_healer_heals_green_creatures_twice() {
    let hurt = |target: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[ELVISH_HEALER, GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let (healer, target) = (on(&s, P0, &ELVISH_HEALER), on(&s, P0, target));
        let s = resolve_top(&activated(&s, P0, healer, "Prevent", &[target], vec![]).unwrap());
        let at = vec![Target::Object(target)];
        let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()));
        s.object(target).unwrap().damage
    };
    assert_eq!((hurt(&GRIZZLY_BEARS), hurt(&HILL_GIANT)), (1, 2));
}

/// Energy Storm: instant and sorcery damage is prevented, abilities' isn't;
/// creatures with flying stay tapped.
#[test]
fn energy_storm_stops_spells_and_grounds_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[ENERGY_STORM, PRODIGAL_SORCERER])
        .battlefield_tapped(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 9)
        .build();
    let at = || vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at(), Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    let tim = on(&s, P0, &PRODIGAL_SORCERER);
    let s = resolve_top(&activate(&s, P0, tim, 0, at(), Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let tapped = |card: &OracleId| s.object(on(&s, P1, card)).unwrap().tapped;
    assert!(tapped(&AIR_ELEMENTAL) && !tapped(&HILL_GIANT));
}

/// Fylgja enters with four healing counters; each prevents 1 damage to the
/// creature enchanted then.
#[test]
fn fylgja_heals_with_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FYLGJA, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let at = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &FYLGJA, at.clone(), Payment::from_pool()));
    let aura = on(&s, P0, &FYLGJA);
    let healing = |s: &GameState| {
        let counters = &s.object(aura).unwrap().counters;
        counters.get(&CounterKind::Named("healing".into())).copied()
    };
    assert_eq!(healing(&s), Some(4));
    let s = resolve_top(&activated(&s, P0, aura, "Prevent", &[], vec![]).unwrap());
    let s = resolve_top(&activated(&s, P0, aura, "Prevent", &[], vec![]).unwrap());
    assert_eq!(healing(&s), Some(2));
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()));
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Hallowed Ground returns a nonsnow land you control only.
#[test]
fn hallowed_ground_returns_your_nonsnow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLOWED_GROUND, PLAINS, SNOW_COVERED_PLAINS])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let ground = on(&s, P0, &HALLOWED_GROUND);
    let of = |target| activated(&s, P0, ground, "Return", &[target], vec![]);
    assert!(of(on(&s, P0, &SNOW_COVERED_PLAINS)).is_err());
    assert!(of(on(&s, P1, &FOREST)).is_err());
    let s = resolve_top(&of(on(&s, P0, &PLAINS)).unwrap());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Kjeldoran Guard and Elite Guard: during combat only (the Guard only
/// against a player without snow lands), and sacrificed when the creature
/// leaves the battlefield this turn.
#[test]
fn kjeldoran_guards_fall_with_the_creature_they_help() {
    for (guard, land, works) in [
        (KJELDORAN_GUARD, PLAINS, true),
        (KJELDORAN_GUARD, SNOW_COVERED_PLAINS, false),
        (KJELDORAN_ELITE_GUARD, SNOW_COVERED_PLAINS, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[guard.clone(), GRIZZLY_BEARS, MOUNTAIN])
            .battlefield(P1, &[land])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let (id, bears) = (on(&s, P0, &guard), on(&s, P0, &GRIZZLY_BEARS));
        assert!(activated(&s, P0, id, "Target creature", &[bears], vec![]).is_err());
        let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
        let used = activated(&s, P0, id, "Target creature", &[bears], vec![]);
        assert_eq!(used.is_ok(), works);
        let Ok(s) = used else { continue };
        let s = resolve_top(&s);
        let bonus = if guard == KJELDORAN_GUARD { 1 } else { 2 };
        assert_eq!(size(&s, bears), (2 + bonus, 2 + bonus));
        let pay = Payment::tap(&[on(&s, P0, &MOUNTAIN)]);
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            pay,
        ));
        if guard == KJELDORAN_GUARD {
            assert!(s.object(bears).is_none());
            assert!(resolve_top(&s).find_on_battlefield(P0, &guard).is_none());
        } else {
            assert!(s.object(bears).is_some() && s.find_on_battlefield(P0, &guard).is_some());
        }
    }
}

/// Lost Order of Jarkeld counts the chosen opponent's creatures.
#[test]
fn lost_order_of_jarkeld_counts_the_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LOST_ORDER_OF_JARKELD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &LOST_ORDER_OF_JARKELD,
        vec![],
        Payment::from_pool(),
    ));
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    assert_eq!(size(&s, on(&s, P0, &LOST_ORDER_OF_JARKELD)), (3, 3));
}

/// Mercenaries: any player may pay, and the damage prevented is the next
/// this creature would deal to them.
#[test]
fn mercenaries_can_be_bought_off_by_the_player_they_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCENARIES])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS])
        .step(Step::DeclareAttackers)
        .build();
    let mercenaries = on(&s, P0, &MERCENARIES);
    let s = attack(&s, P0, &[mercenaries], P1);
    let s = act(&s, GameAction::pass(P0));
    let lands = Payment::tap(&s.find_all_on_battlefield(P1, &PLAINS));
    let i = ability_index(&s, mercenaries, "next time");
    let s = resolve_top(&activate(&s, P1, mercenaries, i, vec![], lands).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

/// Snow Hound returns itself and your green or blue creature together.
#[test]
fn snow_hound_leaves_with_a_green_or_blue_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOW_HOUND, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let hound = on(&s, P0, &SNOW_HOUND);
    let with = |card: &OracleId| activated(&s, P0, hound, "Return", &[on(&s, P0, card)], vec![]);
    assert!(with(&HILL_GIANT).is_err());
    let s = resolve_top(&with(&GRIZZLY_BEARS).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rally: blocking creatures only.
#[test]
fn rally_lifts_blockers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, PLAINS, PLAINS])
        .hand(P1, &[RALLY])
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = act(&block(&s, P1, bears, giant), GameAction::pass(P0));
    let lands = Payment::tap(&s.find_all_on_battlefield(P1, &PLAINS));
    let s = resolve_top(&cast(&s, P1, &RALLY, vec![], lands));
    let lions = on(&s, P1, &SAVANNAH_LIONS);
    assert_eq!(size(&s, bears), (3, 3));
    assert_eq!((size(&s, giant), size(&s, lions)), ((3, 3), (2, 1)));
}
