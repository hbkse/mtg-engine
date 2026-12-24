//! Behaviour tests for the multicolored Worldwake (WWK) cards: each test
//! casts, attacks or triggers the card and checks the result against its
//! oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Novablast Wurm, Wrexial -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Novablast Wurm: whenever it attacks, destroy all other creatures (yours too),
/// before blockers are declared.
#[test]
fn novablast_wurm_destroys_every_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NOVABLAST_WURM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let wurm = bf(&s, P0, &NOVABLAST_WURM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[wurm], P1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &NOVABLAST_WURM).is_some());
}

/// Wrexial, the Risen Deep: islandwalk and swampwalk; on combat damage, cast an
/// instant or sorcery from that player's graveyard free, exiled afterwards.
#[test]
fn wrexial_casts_spells_from_the_opponents_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WREXIAL_THE_RISEN_DEEP])
        .battlefield(P1, &[SWAMP, GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let wrexial = bf(&s, P0, &WREXIAL_THE_RISEN_DEEP);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    assert!(s.has_keyword(wrexial, Keyword::Islandwalk));
    assert!(s.has_keyword(wrexial, Keyword::Swampwalk));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[wrexial], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: wrexial,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "swampwalk");
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => cast_from(&s, P0, cards[0], vec![Target::Player(P1)], free()).unwrap(),
        other => panic!("expected the free cast, got {other:?}"),
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 12, "5 combat damage and a free Bolt");
    assert!(
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none(),
        "exiled instead"
    );
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "not an instant or sorcery"
    );
}
