//! Behaviour tests for the white Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Battle Screech: flashed back by tapping three white creatures, new ones
/// too.
#[test]
fn battle_screech_flashes_back_with_its_birds() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_SCREECH])
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &BATTLE_SCREECH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let tokens = ObjectFilter::creature().token(true);
    let birds = s.objects_matching(&tokens, P0, None);
    let card = s.find_in_graveyard(P0, &BATTLE_SCREECH).unwrap();
    let go = |third| {
        let paid = Payment {
            alternative: Some(AlternativeCost::Flashback),
            additional: vec![AdditionalCost::Tap(vec![birds[0], birds[1], third])],
            ..Payment::default()
        };
        cast_from(&s, P0, card, vec![], paid)
    };
    assert!(go(bears).is_err());
    let s = resolve_top(&go(lions).unwrap());
    assert_eq!(s.objects_matching(&tokens, P0, None).len(), 4);
    assert_eq!(s.exile.len(), 1);
}

/// Glory works from the graveyard only.
#[test]
fn glory_protects_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GLORY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = obj(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let white = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = activate_from_graveyard(&s, P0, &GLORY, "Choose a color", white);
    let s = option(&s, P0, 3);
    assert!(try_cast(&s, P0, &SHOCK, vec![bears], Payment::from_pool()).is_err());
}

/// The Phantoms: damage from two blockers at once removes one counter.
#[test]
fn phantom_nomad_loses_one_counter_for_damage_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTOM_NOMAD])
        .counters(P0, &PHANTOM_NOMAD, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let it = s.find_on_battlefield(P0, &PHANTOM_NOMAD).unwrap();
    let a = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[it], P1);
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(a, it), (b, it)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.power(it), Some(1));
}

/// Prismatic Strands: sources of the color, to anyone, later ones too.
#[test]
fn prismatic_strands_stops_a_color() {
    let s = Scenario::new()
        .hand(P0, &[PRISMATIC_STRANDS, SHOCK, SHOCK])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[WIND_DRAKE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let drake = s.find_on_battlefield(P1, &WIND_DRAKE).unwrap();
    let white = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&cast(&s, P0, &PRISMATIC_STRANDS, vec![], white));
    let s = option(&s, P0, 3);
    let one = || Payment::from_pool().with_pool(vec![0]);
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Player(P1)], one()));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(drake)], one()));
    assert!(s.find_on_battlefield(P1, &WIND_DRAKE).is_some());
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18, "only the green creature");
}

/// Pulsemage Advocate: three cards back to them, a creature to you.
#[test]
fn pulsemage_advocate_trades_three_cards_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PULSEMAGE_ADVOCATE])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[SHOCK, OPT, PONDER])
        .build();
    let it = s.find_on_battlefield(P0, &PULSEMAGE_ADVOCATE).unwrap();
    let mut targets: Vec<_> = s.player(P1).graveyard.iter().map(|c| obj(*c)).collect();
    targets.push(obj(s.find_in_graveyard(P0, &HILL_GIANT).unwrap()));
    let short = targets[1..].to_vec();
    assert!(activate(&s, P0, it, 0, short, Payment::default()).is_err());
    let s = activate(&s, P0, it, 0, targets, Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Spurnmage Advocate's ruling: both cards gone, the attacker still dies.
#[test]
fn spurnmage_advocate_destroys_without_the_cards() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SPURNMAGE_ADVOCATE, HILL_GIANT])
        .graveyard(P1, &[SHOCK, OPT])
        .hand(P0, &[COFFIN_PURGE, COFFIN_PURGE])
        .battlefield(P0, &[SWAMP, SWAMP])
        .build();
    let it = s.find_on_battlefield(P0, &SPURNMAGE_ADVOCATE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cards = s.player(P1).graveyard.clone();
    let swamps = s.objects_matching(&ObjectFilter::permanent().subtype("Swamp"), P0, None);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let targets = vec![obj(cards[0]), obj(cards[1]), obj(giant)];
    let mut s = activate(&s, P0, it, 0, targets, Payment::default()).unwrap();
    for (card, land) in cards.iter().zip(&swamps) {
        s = cast(
            &s,
            P0,
            &COFFIN_PURGE,
            vec![obj(*card)],
            Payment::tap(&[*land]),
        );
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Selfless Exorcist takes the card's power in damage.
#[test]
fn selfless_exorcist_is_hit_by_the_exiled_card() {
    for (card, dies) in [(GRIZZLY_BEARS, false), (AIR_ELEMENTAL, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SELFLESS_EXORCIST])
            .graveyard(P1, std::slice::from_ref(&card))
            .build();
        let it = s.find_on_battlefield(P0, &SELFLESS_EXORCIST).unwrap();
        let target = obj(s.find_in_graveyard(P1, &card).unwrap());
        let s = activate(&s, P0, it, 0, vec![target], Payment::default()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.exile.len(), 1);
        assert_eq!(
            s.find_on_battlefield(P0, &SELFLESS_EXORCIST).is_none(),
            dies
        );
    }
}

/// Shieldmage Advocate: all of the chosen source's damage to the target,
/// all turn.
#[test]
fn shieldmage_advocate_shields_from_one_source() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIELDMAGE_ADVOCATE, HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .build();
    let it = s.find_on_battlefield(P0, &SHIELDMAGE_ADVOCATE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let targets = vec![obj(card), Target::Player(P1)];
    let s = activate(&s, P0, it, 0, targets, Payment::default()).unwrap();
    let s = choose(&resolve_top(&s), P0, vec![giant]);
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
}

/// Solitary Confinement: no draw step, no damage, no targeting you.
#[test]
fn solitary_confinement_shuts_you_in() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SOLITARY_CONFINEMENT])
        .hand(P0, &[SHOCK, OPT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let at_you = vec![Target::Player(P0)];
    assert!(try_cast(&s, P1, &SHOCK, at_you, Payment::from_pool()).is_err());
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = choose(&resolve_top(&s), P0, vec![opt]);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &SOLITARY_CONFINEMENT).is_some());
}
