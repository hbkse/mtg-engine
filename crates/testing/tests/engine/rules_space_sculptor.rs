//! Space sculptor and sectors (rules 702.158, 704.5u).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::mechanics::sector::Sector;

use mtg_engine::*;

/// "Space sculptor. {0}: Creatures in each sector can be blocked this turn
/// only by creatures in the same sector. {0}: Destroy all creatures in the
/// sector of your choice. {0}, Sacrifice this: Destroy all creatures in the
/// sector of your choice."
fn sculptor() -> CardDefinition {
    let destroy =
        || Effect::in_sector_of_your_choice(|there| Effect::Destroy(Objects::Matching(there)));
    CardDefinition::enchantment(OracleId::new("test-sculptor"), "Test Sculptor", "{0}")
        .with_ability(Ability::space_sculptor())
        .with_ability(
            Ability::activated(vec![], vec![], Effect::blocked_only_in_the_same_sector())
                .with_text("block"),
        )
        .with_ability(Ability::activated(vec![], vec![], destroy()).with_text("destroy"))
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], destroy()).with_text("sacrifice"),
        )
}

fn asked(s: &GameState) -> (PlayerId, ObjectId) {
    assert_prompt_readable("sector", s);
    assert_prompt_from_catalog("sector", s);
    match &s.pending {
        Some(Decision::ChooseSector { player, object, .. }) => (*player, *object),
        other => panic!("no sector asked for: {other:?}"),
    }
}

fn assign(s: &GameState, sector: Sector) -> GameState {
    let (player, _) = asked(s);
    let i = Sector::ALL.iter().position(|o| *o == sector).unwrap();
    option(s, player, i)
}

fn sector(s: &GameState, id: ObjectId) -> Option<Sector> {
    s.object(id).unwrap().sector
}

fn there(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

/// Player 0 casts the sculptor.
fn cast_sculptor(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Sculptor").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

fn use_it(s: &GameState, text: &str) -> GameState {
    let source = s.find_on_battlefield_named(P0, "Test Sculptor").unwrap();
    activate(
        s,
        P0,
        source,
        ability_index(s, source, text),
        vec![],
        Payment::from_pool(),
    )
    .unwrap()
}

/// Rules 702.158c / 704.5u / 704.3: each creature without a sector gets one,
/// the players who control no permanent with space sculptor choosing first,
/// and all of them are given at once.
#[test]
fn players_without_a_sculptor_assign_first() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .card_in_hand(P0, sculptor())
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = cast_sculptor(&s);
    assert_eq!(asked(&s), (P1, theirs[0]));
    let s = assign(&s, Sector::Alpha);
    assert_eq!(asked(&s), (P1, theirs[1]));
    assert_eq!(sector(&s, theirs[0]), None, "all at once");
    let s = assign(&s, Sector::Beta);
    assert_eq!(asked(&s), (P0, mine));
    let s = assign(&s, Sector::Gamma);
    assert_eq!(s.pending, None);
    assert_eq!(sector(&s, theirs[0]), Some(Sector::Alpha));
    assert_eq!(sector(&s, theirs[1]), Some(Sector::Beta));
    assert_eq!(sector(&s, mine), Some(Sector::Gamma));
    assert_state_readable("sectors", &s);
    assert_log_from_catalog("sectors", &s);
    // Only creatures, and only those without one, are asked about.
    let forest = bf(&s, P0, &FOREST);
    assert_eq!(sector(&s, forest), None);
    // Rule 702.158b: kept as its controller changes.
    let s = give_away(&s, P0, mine);
    assert_eq!(s.object(mine).unwrap().controller, P1);
    assert_eq!(
        (s.pending.clone(), sector(&s, mine)),
        (None, Some(Sector::Gamma))
    );
}

/// A game with a sculptor, two creatures of player 0 in alpha and beta, and
/// one of player 1's in alpha and one in gamma.
fn divided(step: Step) -> (GameState, Vec<ObjectId>, Vec<ObjectId>) {
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .permanent(P0, sculptor())
        .card_in_hand(P0, sculptor())
        .step(step)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    for (id, sector) in [
        (mine[0], Sector::Alpha),
        (mine[1], Sector::Beta),
        (theirs[0], Sector::Alpha),
        (theirs[1], Sector::Gamma),
    ] {
        s.objects.get_mut(&id).unwrap().sector = Some(sector);
    }
    (s, mine, theirs)
}

/// Rule 702.158d: "each creature in the sector of your choice", chosen as
/// the ability resolves.
#[test]
fn the_sector_of_your_choice() {
    let (s, mine, theirs) = divided(Step::PrecombatMain);
    let s = resolve_top(&use_it(&s, "destroy"));
    assert_prompt_readable("sector", &s);
    assert_prompt_from_catalog("sector", &s);
    let alpha = option(&s, P0, 0);
    assert!(!there(&alpha, mine[0]) && !there(&alpha, theirs[0]));
    assert!(there(&alpha, mine[1]) && there(&alpha, theirs[1]));
    let gamma = option(&s, P0, 2);
    assert!(there(&gamma, mine[0]) && there(&gamma, theirs[0]) && there(&gamma, mine[1]));
    assert!(!there(&gamma, theirs[1]));
}

/// Rules 702.158d / 509.1b: only creatures in the same sector may block, this
/// turn, for as long as there are sectors.
#[test]
fn blocked_only_in_the_same_sector() {
    let (s, mine, theirs) = divided(Step::PrecombatMain);
    let blocks = |s: &GameState, blocker, attacker| {
        let s = attack(&to_declare_attackers(s), P0, &[mine[0], mine[1]], P1);
        let s = to_declare_blockers(&s);
        try_declare_blocks(&s, P1, &[(blocker, attacker)]).is_ok()
    };
    // The sectors themselves restrict nothing.
    assert!(blocks(&s, theirs[1], mine[0]));
    let s = resolve_top(&use_it(&s, "block"));
    assert!(blocks(&s, theirs[0], mine[0]), "alpha and alpha");
    assert!(!blocks(&s, theirs[1], mine[0]), "gamma and alpha");
    assert!(!blocks(&s, theirs[0], mine[1]), "alpha and beta");
    // Rule 702.158b: with no sculptor left there are no sectors.
    let s = resolve_top(&use_it(&s, "sacrifice"));
    let s = option(&s, P0, 1);
    assert_eq!(sector(&s, mine[0]), None);
    let s = attack(&to_declare_attackers(&s), P0, &[mine[0]], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs[1], mine[0])]).is_ok());
}

/// Rule 702.158b: the sectors last while an ability on the stack comes from
/// a permanent that had space sculptor, though it has left.
#[test]
fn sectors_last_while_the_sculptors_ability_is_on_the_stack() {
    let (s, mine, theirs) = divided(Step::PrecombatMain);
    let s = use_it(&s, "sacrifice");
    assert!(s.find_on_battlefield_named(P0, "Test Sculptor").is_none());
    assert_eq!(sector(&s, mine[0]), Some(Sector::Alpha));
    let s = option(&resolve_top(&s), P0, 0);
    assert!(!there(&s, mine[0]) && !there(&s, theirs[0]));
    assert_eq!(sector(&s, mine[1]), None, "none any more");
    assert_eq!(s.pending, None);
    // Rule 702.158c: a new sculptor asks again.
    let again = cast_sculptor(&s);
    assert!(matches!(asked(&again), (P1, id) if id == theirs[1]));
    let again = assign(&assign(&again, Sector::Alpha), Sector::Beta);
    assert_eq!(sector(&again, mine[1]), Some(Sector::Beta));
}
