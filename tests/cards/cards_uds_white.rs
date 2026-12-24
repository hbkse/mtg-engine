//! Urza's Destiny (UDS): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// `player` casts `card` at `targets`, and everything resolves.
fn play_out(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Exiled as the ability resolves, for an enchantment, an Aura too; if the
/// card has left the graveyard, no search.
#[test]
fn academy_rector_finds_an_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ACADEMY_RECTOR])
        .library(P0, &[GLORIOUS_ANTHEM, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let rector = on(&s, P0, &ACADEMY_RECTOR);
    let anthem = s.player(P0).library[0];
    let s = play_out(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(rector)]);
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &ACADEMY_RECTOR).is_some());
    let s = option(&s, P0, 1);
    exiled(&s, &ACADEMY_RECTOR);
    let s = choose(&s, P0, vec![anthem]);
    on(&s, P0, &GLORIOUS_ANTHEM);
}

/// Each granted ability counts the counters on its own Aura, as the Aura
/// last was if it's gone.
#[test]
fn archery_training_counts_its_own_arrows() {
    let arrow = || CounterKind::Named("arrow".into());
    let s = Scenario::new()
        .battlefield(P1, &[PLAINS, PLAINS])
        .battlefield(P0, &[PRODIGAL_SORCERER, BEAR_CUB])
        .attached(P0, &ARCHERY_TRAINING, P0, &PRODIGAL_SORCERER)
        .counters(P0, &ARCHERY_TRAINING, arrow(), 3)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[DISENCHANT])
        .build();
    let tim = on(&s, P0, &PRODIGAL_SORCERER);
    let bear = on(&s, P0, &BEAR_CUB);
    let giant = on(&s, P1, &HILL_GIANT);
    let aura = on(&s, P0, &ARCHERY_TRAINING);
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, bear);
    let index = ability_index(&s, tim, "arrow");
    let s = activate(
        &s,
        P0,
        tim,
        index,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let kills = resolve_top(&s);
    assert!(kills.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = act(&s, GameAction::pass(P0));
    let lands: Vec<ObjectId> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| *id != giant)
        .collect();
    let s = lands.into_iter().fold(s, |s, land| {
        activate(&s, P1, land, 0, vec![], Payment::default()).unwrap()
    });
    let s = play_out(&s, P1, &DISENCHANT, vec![Target::Object(aura)]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Mana value as power and toughness; it isn't animated itself, and Auras
/// aren't.
#[test]
fn opalescence_animates_other_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[OPALESCENCE, MULTANIS_PRESENCE, BEAR_CUB])
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .battlefield(P1, &[SUBVERSION])
        .build();
    let theirs = on(&s, P1, &SUBVERSION);
    assert!(
        s.is_creature(theirs)
            && s.characteristics(theirs)
                .unwrap()
                .types
                .contains(&CardType::Enchantment)
    );
    assert_eq!(pt(&s, theirs), (5, 5));
    assert_eq!(pt(&s, on(&s, P0, &MULTANIS_PRESENCE)), (1, 1));
    assert!(!s.is_creature(on(&s, P0, &OPALESCENCE)));
    assert!(!s.is_creature(on(&s, P0, &HOLY_STRENGTH)));
}

/// It triggers without enchantments and doesn't check again.
#[test]
fn tethered_griffin_needs_an_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TETHERED_GRIFFIN, MULTANIS_PRESENCE])
        .hand(P0, &[DISENCHANT])
        .build();
    let it = on(&s, P0, &MULTANIS_PRESENCE);
    let s = play_out(&s, P0, &DISENCHANT, vec![Target::Object(it)]);
    assert!(s.find_in_graveyard(P0, &TETHERED_GRIFFIN).is_some());
}

/// The cards revealed count 2 each, and may be none.
#[test]
fn scent_of_jasmine_gains_for_each_white_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SCENT_OF_JASMINE, SERRA_ANGEL, DISENCHANT, BEAR_CUB])
        .build();
    let s = play_out(&s, P0, &SCENT_OF_JASMINE, vec![]);
    let hand = |c| s.find_in_hand(P0, c).unwrap();
    let white = vec![hand(&SERRA_ANGEL), hand(&DISENCHANT)];
    assert_eq!(choose(&s, P0, white).player(P0).life, 24);
    assert_eq!(choose(&s, P0, vec![]).player(P0).life, 20);
}
