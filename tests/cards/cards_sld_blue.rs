use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Mathise, Surge Channeler: each result of the d20 for a spell with mana
/// value 3 or greater.
#[test]
fn mathise_rolls_for_a_card_each_a_card_or_a_copy() {
    let mut seen = [false; 3];
    for seed in 0..200 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[MATHISE_SURGE_CHANNELER])
            .hand(P0, &[LAVA_AXE])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = cast(
            &s,
            P0,
            &LAVA_AXE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let natural = s
            .history
            .this_turn
            .iter()
            .find_map(|e| match e {
                GameEvent::DieRolled { natural, .. } => Some(*natural),
                _ => None,
            })
            .expect("a roll");
        let hands = (s.player(P0).hand.len(), s.player(P1).hand.len());
        match natural {
            1..=9 => {
                seen[0] = true;
                assert_eq!(hands, (1, 1));
            }
            10..=19 => {
                seen[1] = true;
                assert_eq!(hands, (1, 0));
            }
            _ => {
                seen[2] = true;
                assert_eq!(hands, (0, 0));
                // New targets may be chosen for the copy: keep them.
                assert!(s.pending.is_some());
                let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
                assert_eq!(s.stack.len(), 2);
                assert_eq!(resolve_stack(&s).player(P1).life, 10);
            }
        }
        if seen == [true; 3] {
            return;
        }
    }
    panic!("not every result came up: {seen:?}");
}

/// Mathise: not for a spell with mana value 2 or less, nor a creature.
#[test]
fn mathise_ignores_cheap_and_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MATHISE_SURGE_CHANNELER])
        .hand(P0, &[LIGHTNING_BOLT, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1);
    let giant = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(giant.stack.len(), 1);
}

/// Reverend Mother Jessica: prowess twice, and her attack taps and goads a
/// creature with less power than hers.
#[test]
fn reverend_mother_jessica_taps_and_goads_a_weaker_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[REVEREND_MOTHER_JESSICA])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jessica = bf(&s, P0, &REVEREND_MOTHER_JESSICA);
    let bolt = vec![Target::Player(P1)];
    let pumped = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    assert_eq!(pt(&pumped, jessica), (4, 4));

    let (bears, elves) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &LLANOWAR_ELVES));
    let s = attack(&to_declare_attackers(&s), P0, &[jessica], P1);
    let at = |id| {
        let targets = vec![Target::Object(id)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(at(bears).is_err(), "equal power");
    let s = resolve_top(&at(elves).unwrap());
    assert!(s.object(elves).unwrap().tapped);
    assert_eq!(s.goaders(elves), vec![P0]);
}

/// Rose Noble: a Doctor spell or a creature spell with doctor's companion
/// draws a card; another creature spell doesn't. Ward {2}.
#[test]
fn rose_noble_draws_for_doctors_and_their_companions() {
    let doctor = CardDefinition::creature(
        OracleId::new("test-doctor"),
        "Test Doctor",
        "{0}",
        &["Time", "Lord", "Doctor"],
        1,
        1,
    );
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[ROSE_NOBLE])
        .hand(P0, &[ROSE_NOBLE, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .card_in_hand(P0, doctor)
        .unknown_library(P0, 5)
        .build();
    let triggers = |s: GameState| s.stack.len() - 1;
    let pay = Payment::from_pool;
    assert_eq!(triggers(cast(&s, P0, &ROSE_NOBLE, vec![], pay())), 1);
    assert_eq!(triggers(cast(&s, P0, &GRIZZLY_BEARS, vec![], pay())), 0);
    let card = s.find_in_hand_named(P0, "Test Doctor").unwrap();
    let t = cast_from(&s, P0, card, vec![], pay()).unwrap();
    let drawn = resolve_top(&t);
    assert_eq!(drawn.player(P0).hand.len(), s.player(P0).hand.len());

    let rose = bf(&s, P0, &ROSE_NOBLE);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(rose)], pay());
    assert!(matches!(
        resolve_top(&s).pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
}
