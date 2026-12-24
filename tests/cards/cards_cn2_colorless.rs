//! Behaviour tests for the colorless cards of Conspiracy: Take the Crown
//! (CN2): each test plays the card and checks the result against its Oracle
//! text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Spy Kit: +1/+1 for the equipped creature, for {2}.
#[test]
fn spy_kit_pumps_the_equipped_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SPY_KIT, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &SPY_KIT, "Equip", vec![obj(bears)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (3, 3));
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.name, "Grizzly Bears");
    assert!(c.has_name("Grizzly Bears") && c.has_name("Hill Giant"));
    assert!(
        !c.has_name("Isamaru, Hound of Konda"),
        "a legendary creature"
    );
    assert!(!c.has_name("Sol Ring"), "not a creature card");
}

/// Spy Kit: it's among the creatures with the same name as any nonlegendary
/// creature (Bile Blight, rule 201.2a), and has the same name as each.
#[test]
fn spy_kit_shares_a_name_with_every_nonlegendary_creature() {
    let position = |target: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[BILE_BLIGHT])
            .battlefield(P1, &[HILL_GIANT, CRAW_WURM, ISAMARU_HOUND_OF_KONDA])
            .attached(P1, &SPY_KIT, P1, &CRAW_WURM)
            .build();
        let target = bf(&s, P1, target);
        let s = play(&s, P0, &BILE_BLIGHT, vec![obj(target)]);
        [&HILL_GIANT, &CRAW_WURM, &ISAMARU_HOUND_OF_KONDA]
            .map(|c| s.find_on_battlefield(P1, c).map(|id| pt(&s, id)))
    };
    // The Giant: the equipped Wurm (7/5) has its name too.
    assert_eq!(position(&HILL_GIANT), [None, Some((4, 2)), Some((2, 2))]);
    // The Wurm: every nonlegendary creature shares a name with it.
    assert_eq!(position(&CRAW_WURM), [None, Some((4, 2)), Some((2, 2))]);
    // Isamaru: legendary, so the Wurm doesn't have that name.
    let isamaru = position(&ISAMARU_HOUND_OF_KONDA);
    assert_eq!(isamaru, [Some((3, 3)), Some((7, 5)), None]);
}
