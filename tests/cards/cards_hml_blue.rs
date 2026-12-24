//! Behaviour tests for the blue Homelands (HML) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chain Stasis: tapping, untapping or neither is chosen on resolution by
/// the spell's controller; the creature's controller may then pay.
#[test]
fn chain_stasis_taps_then_may_be_copied() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_STASIS])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &CHAIN_STASIS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = option(&option(&resolve_top(&s), P0, 1), P0, 0);
    assert!(s.object(bears).unwrap().tapped);
    let s = option(&pay(&s, P1, Some(Payment::from_pool())), P1, 1);
    let s = choose_targets(&s, P1, vec![Target::Object(giant)]);
    // P1 now controls the spell, and taps nothing.
    let s = option(&resolve_top(&s), P1, 0);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(pay(&s, P0, None).stack.is_empty());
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

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Baki's Curse: 2 damage for each Aura on each creature.
#[test]
fn bakis_curse_counts_auras_on_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_STONE])
        .attached(P0, &SPECTRAL_SHIELD, P0, &AIR_ELEMENTAL)
        .attached(P0, &STONEHANDS, P0, &AIR_ELEMENTAL)
        .attached(P0, &SPECTRAL_SHIELD, P1, &WALL_OF_STONE)
        .hand(P0, &[BAKIS_CURSE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BAKIS_CURSE, vec![], Payment::from_pool()));
    let damage = |p, c: &OracleId| s.object(on(&s, p, c)).unwrap().damage;
    assert_eq!(damage(P0, &AIR_ELEMENTAL), 4);
    assert_eq!(damage(P0, &GRIZZLY_BEARS), 0);
    assert_eq!(damage(P1, &WALL_OF_STONE), 2);
}

/// Coral Reef: four polyp counters, two more for an Island; each, with a
/// blue creature tapped, a +0/+1 counter.
#[test]
fn coral_reef_grows_shells() {
    let s = Scenario::new()
        .hand(P0, &[CORAL_REEF])
        .battlefield(P0, &[ISLAND, AIR_ELEMENTAL, HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let two = Payment::from_pool().with_pool(vec![0, 1]);
    let s = resolve_top(&cast(&s, P0, &CORAL_REEF, vec![], two));
    let reef = on(&s, P0, &CORAL_REEF);
    let polyp = CounterKind::Named("polyp".into());
    let polyps = |s: &GameState| s.object(reef).unwrap().counters.get(&polyp).copied();
    assert_eq!(polyps(&s), Some(4));
    let i = ability_index(&s, reef, "Put two polyp");
    let island = Payment {
        additional: vec![AdditionalCost::Sacrifice(on(&s, P0, &ISLAND))],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, reef, i, vec![], island).unwrap());
    assert_eq!(polyps(&s), Some(6));
    let giant = on(&s, P0, &HILL_GIANT);
    let with = |tapped| {
        let cost = vec![AdditionalCost::Tap(vec![tapped])];
        activated(&s, P0, reef, "+0/+1", &[giant], cost)
    };
    assert!(with(giant).is_err());
    let s = resolve_top(&with(on(&s, P0, &AIR_ELEMENTAL)).unwrap());
    assert_eq!((size(&s, giant), polyps(&s)), ((3, 4), Some(5)));
}

/// Giant Albatross: {1}{U} as it dies, and each creature that damaged it is
/// destroyed unless 2 life is paid for it.
#[test]
fn giant_albatross_avenges_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_ALBATROSS, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let (bird, giant) = (on(&s, P0, &GIANT_ALBATROSS), on(&s, P1, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = block(&s, P0, bird, giant);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let islands = Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND));
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none() && declined.object(giant).is_some());
    let s = pay(&s, P0, Some(islands));
    let paid = pay(&s, P1, Some(Payment::default()));
    assert!(paid.object(giant).is_some() && paid.player(P1).life == 18);
    let s = pay(&s, P1, None);
    assert!(s.object(giant).is_none());
    on(&s, P1, &GRIZZLY_BEARS);
}

/// Jinx: the land is only the chosen type this turn.
#[test]
fn jinx_changes_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[JINX])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = on(&s, P1, &FOREST);
    let at = vec![Target::Object(forest)];
    let s = resolve_top(&cast(&s, P0, &JINX, at, Payment::from_pool()));
    let s = name(&s, P0, "Mountain");
    let subtypes = s.characteristics(forest).unwrap().subtypes;
    assert_eq!(subtypes, vec!["Mountain".to_string()]);
}

/// Marjhan: attacks only into Islands, untaps for a creature in your
/// upkeep, and shoots a grounded attacker for -1/-0.
#[test]
fn marjhan_is_a_costly_serpent() {
    for (land, can) in [(ISLAND, true), (FOREST, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[MARJHAN, ISLAND])
            .battlefield(P1, &[land])
            .step(Step::DeclareAttackers)
            .build();
        let marjhan = on(&s, P0, &MARJHAN);
        assert_eq!(try_declare_attack(&s, P0, &[marjhan], P1).is_ok(), can);
    }
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P0, &[MARJHAN])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let (marjhan, lions) = (on(&s, P0, &MARJHAN), on(&s, P1, &SAVANNAH_LIONS));
    let s = act(&attack(&s, P1, &[lions], P0), GameAction::pass(P1));
    let i = ability_index(&s, marjhan, "-1/-0");
    let islands = Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND));
    let at = vec![Target::Object(lions)];
    let s = resolve_top(&activate(&s, P0, marjhan, i, at, islands).unwrap());
    assert_eq!(size(&s, marjhan), (7, 8));
    assert!(s.object(lions).is_none());
}

/// Mystic Decree: no flying, no islandwalk, whichever way it's worded.
#[test]
fn mystic_decree_takes_flying_and_islandwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_DECREE, PALE_BEARS, AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let ids = [&PALE_BEARS, &AIR_ELEMENTAL].map(|c| on(&s, P0, c));
    let giant = on(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &ids, P1));
    for id in ids {
        assert!(try_declare_blocks(&s, P1, &[(giant, id)]).is_ok());
    }
}

/// Reveka doesn't untap during your next untap step.
#[test]
fn reveka_rests_after_her_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[REVEKA_WIZARD_SAVANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let reveka = on(&s, P0, &REVEKA_WIZARD_SAVANT);
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, reveka, 0, at, Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    let s = main(&s, 3);
    assert!(s.object(reveka).unwrap().tapped);
    assert!(!main(&s, 5).object(reveka).unwrap().tapped);
}

/// Sea Troll regenerates only after a fight with a blue creature.
#[test]
fn sea_troll_regenerates_against_blue() {
    for (blocker, can) in [(AIR_ELEMENTAL, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SEA_TROLL, ISLAND])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .step(Step::DeclareAttackers)
            .build();
        let (troll, blocker) = (on(&s, P0, &SEA_TROLL), on(&s, P1, &blocker));
        let s = to_declare_blockers(&attack(&s, P0, &[troll], P1));
        let s = block(&s, P1, blocker, troll);
        let i = ability_index(&s, troll, "Regenerate");
        let island = Payment::tap(&[on(&s, P0, &ISLAND)]);
        assert_eq!(activate(&s, P0, troll, i, vec![], island).is_ok(), can);
    }
}

/// Wall of Kelp makes 0/1 blue Plant Walls with defender named Kelp.
#[test]
fn wall_of_kelp_spreads() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_KELP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let wall = on(&s, P0, &WALL_OF_KELP);
    let s = resolve_top(&activated(&s, P0, wall, "Create", &[], vec![]).unwrap());
    let kelp = s.find_on_battlefield_named(P0, "Kelp").unwrap();
    assert_eq!(size(&s, kelp), (0, 1));
    assert!(s.has_keyword(kelp, Keyword::Defender));
}
