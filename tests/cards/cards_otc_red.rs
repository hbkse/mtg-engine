//! Behaviour tests for the red Outlaws of Thunder Junction Commander (OTC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn red(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Red, n)
}

fn on_battlefield_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).unwrap().controller == player
                && s.characteristics(*id).unwrap().name == name
        })
        .collect()
}

fn bolt(s: &GameState, target: Target) -> GameState {
    cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

/// Cataclysmic Prospecting: "deals X damage to each creature. For each mana
/// from a Desert spent to cast this spell, create a tapped Treasure token."
#[test]
fn cataclysmic_prospecting_counts_desert_mana() {
    let s = Scenario::new()
        .hand(P0, &[CATACLYSMIC_PROSPECTING])
        .battlefield(P0, &[DESERT, DESERT, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let mut lands = s.find_all_on_battlefield(P0, &DESERT);
    lands.extend(s.find_all_on_battlefield(P0, &MOUNTAIN));
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CATACLYSMIC_PROSPECTING,
        vec![],
        2,
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    let treasures = on_battlefield_named(&s, P0, "Treasure Token");
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| s.object(*t).unwrap().tapped));
}

/// Cataclysmic Prospecting with no mana from a Desert makes no Treasure.
#[test]
fn cataclysmic_prospecting_without_a_desert() {
    let s = red(3)
        .hand(P0, &[CATACLYSMIC_PROSPECTING])
        .battlefield(P0, &[DESERT, MEMNITE])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CATACLYSMIC_PROSPECTING,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
    assert!(on_battlefield_named(&s, P0, "Treasure Token").is_empty());
}

/// Crackling Spellslinger: "When this creature enters, if you cast it, the
/// next instant or sorcery spell you cast this turn has storm."
#[test]
fn crackling_spellslinger_gives_storm() {
    let s = red(7)
        .hand(
            P0,
            &[
                CRACKLING_SPELLSLINGER,
                MEMNITE,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &CRACKLING_SPELLSLINGER,
        vec![],
        Payment::from_pool(),
    ));
    // A creature spell doesn't use it up, and counts for storm.
    let s = play(&s, P0, &MEMNITE, vec![]);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(s.stack.len(), 2, "the storm trigger");
    let mut s = resolve_top(&s);
    // Two copies (the Spellslinger and Memnite), each with a new target or
    // the old one.
    while s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20 - 9);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(s.stack.len(), 1, "only the next one");
}

/// Crackling Spellslinger put onto the battlefield without being cast does
/// nothing.
#[test]
fn crackling_spellslinger_not_cast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[REANIMATE, LIGHTNING_BOLT])
        .graveyard(P0, &[CRACKLING_SPELLSLINGER])
        .build();
    let slinger = s.find_in_graveyard(P0, &CRACKLING_SPELLSLINGER).unwrap();
    let s = play(&s, P0, &REANIMATE, vec![Target::Object(slinger)]);
    bf(&s, P0, &CRACKLING_SPELLSLINGER);
    assert!(s.stack.is_empty());
    assert_eq!(bolt(&s, Target::Player(P1)).stack.len(), 1);
}

/// Dead Before Sunrise: "Until end of turn, outlaw creatures you control get
/// +1/+0 and gain '{T}: This creature deals damage equal to its power to
/// target creature.'"
#[test]
fn dead_before_sunrise_arms_your_outlaws() {
    let s = red(5)
        .hand(P0, &[DEAD_BEFORE_SUNRISE, LIGHTNING_BOLT])
        .battlefield(P0, &[KROVIKAN_SCOUNDREL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, KROVIKAN_SCOUNDREL])
        .build();
    let rogue = bf(&s, P0, &KROVIKAN_SCOUNDREL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &DEAD_BEFORE_SUNRISE, vec![]);
    assert_eq!(pt(&s, rogue), (3, 1));
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &KROVIKAN_SCOUNDREL)), (2, 1));
    assert!(s.abilities_of(bears).is_empty());
    let i = ability_index(&s, rogue, "deals damage equal to its power");
    let on_stack = activate(
        &s,
        P0,
        rogue,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&on_stack);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.object(rogue).unwrap().tapped);

    // It left the battlefield first: its power as it last existed there.
    let s = resolve_stack(&bolt(&on_stack, Target::Object(rogue)));
    assert!(s.find_on_battlefield(P0, &KROVIKAN_SCOUNDREL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Dead Before Sunrise lasts until end of turn.
#[test]
fn dead_before_sunrise_wears_off() {
    let s = red(4)
        .hand(P0, &[DEAD_BEFORE_SUNRISE])
        .battlefield(P0, &[KROVIKAN_SCOUNDREL])
        .unknown_library(P1, 3)
        .build();
    let rogue = bf(&s, P0, &KROVIKAN_SCOUNDREL);
    let s = play(&s, P0, &DEAD_BEFORE_SUNRISE, vec![]);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(pt(&s, rogue), (2, 1));
    assert!(s.abilities_of(rogue).is_empty());
}

/// Elemental Eruption: "Create a 4/4 red Dragon Elemental creature token with
/// flying and prowess. Storm".
#[test]
fn elemental_eruption_storms() {
    let s = red(7)
        .hand(P0, &[ELEMENTAL_ERUPTION, LIGHTNING_BOLT, MEMNITE])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let s = resolve_top(&bolt(&s, Target::Player(P1)));
    let s = cast(&s, P0, &ELEMENTAL_ERUPTION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "two copies");
    let s = resolve_stack(&s);
    let dragons = on_battlefield_named(&s, P0, "Dragon Elemental Token");
    assert_eq!(dragons.len(), 3);
    let c = s.characteristics(dragons[0]).unwrap();
    assert!(c.has_subtype("Dragon") && c.has_subtype("Elemental"));
    assert_eq!(pt(&s, dragons[0]), (4, 4));
    assert!(s.has_keyword(dragons[0], Keyword::Flying));
}

/// The Dragon Elemental token has prowess.
#[test]
fn elemental_eruptions_token_has_prowess() {
    let s = red(7)
        .hand(P0, &[ELEMENTAL_ERUPTION, LIGHTNING_BOLT])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ELEMENTAL_ERUPTION,
        vec![],
        Payment::from_pool(),
    ));
    let dragons = on_battlefield_named(&s, P0, "Dragon Elemental Token");
    assert_eq!(dragons.len(), 1, "nothing was cast before it");
    let s = resolve_top(&bolt(&s, Target::Player(P1)));
    assert_eq!(pt(&s, dragons[0]), (5, 5));
}

/// Embrace the Unknown: "Exile the top two cards of your library. Until the
/// end of your next turn, you may play those cards."
#[test]
fn embrace_the_unknown_plays_two_cards_until_your_next_turn_ends() {
    let s = red(4)
        .hand(P0, &[EMBRACE_THE_UNKNOWN])
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, FOREST, FOREST, FOREST])
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &EMBRACE_THE_UNKNOWN, vec![]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = exiled(&s, &MOUNTAIN);
    let now = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&now).player(P1).life, 17);
    // On your next turn: the land, then the Bolt with it.
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let next = act(&next, GameAction::play_land(P0, mountain).build());
    let land = bf(&next, P0, &MOUNTAIN);
    assert!(
        cast_from(
            &next,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[land])
        )
        .is_ok()
    );
    // Afterwards, neither.
    let late = advance_until(&next, |s| s.turn.number == 4 && s.priority == Some(P0));
    let land = bf(&late, P0, &MOUNTAIN);
    assert!(
        cast_from(
            &late,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[land])
        )
        .is_err()
    );
}

/// Embrace the Unknown: "Retrace".
#[test]
fn embrace_the_unknown_retraced() {
    let s = red(6)
        .graveyard(P0, &[EMBRACE_THE_UNKNOWN])
        .hand(P0, &[FOREST, MEMNITE])
        .unknown_library(P0, 5)
        .build();
    let spell = s.find_in_graveyard(P0, &EMBRACE_THE_UNKNOWN).unwrap();
    let discarding = |card: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, spell, vec![], discarding(&MEMNITE)).is_err());
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], discarding(&FOREST)).unwrap());
    assert_eq!(s.exile.len(), 2);
    assert!(
        s.find_in_graveyard(P0, &EMBRACE_THE_UNKNOWN).is_some(),
        "it can be retraced again"
    );
}

/// Pyretic Charge: "Discard your hand, then draw four cards. For each card
/// discarded this way, creatures you control get +1/+0 until end of turn."
#[test]
fn pyretic_charge_pumps_for_each_card_discarded() {
    let s = red(5)
        .hand(P0, &[PYRETIC_CHARGE, FOREST, FOREST, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .build();
    let s = play(&s, P0, &PYRETIC_CHARGE, vec![]);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 2));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Pyretic Charge plotted and cast with an empty hand draws four and pumps
/// nothing.
#[test]
fn pyretic_charge_plotted() {
    let s = red(4)
        .hand(P0, &[PYRETIC_CHARGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[MEMNITE, FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let card = s.find_in_hand(P0, &PYRETIC_CHARGE).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let card = exiled(&s, &PYRETIC_CHARGE);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    // The card drawn this turn is cast first.
    let s = play(&g.s, P0, &MEMNITE, vec![]);
    assert!(s.player(P0).hand.is_empty());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Smoldering Stagecoach: "power is equal to the number of instant and
/// sorcery cards in your graveyard. Whenever this Vehicle attacks, the next
/// instant spell and the next sorcery spell you cast this turn each have
/// cascade. Crew 2".
#[test]
fn smoldering_stagecoach_gives_one_instant_and_one_sorcery_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[SMOLDERING_STAGECOACH, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, DIVINATION])
        .graveyard(P0, &[DIVINATION, LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[DIVINATION])
        .library(P0, &[MEMNITE, HILL_GIANT, SOL_RING, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let coach = bf(&s, P0, &SMOLDERING_STAGECOACH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, coach, "Crew");
    let s = resolve_top(&activate(&s, P0, coach, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, coach), (2, 5));
    let s = to_declare_attackers(&s);
    let s = resolve_top(&attack(&s, P0, &[coach], P1));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let instant = |s: &GameState, land: ObjectId| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[land]),
        )
    };
    // The next instant: Lightning Bolt cascades into Memnite.
    let s = instant(&s, mountains[0]);
    assert_eq!(s.stack.len(), 2, "its cascade");
    let s = resolve_top(&s);
    let memnite = exiled(&s, &MEMNITE);
    let s = resolve_stack(&cast_from(&s, P0, memnite, vec![], free()).unwrap());
    bf(&s, P0, &MEMNITE);
    // The instant after it: no cascade.
    let s = instant(&s, mountains[1]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    // The next sorcery still has it: Divination (3) passes Hill Giant (4)
    // and finds Sol Ring.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let island = bf(&s, P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &DIVINATION,
        vec![],
        Payment::tap(&[island, mountains[2], mountains[3]]),
    );
    assert_eq!(s.stack.len(), 2, "its cascade");
    let s = resolve_top(&s);
    let ring = exiled(&s, &SOL_RING);
    let s = resolve_stack(&cast_from(&s, P0, ring, vec![], free()).unwrap());
    bf(&s, P0, &SOL_RING);
}
