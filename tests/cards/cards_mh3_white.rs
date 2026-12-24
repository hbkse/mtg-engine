//! Modern Horizons 3 (MH3) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into()))
}

/// A free instant with this effect on one target.
fn instant(name: &str, target: TargetSpec, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-w-{name}")), name, "{0}")
        .spell(vec![target], effect)
}

fn kill() -> CardDefinition {
    instant(
        "Test Kill",
        TargetSpec::creature(),
        Effect::Destroy(Objects::Target(0)),
    )
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(p, name).unwrap();
    cast_from(s, p, card, targets, Payment::from_pool()).unwrap()
}

/// Resolves the stack, stopping at a decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| face_name(s, *id) == name)
        .count()
}

fn alt(alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::from_pool()
    }
}

/// Aerie Auxiliary: up to two other target creatures; never itself.
#[test]
fn aerie_auxiliary_supports_two_others() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[AERIE_AUXILIARY]),
        P0,
        "{3}{W}",
    )
    .build();
    let s = play(&s, P0, &AERIE_AUXILIARY, vec![]);
    let (bird, cub, lions) = (
        bf(&s, P0, &AERIE_AUXILIARY),
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P1, &SAVANNAH_LIONS),
    );
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bird)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(lions)],
    ));
    assert_eq!((plus(&s, cub), plus(&s, lions)), (1, 1));
}

/// Ajani Fells the Godsire: chapter I takes only power 3 or greater;
/// chapter II's counter goes on a creature chosen on resolution, the new
/// token among them; chapter III gives double strike.
#[test]
fn ajani_fells_the_godsire_plays_its_chapters() {
    let s = pool_for(
        Scenario::new()
            .turn(2)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .hand(P0, &[AJANI_FELLS_THE_GODSIRE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let (giant, lions) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SAVANNAH_LIONS));
    let s = play(&s, P0, &AJANI_FELLS_THE_GODSIRE, vec![]);
    let small = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(lions)],
    };
    assert!(apply(&s, small, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    exiled(&s, &HILL_GIANT);

    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.stack.len() == 1);
    let s = resolve_top(&s);
    let cat = s
        .find_on_battlefield_named(P0, "Cat Warrior Token")
        .unwrap();
    assert_eq!(pt(&s, cat), (2, 1));
    let s = choose(&s, P0, vec![cat]);
    assert!(s.has_keyword(cat, Keyword::Vigilance));
    assert_eq!(counters(&s, cat, "vigilance"), 1);

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cat)]));
    assert!(s.has_keyword(cat, Keyword::DoubleStrike));
}

/// Argent Dais (rulings): any player's attack with two or more creatures
/// adds a counter, one creature's doesn't; the exiled permanent's controller
/// draws.
#[test]
fn argent_dais_counts_big_attacks_and_exiles() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ARGENT_DAIS])
            .counters(P0, &ARGENT_DAIS, CounterKind::Named("oil".into()), 1)
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Colorless, 2)
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = build();
    let (dais, cub, giant) = (
        bf(&s, P0, &ARGENT_DAIS),
        bf(&s, P1, &BEAR_CUB),
        bf(&s, P1, &HILL_GIANT),
    );
    let one = attack(&s, P1, &[cub], P0);
    assert!(one.stack.is_empty());
    let s = resolve_top(&attack(&s, P1, &[cub, giant], P0));
    assert_eq!(counters(&s, dais, "oil"), 2);
    let s = act(&s, GameAction::pass(P1));
    let itself = use_ability(&s, P0, &ARGENT_DAIS, "{2}, {T}", vec![Target::Object(dais)]);
    assert!(itself.is_err(), "another target");
    let s = use_ability(
        &s,
        P0,
        &ARGENT_DAIS,
        "{2}, {T}",
        vec![Target::Object(giant)],
    )
    .unwrap();
    assert_eq!(counters(&s, dais, "oil"), 0);
    let s = resolve_top(&s);
    exiled(&s, &HILL_GIANT);
    assert_eq!((s.player(P1).hand.len(), s.player(P0).hand.len()), (2, 0));
}

/// Argent Dais enters with two oil counters.
#[test]
fn argent_dais_enters_with_two_oil_counters() {
    let (s, dais) = cast_creature(&ARGENT_DAIS, "{1}{W}");
    assert_eq!(counters(&s, dais, "oil"), 2);
}

/// Charitable Levy: noncreature spells cost {1} more for everyone; the third
/// counter sacrifices it, and its controller draws and may fetch a Plains.
#[test]
fn charitable_levy_taxes_then_pays_out() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARITABLE_LEVY])
        .counters(
            P0,
            &CHARITABLE_LEVY,
            CounterKind::Named("collection".into()),
            1,
        )
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, SAVANNAH_LIONS])
        .library(P0, &[BEAR_CUB, PLAINS, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let levy = bf(&s, P0, &CHARITABLE_LEVY);
    // A creature spell: no tax, no counter.
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{1}} more");
    // The trigger resolves before the spell (ruling).
    let s = resolve_top(&s);
    assert_eq!(counters(&s, levy, "collection"), 2);
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_top(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );

    let mut s = s;
    s.player_mut(P0).mana_pool = Default::default();
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CHARITABLE_LEVY).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some(), "drawn first");
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &PLAINS).is_none());
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&option(&s, P0, 1), P0, vec![plains]);
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
}

/// Charitable Levy (ruling): the player whose trigger it is can't sacrifice
/// it once another player controls it, and then draws nothing.
#[test]
fn charitable_levy_given_away_isnt_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARITABLE_LEVY])
        .counters(
            P0,
            &CHARITABLE_LEVY,
            CounterKind::Named("collection".into()),
            2,
        )
        .hand(P0, &[SHOCK])
        .card_in_hand(
            P0,
            instant(
                "Test Gift",
                TargetSpec::object(ObjectFilter::permanent()),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::EachOpponent,
                    until_end_of_turn: false,
                },
            ),
        )
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 5)
        .build();
    let levy = bf(&s, P0, &CHARITABLE_LEVY);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // In response to the trigger, gives it away: Test Gift's own trigger
    // (the third counter) resolves after P1 has it.
    let s = cast_named(&s, P0, "Test Gift", vec![Target::Object(levy)]);
    let mut s = s;
    // Drop Test Gift's own trigger, to look at Shock's alone.
    s.stack.pop();
    let s = settle(&s);
    assert_eq!(s.object(levy).unwrap().controller, P1);
    assert_eq!(counters(&s, levy, "collection"), 3);
    assert!(s.player(P0).hand.is_empty(), "no draw");
}

/// Dog Umbra on your own creature has umbra armor and doesn't hold it back.
#[test]
fn dog_umbra_protects_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &DOG_UMBRA, P0, &BEAR_CUB)
        .card_in_hand(P0, kill())
        .step(Step::DeclareAttackers)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(try_declare_attack(&s, P0, &[cub], P1).is_ok());
    let s = attack(&s, P0, &[cub], P1);
    let s = resolve_top(&cast_named(&s, P0, "Test Kill", vec![Target::Object(cub)]));
    assert!(s.object(cub).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &DOG_UMBRA).is_some());
}

/// Dog Umbra on another player's creature: it can't attack or block, and
/// the Aura has no umbra armor.
#[test]
fn dog_umbra_pins_an_opponents_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &DOG_UMBRA, P1, &BEAR_CUB)
        .card_in_hand(P1, kill())
        .step(Step::DeclareAttackers)
        .build();
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    assert!(try_declare_attack(&s, P1, &[cub], P0).is_err());
    let s = attack(&s, P1, &[giant], P0);
    let s = resolve_top(&cast_named(&s, P1, "Test Kill", vec![Target::Object(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &DOG_UMBRA, P1, &BEAR_CUB)
        .step(Step::DeclareAttackers)
        .build();
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(cub, giant)]).is_err());
}

/// Dog Umbra (ruling): if the enchanted creature changes controllers, the
/// effect changes with it.
#[test]
fn dog_umbra_follows_control_of_the_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &DOG_UMBRA, P0, &BEAR_CUB)
            .hand(P0, &[HARMLESS_OFFERING])
            .card_in_hand(P0, kill()),
        P0,
        "{2}{R}",
    )
    .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = give_away(&s, P0, cub);
    let s = resolve_top(&cast_named(&s, P0, "Test Kill", vec![Target::Object(cub)]));
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "no umbra armor"
    );
}

/// Envoy of the Ancestors: outlast makes it modified, so it has lifelink;
/// an opponent's Aura doesn't modify (ruling), Equipment and your Aura do.
#[test]
fn envoy_of_the_ancestors_gives_modified_creatures_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ENVOY_OF_THE_ANCESTORS, BEAR_CUB, HILL_GIANT])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .attached(P0, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .mana(P0, ManaType::White, 1)
        .build();
    let envoy = bf(&s, P0, &ENVOY_OF_THE_ANCESTORS);
    assert!(!s.has_keyword(envoy, Keyword::Lifelink));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Lifelink));
    assert!(s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Lifelink));
    let s = resolve_top(&use_ability(&s, P0, &ENVOY_OF_THE_ANCESTORS, "Outlast", vec![]).unwrap());
    assert_eq!(plus(&s, envoy), 1);
    assert!(s.has_keyword(envoy, Keyword::Lifelink));
}

/// Essence Reliquary: the permanent and your Auras on it, not an opponent's
/// Aura (which is put into the graveyard); not itself; only on your turn.
#[test]
fn essence_reliquary_returns_a_permanent_with_your_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_RELIQUARY, BEAR_CUB])
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .build();
    let (reliquary, cub) = (bf(&s, P0, &ESSENCE_RELIQUARY), bf(&s, P0, &BEAR_CUB));
    assert!(
        use_ability(
            &s,
            P0,
            &ESSENCE_RELIQUARY,
            "{T}",
            vec![Target::Object(reliquary)]
        )
        .is_err()
    );
    let s = use_ability(&s, P0, &ESSENCE_RELIQUARY, "{T}", vec![Target::Object(cub)]).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ESSENCE_RELIQUARY, BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(use_ability(&s, P0, &ESSENCE_RELIQUARY, "{T}", vec![Target::Object(cub)]).is_err());
}

/// Expel the Unworthy: mana value 3 or less unless kicked; the creature's
/// controller gains that much life.
#[test]
fn expel_the_unworthy_kicked_and_not() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
            .hand(P0, &[EXPEL_THE_UNWORTHY]),
        P0,
        "{1}{W}{2}{W}",
    )
    .build();
    let (giant, cub) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &BEAR_CUB));
    let cast_at = |on: ObjectId, payment: Payment| {
        try_cast(
            &s,
            P0,
            &EXPEL_THE_UNWORTHY,
            vec![Target::Object(on)],
            payment,
        )
    };
    assert!(cast_at(giant, Payment::from_pool()).is_err());
    let small = resolve_top(&cast_at(cub, Payment::from_pool()).unwrap());
    assert_eq!((small.player(P1).life, small.player(P0).life), (22, 20));
    exiled(&small, &BEAR_CUB);
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let big = resolve_top(&cast_at(giant, kicked).unwrap());
    assert_eq!(big.player(P1).life, 24);
    exiled(&big, &HILL_GIANT);
}

/// Flare of Fortitude: sacrificing a nontoken white creature pays for it;
/// your life total can't change, though damage is still dealt; permanents
/// you control gain hexproof and indestructible.
#[test]
fn flare_of_fortitude_for_a_white_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, HILL_GIANT])
        .hand(P0, &[FLARE_OF_FORTITUDE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .card_in_hand(P0, kill())
        .mana(P1, ManaType::Red, 2)
        .build();
    let (lions, cub) = (bf(&s, P0, &SAVANNAH_LIONS), bf(&s, P0, &BEAR_CUB));
    let paying = |id: ObjectId| Payment {
        alternative: Some(AlternativeCost::Printed),
        ..sacrificing(id)
    };
    let flare = |id| try_cast(&s, P0, &FLARE_OF_FORTITUDE, vec![], paying(id));
    assert!(flare(cub).is_err(), "not white");
    let s = resolve_top(&flare(lions).unwrap());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    let s = resolve_top(&cast_named(&s, P0, "Test Kill", vec![Target::Object(cub)]));
    assert!(s.object(cub).is_some_and(|o| o.is_on_battlefield()));
    let s = act(&s, GameAction::pass(P0));
    let at_cub = vec![Target::Object(cub)];
    assert!(try_cast(&s, P1, &LIGHTNING_BOLT, at_cub, Payment::from_pool()).is_err());
    let s = play(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 20);
    // It ends with the turn.
    let s = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(cub, Keyword::Hexproof));
}

/// Glyph Elemental: landfall puts the counters on it, creature or Aura; the
/// enchanted creature gets +1/+1 for each.
#[test]
fn glyph_elemental_grows_its_creature() {
    let (s, cub, aura) = bestow_on_bear(&GLYPH_ELEMENTAL, "{1}{W}", &BEAR_CUB);
    assert_eq!(pt(&s, cub), (2, 2));
    let s = Scenario::new().hand(P0, &[PLAINS]).add_to(&s);
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    assert_eq!(plus(&s, aura), 1);
    assert_eq!(pt(&s, cub), (3, 3));

    let s = Scenario::new()
        .battlefield(P0, &[GLYPH_ELEMENTAL])
        .hand(P0, &[PLAINS])
        .build();
    let s = resolve_top(&play_land(&s, P0, &PLAINS));
    assert_eq!(pt(&s, bf(&s, P0, &GLYPH_ELEMENTAL)), (3, 3));
}

/// Guardian of the Forgotten: a modified creature you control dying (itself
/// included) manifests; an unmodified one, or an opponent's, doesn't.
#[test]
fn guardian_of_the_forgotten_manifests_for_modified_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_THE_FORGOTTEN, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(
            P0,
            &GUARDIAN_OF_THE_FORGOTTEN,
            CounterKind::Named("oil".into()),
            1,
        )
        .counters(P1, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[SERRA_ANGEL, SWAMP])
        .card_in_hand(P0, kill())
        .build();
    let on = |id: ObjectId| resolve_top(&cast_named(&s, P0, "Test Kill", vec![Target::Object(id)]));
    assert!(on(bf(&s, P0, &HILL_GIANT)).stack.is_empty());
    assert!(on(bf(&s, P1, &SAVANNAH_LIONS)).stack.is_empty());
    for id in [
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &GUARDIAN_OF_THE_FORGOTTEN),
    ] {
        let s = on(id);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let angel = bf(&s, P0, &SERRA_ANGEL);
        assert!(s.object(angel).unwrap().face_down);
        assert_eq!(pt(&s, angel), (2, 2));
    }
}

/// Guide of Souls: life and energy for another creature entering; paying
/// {E}{E}{E} on the attack triggers a second ability that targets then, and
/// its Angel lasts.
#[test]
fn guide_of_souls_makes_an_angel() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GUIDE_OF_SOULS, BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P1, 3)
        .build();
    s.player_mut(P0).set_energy(2);
    let (guide, cub) = (bf(&s, P0, &GUIDE_OF_SOULS), bf(&s, P0, &BEAR_CUB));
    let s = resolve_top(&play(&s, P0, &SAVANNAH_LIONS, vec![]));
    assert_eq!((s.player(P0).life, s.player(P0).energy()), (21, 3));
    let s = resolve_top(&attack(&at_declare_attackers(&s), P0, &[cub], P1));
    let declined = option(&s, P0, 1);
    assert!(declined.stack.is_empty());
    assert_eq!(declined.player(P0).energy(), 3);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 0);
    let not_attacking = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(guide)],
    };
    assert!(apply(&s, not_attacking, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(pt(&s, cub), (4, 4));
    assert!(s.has_keyword(cub, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    let c = s.characteristics(cub).unwrap();
    assert!(c.has_subtype("Angel") && c.has_subtype("Bear"));
}

/// Hexgold Slith: {E}{E} as it attacks gives first strike; combat damage to
/// a player gives it a counter.
#[test]
fn hexgold_slith_pays_for_first_strike_and_grows() {
    let s = pool_for(Scenario::new().hand(P0, &[HEXGOLD_SLITH]), P0, "{1}{W}").build();
    let s = resolve_top(&play(&s, P0, &HEXGOLD_SLITH, vec![]));
    assert_eq!(s.player(P0).energy(), 2);

    let mut s = Scenario::new().battlefield(P0, &[HEXGOLD_SLITH]).build();
    s.player_mut(P0).set_energy(2);
    let slith = bf(&s, P0, &HEXGOLD_SLITH);
    let s = resolve_top(&attack(&at_declare_attackers(&s), P0, &[slith], P1));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.has_keyword(slith, Keyword::FirstStrike));
    let s = settle(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(plus(&s, slith), 1);
}

/// Indebted Spirit (rulings): bestowed, its own afterlife and the enchanted
/// creature's each trigger when both are put into the graveyard together.
#[test]
fn indebted_spirit_gives_afterlife_to_both() {
    let (s, cub, aura) = bestow_on_bear(&INDEBTED_SPIRIT, "{2}{W}", &BEAR_CUB);
    assert_eq!(pt(&s, cub), (3, 3));
    let one = |s: &GameState, id: ObjectId, spirits: usize| {
        let s = Scenario::new()
            .card_in_hand(
                P0,
                instant(
                    "Test Smash",
                    TargetSpec::object(ObjectFilter::permanent()),
                    Effect::Destroy(Objects::Target(0)),
                ),
            )
            .add_to(s);
        let s = settle(&cast_named(&s, P0, "Test Smash", vec![Target::Object(id)]));
        assert_eq!(count_named(&s, P0, "Spirit Token"), spirits);
        s
    };
    // The Aura alone: its own afterlife (ruling), though it's no creature.
    one(&s, aura, 1);
    // The creature alone: the Aura becomes a creature again.
    let alone = one(&s, cub, 1);
    assert_eq!(pt(&alone, aura), (1, 1));
    // Both at once.
    let both = Scenario::new()
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-w-all"), "Test All", "{0}").spell(
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .add_to(&s);
    let both = settle(&cast_named(&both, P0, "Test All", vec![]));
    assert_eq!(count_named(&both, P0, "Spirit Token"), 2);
}

/// Inspired Inventor: each of its three modes.
#[test]
fn inspired_inventor_has_three_modes() {
    let s = pool_for(Scenario::new().hand(P0, &[INSPIRED_INVENTOR]), P0, "{2}{W}").build();
    let s = play(&s, P0, &INSPIRED_INVENTOR, vec![]);
    let inventor = bf(&s, P0, &INSPIRED_INVENTOR);
    let energy = resolve_top(&option(&s, P0, 0));
    assert_eq!(energy.player(P0).energy(), 3);
    let counter = choose_targets(&option(&s, P0, 1), P0, vec![Target::Object(inventor)]);
    assert_eq!(plus(&resolve_top(&counter), inventor), 1);
    let servo = resolve_top(&option(&s, P0, 2));
    let servo_id = servo.find_on_battlefield(P0, &token_ids::SERVO).unwrap();
    assert_eq!(pt(&servo, servo_id), (1, 1));
}

/// Jolted Awake: {E}{E}, then the card's mana value in energy to return it;
/// too little energy, or no target, and there's nothing to pay.
#[test]
fn jolted_awake_returns_a_card_for_its_mana_value() {
    let build = |energy: u32| {
        let mut s = Scenario::new()
            .hand(P0, &[JOLTED_AWAKE])
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT, SOL_RING, LIGHTNING_BOLT])
            .graveyard(P1, &[ORNITHOPTER])
            .mana(P0, ManaType::White, 1)
            .build();
        s.player_mut(P0).set_energy(energy);
        s
    };
    let s = build(0);
    let cast_at = |s: &GameState, targets: Vec<Target>| {
        try_cast(s, P0, &JOLTED_AWAKE, targets, Payment::from_pool())
    };
    let at = |s: &GameState, p: PlayerId, card: &OracleId| {
        vec![Target::Object(s.find_in_graveyard(p, card).unwrap())]
    };
    assert!(cast_at(&s, at(&s, P0, &LIGHTNING_BOLT)).is_err());
    assert!(cast_at(&s, at(&s, P1, &ORNITHOPTER)).is_err());

    let cub = resolve_top(&cast_at(&s, at(&s, P0, &BEAR_CUB)).unwrap());
    let declined = option(&cub, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let paid = option(&cub, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    bf(&paid, P0, &BEAR_CUB);

    // Four needed, two had.
    let giant = resolve_top(&cast_at(&s, at(&s, P0, &HILL_GIANT)).unwrap());
    assert!(giant.pending.is_none());
    assert_eq!(giant.player(P0).energy(), 2);
    assert!(giant.find_in_graveyard(P0, &HILL_GIANT).is_some());

    let ring = option(
        &resolve_top(&cast_at(&s, at(&s, P0, &SOL_RING)).unwrap()),
        P0,
        0,
    );
    assert_eq!(ring.player(P0).energy(), 1);
    bf(&ring, P0, &SOL_RING);

    let none = resolve_top(&cast_at(&s, vec![]).unwrap());
    assert!(none.pending.is_none(), "no card: {:?}", none.pending);
    assert_eq!(none.player(P0).energy(), 2);
}

/// Jolted Awake on a card with mana value 0: {0}{E} may still be paid.
#[test]
fn jolted_awake_returns_a_free_card() {
    let s = Scenario::new()
        .hand(P0, &[JOLTED_AWAKE])
        .graveyard(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = play(&s, P0, &JOLTED_AWAKE, vec![Target::Object(card)]);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    bf(&s, P0, &ORNITHOPTER);
    assert_eq!(s.player(P0).energy(), 2);
}

/// Mandibular Kite: living weapon makes a Phyrexian Germ wearing it.
#[test]
fn mandibular_kite_arrives_on_a_germ() {
    let (s, _) = cast_creature(&MANDIBULAR_KITE, "{W}");
    let germ = s
        .find_on_battlefield(P0, &token_ids::PHYREXIAN_GERM)
        .unwrap();
    assert_eq!(pt(&s, germ), (1, 1));
    assert!(s.has_keyword(germ, Keyword::Flying));
}

/// Metastatic Evangel: another nontoken creature of yours proliferates; a
/// token doesn't.
#[test]
fn metastatic_evangel_proliferates_for_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[METASTATIC_EVANGEL, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SAVANNAH_LIONS, RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 3)
        .build();
    let tokens = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert!(tokens.stack.is_empty());
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "which to proliferate");
}

/// Muster the Departed: populates at your end step only if a creature died
/// this turn.
#[test]
fn muster_the_departed_populates_after_a_death() {
    let build = |died: bool| {
        let s = pool_for(
            Scenario::new()
                .creature_died_this_turn(died)
                .hand(P0, &[MUSTER_THE_DEPARTED]),
            P0,
            "{2}{W}",
        )
        .build();
        let s = resolve_top(&play(&s, P0, &MUSTER_THE_DEPARTED, vec![]));
        assert_eq!(count_named(&s, P0, "Spirit Token"), 1);
        count_named(&through_end_step(&s), P0, "Spirit Token")
    };
    assert_eq!(build(false), 1);
    assert_eq!(build(true), 2);
}

/// Nyxborn Unicorn bestowed: the enchanted creature gets +2/+2 and mentors
/// an attacker with less power.
#[test]
fn nyxborn_unicorn_gives_mentor() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .hand(P0, &[NYXBORN_UNICORN]),
        P0,
        "{3}{W}",
    )
    .build();
    let (cub, lions) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SAVANNAH_LIONS));
    let s = cast_bestowed(&s, P0, &NYXBORN_UNICORN, cub);
    assert_eq!(pt(&s, cub), (4, 4));
    let s = attack(&at_declare_attackers(&s), P0, &[cub, lions], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!(plus(&s, lions), 1);
}

/// Ocelot Pride (rulings): no life gained, no trigger; with the Cat as the
/// tenth permanent the blessing comes in time, and each token that entered
/// this turn is copied, the older ones aren't.
#[test]
fn ocelot_pride_copies_this_turns_tokens() {
    let run = |plains: usize, gain: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[OCELOT_PRIDE])
            .battlefield(P0, &vec![PLAINS; plains])
            .hand(P0, &[RAISE_THE_ALARM])
            .mana(P0, ManaType::White, 2)
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-w-life"), "Test Life", "{0}")
                    .spell(vec![], Effect::gain_life(1)),
            )
            .build();
        // Two tokens, this turn.
        s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
        if gain {
            s = resolve_top(&cast_named(&s, P0, "Test Life", vec![]));
        }
        let s = through_end_step(&s);
        (
            count_named(&s, P0, "Cat Token"),
            count_named(&s, P0, "Soldier Token"),
            s.player(P0).citys_blessing,
        )
    };
    assert_eq!(run(6, false), (0, 2, false));
    assert_eq!(run(5, true), (1, 2, false), "nine permanents");
    assert_eq!(run(6, true), (2, 4, true), "the Cat is the tenth");
}

/// Ocelot Pride: a token from an earlier turn isn't copied, nor a nontoken
/// permanent of this turn.
#[test]
fn ocelot_pride_leaves_older_tokens_alone() {
    let soldier = CardDefinition::creature_token("Old", &[], &["Soldier"], 1, 1);
    let mut s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[OCELOT_PRIDE])
        .battlefield(P0, &vec![PLAINS; 9])
        .permanent(P0, soldier)
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-w-life"), "Test Life", "{0}")
                .spell(vec![], Effect::gain_life(1)),
        )
        .build();
    s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    s = resolve_top(&cast_named(&s, P0, "Test Life", vec![]));
    let s = through_end_step(&s);
    assert_eq!(count_named(&s, P0, "Cat Token"), 2);
    assert_eq!(count_named(&s, P0, "Old"), 1);
    assert_eq!(count_named(&s, P0, "Savannah Lions"), 1);
}

/// Pearl-Ear: enchantment spells have affinity for Auras (one an opponent's
/// permanent wears counts); an Aura spell draws only for a permanent that
/// was modified already (rulings).
#[test]
fn pearl_ear_discounts_enchantments_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PEARL_EAR_IMPERIAL_ADVISOR, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &PACIFISM, P1, &SAVANNAH_LIONS)
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .hand(P0, &[HOLY_STRENGTH, GLORIOUS_ANTHEM, MURDER])
        .unknown_library(P0, 3)
        .build();
    let with = |n: u32, w: u32| {
        Scenario::new()
            .mana(P0, ManaType::White, w)
            .mana(P0, ManaType::Colorless, n)
            .add_to(&s)
    };
    // {1}{W}{W} for {W}{W}: generic only.
    let anthem = |s: &GameState| try_cast(s, P0, &GLORIOUS_ANTHEM, vec![], Payment::from_pool());
    assert!(anthem(&with(0, 2)).is_ok());
    assert!(anthem(&with(1, 1)).is_err());
    let s = with(0, 1);
    let on = |id: ObjectId| {
        cast(
            &s,
            P0,
            &HOLY_STRENGTH,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    let hand = |s: &GameState| s.player(P0).hand.len();
    assert_eq!(on(bf(&s, P0, &HILL_GIANT)).stack.len(), 1, "not modified");
    assert_eq!(on(bf(&s, P1, &SAVANNAH_LIONS)).stack.len(), 1, "not yours");
    let drawn = on(bf(&s, P0, &BEAR_CUB));
    assert_eq!(drawn.stack.len(), 2);
    assert_eq!(hand(&resolve_top(&drawn)), hand(&drawn) + 1);
}

/// Phelia: the exiled card returns at the next end step under its owner's
/// control, and Phelia gets a counter only if that's you.
#[test]
fn phelia_blinks_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[PHELIA_EXUBERANT_SHEPHERD, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let phelia = bf(&s, P0, &PHELIA_EXUBERANT_SHEPHERD);
    let run = |on: Vec<Target>| {
        let s = attack(&s, P0, &[phelia], P1);
        let s = resolve_top(&choose_targets(&s, P0, on));
        (s.clone(), through_end_step(&s))
    };
    let (gone, back) = run(vec![Target::Object(bf(&s, P0, &BEAR_CUB))]);
    exiled(&gone, &BEAR_CUB);
    bf(&back, P0, &BEAR_CUB);
    assert_eq!(plus(&back, phelia), 1);
    let (gone, back) = run(vec![Target::Object(bf(&s, P1, &HILL_GIANT))]);
    exiled(&gone, &HILL_GIANT);
    bf(&back, P1, &HILL_GIANT);
    assert_eq!(plus(&back, phelia), 0);
    let (_, none) = run(vec![]);
    assert_eq!(plus(&none, phelia), 0);
}

/// Phelia: a token exiled never returns, so there's no counter; the card
/// returns even if Phelia is gone (rulings).
#[test]
fn phelia_and_what_doesnt_come_back() {
    let s = Scenario::new()
        .battlefield(P0, &[PHELIA_EXUBERANT_SHEPHERD, BEAR_CUB])
        .permanent(
            P0,
            CardDefinition::creature_token("Old", &[], &["Soldier"], 1, 1),
        )
        .card_in_hand(P0, kill())
        .step(Step::DeclareAttackers)
        .build();
    let phelia = bf(&s, P0, &PHELIA_EXUBERANT_SHEPHERD);
    let token = s.find_on_battlefield_named(P0, "Old").unwrap();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[phelia], P1);
    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(token)]));
    let t = through_end_step(&t);
    assert_eq!(count_named(&t, P0, "Old"), 0);
    assert_eq!(plus(&t, phelia), 0);

    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let t = resolve_top(&cast_named(
        &t,
        P0,
        "Test Kill",
        vec![Target::Object(phelia)],
    ));
    let t = through_end_step(&t);
    bf(&t, P0, &BEAR_CUB);
    let grave = t.find_in_graveyard(P0, &PHELIA_EXUBERANT_SHEPHERD).unwrap();
    assert_eq!(plus(&t, grave), 0);
}

/// Proud Pack-Rhino: a shield counter on any permanent, or proliferate.
#[test]
fn proud_pack_rhino_shields_or_proliferates() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .hand(P0, &[PROUD_PACK_RHINO]),
        P0,
        "{2}{W}",
    )
    .build();
    let ring = bf(&s, P0, &SOL_RING);
    let s = play(&s, P0, &PROUD_PACK_RHINO, vec![]);
    let s = choose_targets(&option(&s, P0, 0), P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(ring).unwrap().counter(&CounterKind::shield()), 1);
}

/// Rosecot Knight: an artifact or enchantment card to hand, or a counter if
/// none was taken.
#[test]
fn rosecot_knight_finds_a_card_or_grows() {
    let s = pool_for(
        Scenario::new().hand(P0, &[ROSECOT_KNIGHT]).library(
            P0,
            &[
                BEAR_CUB,
                SOL_RING,
                PACIFISM,
                SWAMP,
                SWAMP,
                SWAMP,
                ORNITHOPTER,
            ],
        ),
        P0,
        "{4}{W}",
    )
    .build();
    let s = resolve_top(&play(&s, P0, &ROSECOT_KNIGHT, vec![]));
    let knight = bf(&s, P0, &ROSECOT_KNIGHT);
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let not_a_creature = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bear],
    };
    assert!(apply(&s, not_a_creature, &ApplyFlags::NONE).is_err());
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let took = choose(&s, P0, vec![ring]);
    assert!(took.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(plus(&took, knight), 0);
    let none = choose(&s, P0, vec![]);
    assert_eq!(plus(&none, knight), 1);
    assert_eq!(none.player(P0).library.first(), s.player(P0).library.last());
}

/// Solstice Zealot: {T}, Pay {E}: tap target creature.
#[test]
fn solstice_zealot_taps_a_creature_for_energy() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SOLSTICE_ZEALOT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let tap =
        |s: &GameState| use_ability(s, P0, &SOLSTICE_ZEALOT, "{T}", vec![Target::Object(cub)]);
    assert!(tap(&s).is_err(), "no energy");
    s.player_mut(P0).set_energy(1);
    let s = resolve_top(&tap(&s).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert!(s.object(cub).unwrap().tapped);
}

/// Static Prison: exiles until it leaves, with {E}{E}; each of your first
/// main phases it costs {E} or is sacrificed, and the card returns.
#[test]
fn static_prison_costs_energy_to_keep() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[STATIC_PRISON])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
        "{W}",
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &STATIC_PRISON, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P0).energy(), 2);
    let next = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.active_player == P1);
        let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::PrecombatMain);
        resolve_top(&s)
    };
    let s = next(&s);
    let kept = option(&s, P0, 0);
    assert_eq!(kept.player(P0).energy(), 1);
    exiled(&kept, &HILL_GIANT);
    let gone = option(&s, P0, 1);
    assert!(gone.find_in_graveyard(P0, &STATIC_PRISON).is_some());
    bf(&gone, P1, &HILL_GIANT);
    // With no energy left there's no choice.
    let last = next(&option(&next(&kept), P0, 0));
    assert!(last.pending.is_none());
    bf(&last, P1, &HILL_GIANT);
}

/// Thraben Charm: twice your creatures in damage; an enchantment; the
/// graveyards of any number of target players.
#[test]
fn thraben_charm_modes() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .battlefield(P1, &[SERRA_ANGEL, GLORIOUS_ANTHEM])
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[MURDER])
            .hand(P0, &[THRABEN_CHARM]),
        P0,
        "{1}{W}",
    )
    .build();
    let mode = |targets: Vec<Target>, m: usize| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &THRABEN_CHARM,
            targets,
            Payment::from_pool(),
            Some(m),
        ))
    };
    let angel = bf(&s, P1, &SERRA_ANGEL);
    // 5/5 with the Anthem.
    let hurt = mode(vec![Target::Object(angel)], 0);
    assert_eq!(hurt.object(angel).unwrap().damage, 4);
    let broke = mode(vec![Target::Object(bf(&s, P1, &GLORIOUS_ANTHEM))], 1);
    assert!(broke.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    let one = mode(vec![Target::Player(P1)], 2);
    assert!(one.player(P1).graveyard.is_empty());
    assert!(one.find_in_graveyard(P0, &SHOCK).is_some());
    let both = mode(vec![Target::Player(P0), Target::Player(P1)], 2);
    assert!(both.player(P1).graveyard.is_empty());
    assert!(both.find_in_graveyard(P0, &SHOCK).is_none());
    mode(vec![], 2);
}

/// Voltstorm Angel: paying {E}{E} triggers a modal ability.
#[test]
fn voltstorm_angel_pays_for_a_mode() {
    let mut s = Scenario::new()
        .battlefield(P0, &[VOLTSTORM_ANGEL, BEAR_CUB])
        .build();
    s.player_mut(P0).set_energy(3);
    let (angel, cub) = (bf(&s, P0, &VOLTSTORM_ANGEL), bf(&s, P0, &BEAR_CUB));
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 1);
    let own = resolve_top(&option(&s, P0, 0));
    assert!(own.has_keyword(angel, Keyword::Vigilance));
    assert!(own.has_keyword(angel, Keyword::Lifelink));
    assert_eq!(pt(&own, cub), (2, 2));
    let team = resolve_top(&option(&s, P0, 1));
    assert_eq!((pt(&team, cub), pt(&team, angel)), ((3, 3), (4, 4)));
}

/// White Orchid Phantom (rulings): an indestructible land's controller still
/// searches; no basic land can be the target, and none need be chosen.
#[test]
fn white_orchid_phantom_trades_a_nonbasic_for_a_basic() {
    let run = |land: &OracleId| {
        let s = pool_for(
            Scenario::new()
                .battlefield(P1, &[land.clone(), PLAINS])
                .hand(P0, &[WHITE_ORCHID_PHANTOM])
                .library(P1, &[SWAMP, WASTELAND]),
            P0,
            "{W}{W}",
        )
        .build();
        let id = bf(&s, P1, land);
        let s = play(&s, P0, &WHITE_ORCHID_PHANTOM, vec![]);
        let basic = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bf(&s, P1, &PLAINS))],
        };
        assert!(apply(&s, basic, &ApplyFlags::NONE).is_err());
        let none = resolve_top(&choose_targets(&s, P0, vec![]));
        assert!(none.pending.is_none(), "{:?}", none.pending);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
        let s = choose(&option(&s, P1, 1), P1, vec![swamp]);
        assert!(s.object(bf(&s, P1, &SWAMP)).unwrap().tapped);
        s.find_on_battlefield(P1, land).is_some()
    };
    assert!(!run(&WASTELAND));
    assert!(run(&DARKSTEEL_CITADEL));
}

/// Wing It: +2/+2 until end of turn, a flying counter, scry 1.
#[test]
fn wing_it_gives_wings() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[WING_IT])
            .library(P0, &[SWAMP, PLAINS]),
        P0,
        "{1}{W}",
    )
    .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &WING_IT, vec![Target::Object(cub)]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(pt(&s, cub), (4, 4));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Wrath of the Skies: X energy, then the amount paid (from all you have) is
/// the bound; paying none still destroys what has mana value 0 (ruling).
#[test]
fn wrath_of_the_skies_destroys_up_to_the_energy_paid() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SOL_RING, PLAINS])
        .battlefield(P1, &[ORNITHOPTER, BEAR_CUB, GLORIOUS_ANTHEM, HILL_GIANT])
        .hand(P0, &[WRATH_OF_THE_SKIES])
        .mana(P0, ManaType::White, 3)
        .build();
    s.player_mut(P0).set_energy(2);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WRATH_OF_THE_SKIES,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 3);
    let left = |s: &GameState| {
        let n = |p| s.permanents_controlled_by(p).len();
        (n(P0), n(P1), s.player(P0).energy())
    };
    assert_eq!(left(&option(&s, P0, 0)), (1, 3, 2), "one: the Ring, the 0");
    assert_eq!(left(&option(&s, P0, 1)), (1, 2, 1), "two, not X");
    assert_eq!(left(&option(&s, P0, 2)), (1, 1, 0), "three");
    assert_eq!(left(&option(&s, P0, 3)), (2, 3, 3), "none");
}

/// Wrath of the Skies with X = 0 and no energy: nothing to pay, and mana
/// value 0 is still destroyed.
#[test]
fn wrath_of_the_skies_for_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, BEAR_CUB])
        .hand(P0, &[WRATH_OF_THE_SKIES])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WRATH_OF_THE_SKIES,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    bf(&s, P1, &BEAR_CUB);
}

/// Ajani, Nacatl Pariah: his Cat dying may turn him into the planeswalker;
/// his own death with it returns nothing.
#[test]
fn ajani_nacatl_pariah_avenges_his_cats() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER])
            .card_in_hand(P0, kill())
            .card_in_hand(P0, kill()),
        P0,
        "{1}{W}",
    )
    .build();
    let ajani_id = &AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER;
    let s = resolve_top(&play(&s, P0, ajani_id, vec![]));
    let cat = s
        .find_on_battlefield(P0, &token_ids::CAT_WARRIOR_2_1_WHITE)
        .unwrap();
    let ajani = bf(&s, P0, ajani_id);
    let s = resolve_top(&cast_named(&s, P0, "Test Kill", vec![Target::Object(cat)]));
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let stays = option(&asked, P0, 0);
    assert_eq!(bf(&stays, P0, ajani_id), ajani);
    let turned = option(&asked, P0, 1);
    let walker = bf(&turned, P0, ajani_id);
    assert_eq!(face_name(&turned, walker), "Ajani, Nacatl Avenger");
    let loyalty = |s: &GameState| s.object(walker).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty(&turned), 3);

    // Ajani dies in response: he stays in the graveyard.
    let dead = resolve_top(&cast_named(
        &s,
        P0,
        "Test Kill",
        vec![Target::Object(ajani)],
    ));
    let dead = resolve_top(&dead);
    let dead = if dead.pending.is_some() {
        option(&dead, P0, 1)
    } else {
        dead
    };
    assert!(dead.find_in_graveyard(P0, ajani_id).is_some());
    assert!(dead.find_on_battlefield(P0, ajani_id).is_none());
}

fn avenger(more: &[OracleId]) -> (GameState, ObjectId) {
    let ajani = AJANI_NACATL_PARIAH_AJANI_NACATL_AVENGER;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&ajani))
        .battlefield(P0, more)
        .counters(P0, &ajani, CounterKind::Loyalty, 1)
        .battlefield(
            P1,
            &[
                SOL_RING,
                BEAR_CUB,
                HILL_GIANT,
                GLORIOUS_ANTHEM,
                ORNITHOPTER,
                PLAINS,
            ],
        )
        .build();
    let id = bf(&s, P0, &ajani);
    (s, id)
}

/// Ajani, Nacatl Avenger's +2 and 0: the reflexive damage needs a red
/// permanent other than Ajani, as it triggers and as it resolves.
#[test]
fn ajani_nacatl_avenger_needs_another_red_permanent() {
    let (s, ajani) = avenger(&[SAVANNAH_LIONS, BEAR_CUB]);
    let use_it = |s: &GameState, ajani, text: &str| {
        let i = ability_index(s, ajani, text);
        resolve_top(&activate(s, P0, ajani, i, vec![], Payment::from_pool()).unwrap())
    };
    let up = use_it(&s, ajani, "+2");
    assert_eq!(plus(&up, bf(&up, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(plus(&up, bf(&up, P0, &BEAR_CUB)), 0);
    // He's red himself, but that doesn't count.
    let zero = use_it(&s, ajani, "0:");
    assert_eq!(count_named(&zero, P0, "Cat Warrior Token"), 1);
    assert!(zero.stack.is_empty() && zero.pending.is_none());

    let (s, ajani) = avenger(&[HILL_GIANT]);
    let s = use_it(&s, ajani, "0:");
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 18, "Giant and Cat");
    let without = Scenario::new().card_in_hand(P0, kill()).add_to(&s);
    let giant = bf(&without, P0, &HILL_GIANT);
    let without = settle(&cast_named(
        &without,
        P0,
        "Test Kill",
        vec![Target::Object(giant)],
    ));
    assert_eq!(without.player(P1).life, 20, "checked again");
}

/// Ajani, Nacatl Avenger (ruling): two Cat Warriors made, two reflexive
/// triggers.
#[test]
fn ajani_nacatl_avenger_triggers_for_each_cat() {
    let (s, ajani) = avenger(&[HILL_GIANT, DOUBLING_SEASON]);
    let i = ability_index(&s, ajani, "0:");
    let s = resolve_top(&activate(&s, P0, ajani, i, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(settle(&s).player(P1).life, 14, "three creatures, twice");
}

/// Ajani, Nacatl Avenger's −4 (rulings): only opponents, an artifact
/// creature may be both choices, lands stay, and each player's own choice.
#[test]
fn ajani_nacatl_avenger_leaves_one_of_each() {
    let (s, ajani) = avenger(&[SAVANNAH_LIONS, GLORIOUS_ANTHEM, BLOOD_MOON]);
    let i = ability_index(&s, ajani, "−4");
    let s = resolve_top(&activate(&s, P0, ajani, i, vec![], Payment::from_pool()).unwrap());
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = choose(&s, P1, vec![thopter]);
    let s = choose(&s, P1, vec![thopter]);
    assert!(s.pending.is_none(), "one enchantment: {:?}", s.pending);
    let mut left: Vec<String> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .map(|id| face_name(&s, id))
        .collect();
    left.sort();
    assert_eq!(left, ["Glorious Anthem", "Ornithopter", "Plains"]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3, "yours stay");
}

/// Razorgrass Ambush only hits a creature in combat; Razorgrass Field enters
/// tapped unless 3 life is paid.
#[test]
fn razorgrass_ambush_and_field() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RAZORGRASS_AMBUSH_RAZORGRASS_FIELD]),
        P0,
        "{1}{W}",
    )
    .build();
    let card = RAZORGRASS_AMBUSH_RAZORGRASS_FIELD;
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &card, giant, Payment::from_pool()).is_err());
    let id = s.find_in_hand(P0, &card).unwrap();
    let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let paid = option(&s, P0, 1);
    assert_eq!(paid.player(P0).life, 17);
    assert!(!paid.object(bf(&paid, P0, &card)).unwrap().tapped);
    let tapped = option(&s, P0, 0);
    assert_eq!(tapped.player(P0).life, 20);
    let field = bf(&tapped, P0, &card);
    assert!(tapped.object(field).unwrap().tapped);
    assert_eq!(face_name(&tapped, field), "Razorgrass Field");
}

/// Witch Enchanter: an artifact or enchantment an opponent controls.
#[test]
fn witch_enchanter_destroys_an_opponents_artifact() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
            .hand(P0, &[WITCH_ENCHANTER_WITCH_BLESSED_MEADOW]),
        P0,
        "{3}{W}",
    )
    .build();
    let s = play(&s, P0, &WITCH_ENCHANTER_WITCH_BLESSED_MEADOW, vec![]);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &SOL_RING))],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let theirs = Target::Object(bf(&s, P1, &SOL_RING));
    let s = resolve_top(&choose_targets(&s, P0, vec![theirs]));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Angel of the Ruins exiles up to two artifacts and/or enchantments, and
/// plainscycles.
#[test]
fn angel_of_the_ruins_exiles_two() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
            .hand(P0, &[ANGEL_OF_THE_RUINS]),
        P0,
        "{5}{W}{W}",
    )
    .build();
    let s = play(&s, P0, &ANGEL_OF_THE_RUINS, vec![]);
    let both = vec![
        Target::Object(bf(&s, P1, &SOL_RING)),
        Target::Object(bf(&s, P1, &GLORIOUS_ANTHEM)),
    ];
    let done = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!(done.exile.len(), 2);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty());
}

/// Distinguished Conjurer blinks another creature, whose return gains life.
#[test]
fn distinguished_conjurer_blinks_and_gains() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[DISTINGUISHED_CONJURER, BEAR_CUB]),
        P0,
        "{4}{W}",
    )
    .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let conjurer = bf(&s, P0, &DISTINGUISHED_CONJURER);
    let blink = |id| {
        use_ability(
            &s,
            P0,
            &DISTINGUISHED_CONJURER,
            "{4}{W}",
            vec![Target::Object(id)],
        )
    };
    assert!(blink(conjurer).is_err());
    let s = settle(&blink(cub).unwrap());
    assert_ne!(bf(&s, P0, &BEAR_CUB), cub, "a new object");
    assert_eq!(s.player(P0).life, 21);
}

/// Recruiter of the Guard finds a creature card with toughness 2 or less.
#[test]
fn recruiter_of_the_guard_finds_small_toughness() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RECRUITER_OF_THE_GUARD])
            .library(P0, &[HILL_GIANT, BEAR_CUB, SOL_RING]),
        P0,
        "{2}{W}",
    )
    .build();
    let s = resolve_top(&play(&s, P0, &RECRUITER_OF_THE_GUARD, vec![]));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let asked = option(&s, P0, 1);
    let big = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&asked, big, &ApplyFlags::NONE).is_err());
    let found = choose(&asked, P0, vec![cub]);
    assert!(found.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Sevinne's Reclamation: from the hand, one card; flashed back, a copy that
/// may take a new target, and the copy makes no copy (rulings).
#[test]
fn sevinnes_reclamation_copies_itself_from_the_graveyard() {
    let build = |hand: bool| {
        let mut b = Scenario::new().graveyard(P0, &[BEAR_CUB, SOL_RING, HILL_GIANT, SHOCK]);
        b = if hand {
            b.hand(P0, &[SEVINNES_RECLAMATION])
        } else {
            b.graveyard(P0, &[SEVINNES_RECLAMATION])
        };
        pool_for(b, P0, "{4}{W}").build()
    };
    let s = build(true);
    let at = |s: &GameState, card: &OracleId| {
        vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())]
    };
    for bad in [&HILL_GIANT, &SHOCK] {
        let t = at(&s, bad);
        assert!(try_cast(&s, P0, &SEVINNES_RECLAMATION, t, Payment::from_pool()).is_err());
    }
    let one = play(&s, P0, &SEVINNES_RECLAMATION, at(&s, &BEAR_CUB));
    bf(&one, P0, &BEAR_CUB);
    assert!(one.pending.is_none() && one.stack.is_empty());

    let s = build(false);
    let card = s.find_in_graveyard(P0, &SEVINNES_RECLAMATION).unwrap();
    let paid = alt(AlternativeCost::Flashback);
    let s = resolve_top(&cast_from(&s, P0, card, at(&s, &BEAR_CUB), paid).unwrap());
    bf(&s, P0, &BEAR_CUB);
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty());
    let s = option(&s, P0, 1);
    let ring = Target::Object(s.find_in_graveyard(P0, &SOL_RING).unwrap());
    let s = choose_targets(&s, P0, vec![ring]);
    let s = resolve_top(&s);
    bf(&s, P0, &SOL_RING);
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no copy of a copy"
    );
    exiled(&s, &SEVINNES_RECLAMATION);
}
