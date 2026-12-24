//! Behaviour tests for the white Arabian Nights (ARN) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "When this creature dies, destroy all creatures blocking or blocked by
/// it": judged as it last existed.
#[test]
fn abu_jafar_takes_what_it_blocked_with_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAW_WURM, GRIZZLY_BEARS])
        .battlefield(P1, &[ABU_JAFAR])
        .build();
    let (wurm, bears) = (bf(&s, P0, &CRAW_WURM), bf(&s, P0, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[wurm, bears], P1));
    let s = block(&s, P1, bf(&s, P1, &ABU_JAFAR), wurm);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn jihad_lasts_while_the_chosen_player_has_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[JIHAD, SHOCK])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &JIHAD, vec![], Payment::from_pool()));
    // The color: white, blue, black, red, green.
    let s = option(&s, P0, 4);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(2)));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![bears], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &JIHAD).is_none());
    assert_eq!(s.power(lions), Some(2));
}

/// Camel, attacking: no damage from Deserts to it or to the creatures in
/// its band; other attackers are dealt theirs.
#[test]
fn camel_keeps_its_band_from_deserts() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAMEL, BENALISH_HERO, GRIZZLY_BEARS, SUNTAIL_HAWK])
        .battlefield(P1, &[DESERT])
        .build();
    let [camel, hero, bears, hawk] =
        [&CAMEL, &BENALISH_HERO, &GRIZZLY_BEARS, &SUNTAIL_HAWK].map(|c| bf(&s, P0, c));
    let s = attack_banding(
        &s,
        P0,
        &[camel, hero, bears, hawk],
        &[&[camel, hero, bears]],
        P1,
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority == Some(P1)
    });
    let burn = |id: ObjectId| {
        let s = use_ability(&s, P1, &DESERT, "deals 1 damage", vec![Target::Object(id)]);
        let s = resolve_top(&s.unwrap());
        s.object(id)
            .filter(|o| o.is_on_battlefield())
            .is_none_or(|o| o.damage > 0)
    };
    assert_eq!(
        [camel, hero, bears, hawk].map(burn),
        [false, false, false, true]
    );
}

/// Camel's ruling: "It does prevent damage from animated Deserts in
/// combat." Not while it blocks: then it isn't attacking.
#[test]
fn camel_and_an_animated_desert() {
    let desert = CardDefinition::creature(
        OracleId::new("test-dune"),
        "Dune",
        "{0}",
        &["Elemental", "Desert"],
        3,
        3,
    )
    .also_type(CardType::Land);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAMEL])
        .permanent(P1, desert.clone())
        .build();
    let camel = bf(&s, P0, &CAMEL);
    let dune = s.find_on_battlefield_named(P1, "Dune").unwrap();
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[camel], P1)),
        P1,
        dune,
        camel,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P0, &CAMEL).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, desert)
        .battlefield(P1, &[CAMEL])
        .build();
    let dune = s.find_on_battlefield_named(P0, "Dune").unwrap();
    let camel = bf(&s, P1, &CAMEL);
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[dune], P1)),
        P1,
        camel,
        dune,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &CAMEL).is_none());
}
