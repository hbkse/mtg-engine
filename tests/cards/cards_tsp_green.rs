//! Behaviour tests for the green Time Spiral (TSP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The Asp hits P1 in combat; returns the state after combat damage.
fn asp_connects(asp: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(asp))
        .battlefield(P1, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_on_battlefield(P0, asp).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    resolve_top(&s)
}

/// Glass Asp: "Whenever this creature deals combat damage to a player,
/// that player loses 2 life at the beginning of their next draw step
/// unless they pay {2} before that step." Unpaid, they lose 2 at their
/// draw step.
#[test]
fn glass_asp_unpaid_loses_two_at_their_draw_step() {
    let s = asp_connects(&GLASS_ASP);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(queries::special_actions(&s, P1).len(), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    assert_eq!(s.turn.step, Step::Draw);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(queries::special_actions(&s, P1).is_empty());
}

/// Glass Asp: paying {2} before the draw step (a special action, any time
/// they have priority: here in their upkeep) stops it.
#[test]
fn glass_asp_paid_in_upkeep_stops_the_loss() {
    let s = asp_connects(&GLASS_ASP);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P1)
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let index = queries::special_actions(&s, P1)[0].index;
    let s = act(
        &s,
        GameAction::TakeSpecialAction {
            player: P1,
            index,
            payment: Payment::tap(&forests),
        },
    );
    assert!(s.delayed_triggers.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
}

/// Wurmcalling: X = 3 makes a 3/3 Wurm; with buyback it returns to hand.
#[test]
fn wurmcalling_makes_an_x_x_wurm_with_buyback() {
    let s = Scenario::new()
        .hand(P0, &[WURMCALLING])
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s.find_in_hand(P0, &WURMCALLING).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment {
                additional: vec![AdditionalCost::Buyback],
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let wurm = s
        .permanents()
        .find(|o| o.card.name == "Wurm Token")
        .unwrap()
        .id;
    assert_eq!(s.power(wurm), Some(3));
    assert_eq!(s.toughness(wurm), Some(3));
    assert!(s.find_in_hand(P0, &WURMCALLING).is_some());
}

// ----- Time Spiral green: Aether Web to Scarwood Treefolk -----

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Aether Web: flash; enchanted creature gets +1/+1, has reach, and can
/// block creatures with shadow (ruling: and creatures without it).
#[test]
fn aether_web_gives_reach_and_blocks_shadow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRONGHOLD_RATS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .attached(P1, &AETHER_WEB, P1, &GRIZZLY_BEARS)
        .build();
    let rats = bf(&s, P0, &STRONGHOLD_RATS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let webbed = bears
        .iter()
        .copied()
        .find(|b| s.has_keyword(*b, Keyword::Reach))
        .expect("one bear has reach");
    let plain = bears.iter().copied().find(|b| *b != webbed).unwrap();
    assert_eq!((s.power(webbed), s.toughness(webbed)), (Some(3), Some(3)));
    let s = to_declare_blockers(&attack(&s, P0, &[rats, giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(plain, rats)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(webbed, giant)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(webbed, rats)]).is_ok());
}

/// Aether Web: flash.
#[test]
fn aether_web_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[AETHER_WEB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &AETHER_WEB,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
}

/// Ashcoat Bear: flash.
#[test]
fn ashcoat_bear_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ASHCOAT_BEAR])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &ASHCOAT_BEAR, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &ASHCOAT_BEAR).is_some());
}

/// Aspect of Mongoose: enchanted creature has shroud, and the Aura returns
/// to hand when it goes to a graveyard from the battlefield.
#[test]
fn aspect_of_mongoose_gives_shroud_and_returns_to_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ASPECT_OF_MONGOOSE, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK, SULFUROUS_BLAST])
        .mana(P1, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "shroud"
    );
    let s = settle(&cast(
        &s,
        P1,
        &SULFUROUS_BLAST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_none());
    assert!(s.find_in_hand(P0, &ASPECT_OF_MONGOOSE).is_some());
}

/// Chameleon Blur: prevent all damage creatures would deal to players this
/// turn; damage from non-creature sources still hurts.
#[test]
fn chameleon_blur_stops_creature_damage_to_players() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CHAMELEON_BLUR, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &CHAMELEON_BLUR, vec![], Payment::from_pool()));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18, "Shock is not a creature");
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 18, "bears' damage prevented");
}

/// Durkwood Baloth: suspend 5—{G}.
#[test]
fn durkwood_baloth_is_suspended_for_g() {
    let s = Scenario::new()
        .hand(P0, &[DURKWOOD_BALOTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &DURKWOOD_BALOTH).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{G}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &DURKWOOD_BALOTH);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 5);
}

/// Durkwood Tracker: "{1}{G}, {T}: it deals damage equal to its power to
/// target attacking creature. That creature deals damage equal to its power
/// to this creature."; only an attacking creature can be targeted.
#[test]
fn durkwood_tracker_fights_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DURKWOOD_TRACKER])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tracker = bf(&s, P0, &DURKWOOD_TRACKER);
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears[0]], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, tracker, "attacking creature");
    assert!(
        activate(
            &s,
            P0,
            tracker,
            i,
            vec![Target::Object(bears[1])],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            tracker,
            i,
            vec![Target::Object(bears[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears[0]).is_none(), "4 damage kills the 2/2");
    assert_eq!(s.object(tracker).unwrap().damage, 2);
}

/// Fungus Sliver: all Slivers get "Whenever this creature is dealt damage,
/// put a +1/+1 counter on it" (the opponent's too, if it survives).
#[test]
fn fungus_sliver_grows_slivers_that_survive_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNGUS_SLIVER, MIGHT_SLIVER])
        .battlefield(P1, &[GEMHIDE_SLIVER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = bf(&s, P1, &GEMHIDE_SLIVER);
    assert_eq!(s.power(theirs), Some(3));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(theirs), Some(4), "survived and got a counter");
}

/// Gemhide Sliver: all Slivers have "{T}: Add one mana of any color."
#[test]
fn gemhide_sliver_lets_every_sliver_tap_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[GEMHIDE_SLIVER])
        .battlefield(P1, &[MIGHT_SLIVER])
        .active_player(P1)
        .build();
    let theirs = bf(&s, P1, &MIGHT_SLIVER);
    let chars = s.characteristics(theirs).unwrap();
    let i = (0..chars.abilities.len())
        .find(|i| {
            matches!(
                chars.abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .expect("a granted mana ability");
    let s = activate_for_mana(&s, P1, theirs, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(theirs).unwrap().tapped);
}

/// Greenseeker: "{G}, {T}, Discard a card: Search your library for a basic
/// land card, reveal it, put it into your hand, then shuffle."
#[test]
fn greenseeker_fetches_a_basic_land_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENSEEKER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let seeker = bf(&s, P0, &GREENSEEKER);
    let discard = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, seeker, "Search your library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seeker,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("search: {:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "only basic lands");
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Havenwood Wurm: flash and trample.
#[test]
fn havenwood_wurm_has_flash_and_trample() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[HAVENWOOD_WURM])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &HAVENWOOD_WURM, vec![], Payment::from_pool()));
    let wurm = bf(&s, P0, &HAVENWOOD_WURM);
    assert!(s.has_keyword(wurm, Keyword::Trample));
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(5), Some(6)));
}

/// Herd Gnarr: whenever another creature you control enters, +2/+2 until
/// end of turn; an opponent's creature doesn't count.
#[test]
fn herd_gnarr_grows_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[HERD_GNARR])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[ASHCOAT_BEAR])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let gnarr = bf(&s, P0, &HERD_GNARR);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &ASHCOAT_BEAR, vec![], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(
        (s.power(gnarr), s.toughness(gnarr)),
        (Some(4), Some(4)),
        "once, for P0's own Bears only"
    );
}

/// Hypergenesis: no mana cost; suspend 3—{1}{G}{G}.
#[test]
fn hypergenesis_is_suspended() {
    let s = Scenario::new()
        .hand(P0, &[HYPERGENESIS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &HYPERGENESIS).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{1}{G}{G}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &HYPERGENESIS);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 3);
}

/// Answers every ChooseObjects with `policy(player, round-of-that-player,
/// candidates)` until the stack is empty.
fn drive(
    s: &GameState,
    mut policy: impl FnMut(PlayerId, &[ObjectId]) -> Vec<ObjectId>,
) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => {
                let picks = policy(*player, candidates);
                s = choose(&s, *player, picks);
            }
            Some(other) => panic!("unexpected decision: {other:?}"),
            None if !s.stack.is_empty() => s = resolve_top(&s),
            None => break,
        }
    }
    s
}

/// Hypergenesis: starting with you, each player may put an artifact,
/// creature, enchantment or land card from their hand onto the battlefield;
/// repeat until no one does. Only those types are offered.
#[test]
fn hypergenesis_puts_cards_until_nobody_does() {
    let s = Scenario::new()
        .hand(P0, &[HYPERGENESIS, GRIZZLY_BEARS, FOREST, SHOCK])
        .hand(P1, &[HILL_GIANT, ISLAND, SOL_RING])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &HYPERGENESIS).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut turn = s.turn.number;
    for _ in 0..3 {
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        turn = s.turn.number;
        s = resolve_top(&s);
    }
    s = resolve_top(&s);
    let hyper = exiled(&s, &HYPERGENESIS);
    let s = cast_from(&s, P0, hyper, vec![], free()).unwrap();
    // Each player takes the first candidate offered while there is one.
    let s = drive(&s, |_, c| c.iter().copied().take(1).collect());
    for (p, card) in [
        (P0, GRIZZLY_BEARS),
        (P0, FOREST),
        (P1, HILL_GIANT),
        (P1, ISLAND),
        (P1, SOL_RING),
    ] {
        assert!(s.find_on_battlefield(p, &card).is_some(), "{card}");
    }
    assert!(s.find_in_hand(P0, &SHOCK).is_some(), "an instant stays");
}

/// Hypergenesis (ruling): a player who declines in one pass may still put a
/// card in the next pass if someone else put one; the process ends only when
/// nobody puts a card in a whole pass.
#[test]
fn hypergenesis_continues_after_one_player_declines() {
    let s = Scenario::new()
        .hand(P0, &[HYPERGENESIS, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &HYPERGENESIS).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut turn = s.turn.number;
    for _ in 0..3 {
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        turn = s.turn.number;
        s = resolve_top(&s);
    }
    s = resolve_top(&s);
    let hyper = exiled(&s, &HYPERGENESIS);
    let s = cast_from(&s, P0, hyper, vec![], free()).unwrap();
    // P0 declines the first offer only; everyone else takes what's offered.
    let mut declined = false;
    let s = drive(&s, |p, c| {
        if p == P0 && !declined {
            declined = true;
            vec![]
        } else {
            c.iter().copied().take(1).collect()
        }
    });
    assert!(declined);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "P0 put it in a later pass"
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Krosan Grip: split second; destroy target artifact or enchantment.
#[test]
fn krosan_grip_destroys_an_artifact_with_split_second() {
    let s = Scenario::new()
        .hand(P0, &[KROSAN_GRIP])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &KROSAN_GRIP,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &KROSAN_GRIP,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&s);
    assert!(s.object(ring).is_none());
}

/// Magus of the Candelabra: "{X}, {T}: Untap X target lands."
#[test]
fn magus_of_the_candelabra_untaps_x_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_CANDELABRA])
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_CANDELABRA);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, magus, "Untap X target lands");
    assert!(
        activate_x(
            &s,
            P0,
            magus,
            i,
            vec![Target::Object(forests[0])],
            Payment::from_pool(),
            2
        )
        .is_err(),
        "X = 2 needs two targets"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            magus,
            i,
            vec![Target::Object(forests[0]), Target::Object(forests[1])],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(!s.object(forests[0]).unwrap().tapped);
    assert!(!s.object(forests[1]).unwrap().tapped);
    assert!(s.object(forests[2]).unwrap().tapped);
}

/// Might of Old Krosa: +4/+4 when cast in your main phase, +2/+2 otherwise.
#[test]
fn might_of_old_krosa_pumps_more_in_your_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MIGHT_OF_OLD_KROSA])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MIGHT_OF_OLD_KROSA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MIGHT_OF_OLD_KROSA])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &MIGHT_OF_OLD_KROSA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Might Sliver: all Sliver creatures get +2/+2, the opponent's too.
#[test]
fn might_sliver_pumps_every_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHT_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[GEMHIDE_SLIVER])
        .build();
    let me = bf(&s, P0, &MIGHT_SLIVER);
    let theirs = bf(&s, P1, &GEMHIDE_SLIVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(4)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(3), Some(3)));
    assert_eq!(s.power(bears), Some(2));
}

/// Molder: destroy target artifact or enchantment with mana value X (it
/// can't be regenerated) and gain X life; a different mana value is illegal.
#[test]
fn molder_matches_mana_value_x_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[MOLDER])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &MOLDER).unwrap();
    let cast_x_at = |x: u32, t: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(t)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x_at(2, ring).is_err(), "Sol Ring's mana value is 1");
    assert!(
        cast_x_at(1, bears).is_err(),
        "not an artifact or enchantment"
    );
    let after = settle(&cast_x_at(1, ring).unwrap());
    assert!(after.object(ring).is_none());
    assert_eq!(after.player(P0).life, 21);
}

/// Mwonvuli Acid-Moss: destroy target land, then search for a Forest card
/// and put it onto the battlefield tapped.
#[test]
fn mwonvuli_acid_moss_trades_a_land_for_a_forest() {
    let s = Scenario::new()
        .hand(P0, &[MWONVULI_ACID_MOSS])
        .battlefield(P1, &[ISLAND])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let island = bf(&s, P1, &ISLAND);
    let s = settle(&cast(
        &s,
        P0,
        &MWONVULI_ACID_MOSS,
        vec![Target::Object(island)],
        Payment::from_pool(),
    ));
    assert!(s.object(island).is_none());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let f = bf(&s, P0, &FOREST);
    assert!(s.object(f).unwrap().tapped);
}

/// Nantuko Shaman: when it enters, if you control no tapped lands, draw a
/// card; with a tapped land the ability doesn't trigger. Suspend 1.
#[test]
fn nantuko_shaman_draws_only_with_no_tapped_lands() {
    let build = |tapped: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[NANTUKO_SHAMAN])
            .library(P0, &[FOREST; 3])
            .mana(P0, ManaType::Green, 3);
        sc = if tapped {
            sc.battlefield_tapped(P0, &[FOREST])
        } else {
            sc.battlefield(P0, &[FOREST])
        };
        let s = sc.build();
        settle(&cast(&s, P0, &NANTUKO_SHAMAN, vec![], Payment::from_pool()))
    };
    assert_eq!(build(false).player(P0).hand.len(), 1);
    assert!(build(true).player(P0).hand.is_empty());
}

/// Nantuko Shaman: suspend 1—{2}{G}{G}.
#[test]
fn nantuko_shaman_can_be_suspended() {
    let s = Scenario::new()
        .hand(P0, &[NANTUKO_SHAMAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &NANTUKO_SHAMAN).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{2}{G}{G}")
    );
}

/// Pendelhaven Elder: "{T}: Each 1/1 creature you control gets +1/+2 until
/// end of turn" (only 1/1s, only yours).
#[test]
fn pendelhaven_elder_pumps_each_one_one() {
    let s = Scenario::new()
        .battlefield(P0, &[PENDELHAVEN_ELDER, MOGG_WAR_MARSHAL, GRIZZLY_BEARS])
        .battlefield(P1, &[MOGG_WAR_MARSHAL])
        .build();
    let elder = bf(&s, P0, &PENDELHAVEN_ELDER);
    let marshal = bf(&s, P0, &MOGG_WAR_MARSHAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &MOGG_WAR_MARSHAL);
    let i = ability_index(&s, elder, "Each 1/1 creature");
    let s = resolve_top(&activate(&s, P0, elder, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(marshal), s.toughness(marshal)), (Some(2), Some(3)));
    assert_eq!((s.power(elder), s.toughness(elder)), (Some(2), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
}

/// Penumbra Spider: reach; when it dies, create a 2/4 black Spider token
/// with reach.
#[test]
fn penumbra_spider_leaves_a_spider_token() {
    let s = Scenario::new()
        .battlefield(P0, &[PENUMBRA_SPIDER])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let spider = bf(&s, P0, &PENUMBRA_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Reach));
    let mut s = s;
    for _ in 0..2 {
        s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(spider)],
            Payment::from_pool(),
        ));
    }
    assert!(s.find_in_graveyard(P0, &PENUMBRA_SPIDER).is_some());
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|b| s.object(*b).is_some_and(|o| o.card.is_token))
        .expect("a token");
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(4)));
    assert!(s.has_keyword(token, Keyword::Reach));
}

/// Phantom Wurm: enters with four +1/+1 counters (2/0 base: 6/4); damage to
/// it is prevented and a counter is removed.
#[test]
fn phantom_wurm_prevents_damage_and_loses_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[PHANTOM_WURM, SHOCK])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(&s, P0, &PHANTOM_WURM, vec![], Payment::from_pool()));
    let wurm = bf(&s, P0, &PHANTOM_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(6), Some(4)));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wurm).unwrap().damage, 0, "prevented");
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(5), Some(3)));
}

/// Primal Forcemage: whenever another creature you control enters, that
/// creature gets +3/+3 until end of turn (not the opponent's).
#[test]
fn primal_forcemage_pumps_the_entering_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_FORCEMAGE])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[ASHCOAT_BEAR])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let forcemage = bf(&s, P0, &PRIMAL_FORCEMAGE);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &ASHCOAT_BEAR, vec![], Payment::from_pool());
    let s = settle(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let theirs = bf(&s, P1, &ASHCOAT_BEAR);
    assert_eq!(s.power(theirs), Some(2));
    assert_eq!(s.power(forcemage), Some(2));
}

/// Savage Thallid: a spore counter each upkeep.
#[test]
fn savage_thallid_gets_a_spore_counter_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVAGE_THALLID])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let thallid = bf(&s, P0, &SAVAGE_THALLID);
    assert_eq!(
        s.object(thallid)
            .unwrap()
            .counter(&CounterKind::Named("spore".into())),
        1
    );
}

/// Savage Thallid: remove three spore counters: a Saproling; sacrifice a
/// Saproling: regenerate target Fungus (here itself, against a Shock).
#[test]
fn savage_thallid_makes_saprolings_and_regenerates_fungi() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVAGE_THALLID])
        .counters(P0, &SAVAGE_THALLID, CounterKind::Named("spore".into()), 3)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thallid = bf(&s, P0, &SAVAGE_THALLID);
    let make = ability_index(&s, thallid, "Create a 1/1 green Saproling");
    let regen = ability_index(&s, thallid, "Regenerate target Fungus");
    assert!(
        activate(
            &s,
            P0,
            thallid,
            regen,
            vec![Target::Object(thallid)],
            Payment::default()
        )
        .is_err(),
        "no Saproling to sacrifice yet"
    );
    let s = resolve_top(&activate(&s, P0, thallid, make, vec![], Payment::default()).unwrap());
    assert_eq!(
        s.object(thallid)
            .unwrap()
            .counter(&CounterKind::Named("spore".into())),
        0
    );
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .expect("a Saproling");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            thallid,
            regen,
            vec![Target::Object(thallid)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(thallid)],
        Payment::from_pool(),
    ));
    let thallid = bf(&s, P0, &SAVAGE_THALLID);
    assert!(s.object(thallid).unwrap().tapped, "regenerated");
}

/// Scarwood Treefolk: enters tapped.
#[test]
fn scarwood_treefolk_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[SCARWOOD_TREEFOLK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SCARWOOD_TREEFOLK,
        vec![],
        Payment::from_pool(),
    ));
    let t = bf(&s, P0, &SCARWOOD_TREEFOLK);
    assert!(s.object(t).unwrap().tapped);
}

// ----- Time Spiral green: Scryb Ranger to Yavimaya Dryad -----

fn saprolings(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter(|&&b| {
            s.object(b)
                .is_some_and(|o| o.card.name == "Saproling Token" && o.controller == p)
        })
        .count()
}

fn spore_counter() -> CounterKind {
    CounterKind::Named("spore".into())
}

/// Scryb Ranger: flash, flying, protection from blue (a blue creature can't
/// block it).
#[test]
fn scryb_ranger_has_flash_flying_and_protection_from_blue() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SCRYB_RANGER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &SCRYB_RANGER, vec![], Payment::from_pool()));
    let ranger = bf(&s, P0, &SCRYB_RANGER);
    assert!(s.has_keyword(ranger, Keyword::Flying));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCRYB_RANGER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let ranger = bf(&s, P0, &SCRYB_RANGER);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = to_declare_blockers(&attack(&s, P0, &[ranger], P1));
    assert!(
        try_declare_blocks(&s, P1, &[(air, ranger)]).is_err(),
        "a blue creature can't block it"
    );
}

/// Scryb Ranger: "Return a Forest you control to its owner's hand: Untap
/// target creature. Activate only once each turn."
#[test]
fn scryb_ranger_untaps_a_creature_once_per_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRYB_RANGER, FOREST, FOREST])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let ranger = bf(&s, P0, &SCRYB_RANGER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, ranger, "Untap target creature");
    let pay = |f: ObjectId| Payment {
        additional: vec![AdditionalCost::Return(f)],
        ..Payment::default()
    };
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ranger,
            i,
            vec![Target::Object(bears)],
            pay(forests[0]),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(
        activate(
            &s,
            P0,
            ranger,
            i,
            vec![Target::Object(bears)],
            pay(forests[1])
        )
        .is_err(),
        "once each turn"
    );
}

/// Search for Tomorrow: a basic land onto the battlefield (untapped);
/// suspend 2—{G}.
#[test]
fn search_for_tomorrow_fetches_an_untapped_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SEARCH_FOR_TOMORROW])
        .library(P0, &[GRIZZLY_BEARS, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &SEARCH_FOR_TOMORROW).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{G}")
    );
    let s = settle(&cast(
        &s,
        P0,
        &SEARCH_FOR_TOMORROW,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("search: {:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "basic lands only");
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let m = bf(&s, P0, &MOUNTAIN);
    assert!(!s.object(m).unwrap().tapped);
}

fn force_untaps(black_defender: bool) -> bool {
    let mut sc = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPECTRAL_FORCE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10);
    if black_defender {
        sc = sc.battlefield(P1, &[STRONGHOLD_RATS]);
    }
    let s = sc.build();
    let force = bf(&s, P0, &SPECTRAL_FORCE);
    let s = settle(&attack(&s, P0, &[force], P1));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let force = bf(&s, P0, &SPECTRAL_FORCE);
    !s.object(force).unwrap().tapped
}

/// Spectral Force: if defending player controls no black permanents, it
/// doesn't untap during your next untap step; with one, it untaps normally.
#[test]
fn spectral_force_stays_tapped_unless_the_defender_has_black() {
    assert!(!force_untaps(false), "stays tapped");
    assert!(force_untaps(true), "black permanent: untaps");
}

/// Spike Tiller: enters with three +1/+1 counters (a 3/3); "{2}, Remove a
/// +1/+1 counter: Put a +1/+1 counter on target creature."
#[test]
fn spike_tiller_moves_counters() {
    let s = Scenario::new()
        .hand(P0, &[SPIKE_TILLER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &SPIKE_TILLER, vec![], Payment::from_pool()));
    let tiller = bf(&s, P0, &SPIKE_TILLER);
    assert_eq!((s.power(tiller), s.toughness(tiller)), (Some(3), Some(3)));
    let i = ability_index(&s, tiller, "Put a +1/+1 counter on target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tiller,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(tiller), s.toughness(tiller)), (Some(2), Some(2)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Spike Tiller: "Target land becomes a 2/2 creature that's still a land.
/// Put a +1/+1 counter on it."
#[test]
fn spike_tiller_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIKE_TILLER, FOREST])
        .counters(P0, &SPIKE_TILLER, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let tiller = bf(&s, P0, &SPIKE_TILLER);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, tiller, "Target land becomes");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tiller,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    let chars = s.characteristics(forest).unwrap();
    assert!(chars.types.contains(&CardType::Creature));
    assert!(chars.types.contains(&CardType::Land));
}

/// Spinneret Sliver: all Sliver creatures have reach.
#[test]
fn spinneret_sliver_gives_every_sliver_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINNERET_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[MIGHT_SLIVER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SPINNERET_SLIVER), Keyword::Reach));
    assert!(s.has_keyword(bf(&s, P1, &MIGHT_SLIVER), Keyword::Reach));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Reach));
}

/// Sporesower Thallid: each upkeep of yours, a spore counter on each Fungus
/// you control (not the opponent's); three counters make a Saproling.
#[test]
fn sporesower_thallid_seeds_every_fungus_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SPORESOWER_THALLID, SAVAGE_THALLID])
        .battlefield(P1, &[THALLID_GERMINATOR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    // Savage Thallid's own upkeep trigger is also on the stack.
    let s = settle(&s);
    let mine = bf(&s, P0, &SPORESOWER_THALLID);
    let other = bf(&s, P0, &SAVAGE_THALLID);
    let theirs = bf(&s, P1, &THALLID_GERMINATOR);
    assert_eq!(s.object(mine).unwrap().counter(&spore_counter()), 1);
    assert_eq!(
        s.object(other).unwrap().counter(&spore_counter()),
        2,
        "its own and Sporesower's"
    );
    // The opponent's Germinator only got its own counter at P1's upkeep.
    assert_eq!(s.object(theirs).unwrap().counter(&spore_counter()), 1);
}

/// Sporesower Thallid: "Remove three spore counters from this creature:
/// Create a 1/1 green Saproling creature token."
#[test]
fn sporesower_thallid_makes_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[SPORESOWER_THALLID])
        .counters(P0, &SPORESOWER_THALLID, spore_counter(), 3)
        .build();
    let thallid = bf(&s, P0, &SPORESOWER_THALLID);
    let i = ability_index(&s, thallid, "Create a 1/1 green Saproling");
    let s = resolve_top(&activate(&s, P0, thallid, i, vec![], Payment::default()).unwrap());
    assert_eq!(saprolings(&s, P0), 1);
    assert_eq!(s.object(thallid).unwrap().counter(&spore_counter()), 0);
}

/// Sprout: an instant that creates a 1/1 green Saproling.
#[test]
fn sprout_makes_a_saproling() {
    let s = Scenario::new()
        .hand(P0, &[SPROUT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(&s, P0, &SPROUT, vec![], Payment::from_pool()));
    assert_eq!(saprolings(&s, P0), 1);
}

/// Squall Line: X damage to each creature with flying and each player.
#[test]
fn squall_line_hits_flyers_and_players() {
    let s = Scenario::new()
        .hand(P0, &[SQUALL_LINE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast_x(
        &s,
        P0,
        &SQUALL_LINE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.object(air).unwrap().damage, 2);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

/// Stonewood Invocation: split second; +5/+5 and shroud until end of turn.
#[test]
fn stonewood_invocation_pumps_and_shrouds() {
    let s = Scenario::new()
        .hand(P0, &[STONEWOOD_INVOCATION])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &STONEWOOD_INVOCATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "split second"
    );
    let s = settle(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Shroud));
}

/// Strength in Numbers: trample and +X/+X, X the number of attacking
/// creatures as it resolves.
#[test]
fn strength_in_numbers_counts_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[STRENGTH_IN_NUMBERS])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bears[0], bears[1], giant], P1);
    let s = settle(&cast(
        &s,
        P0,
        &STRENGTH_IN_NUMBERS,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(
        (s.power(bears[0]), s.toughness(bears[0])),
        (Some(5), Some(5))
    );
    assert!(s.has_keyword(bears[0], Keyword::Trample));
    assert!(!s.has_keyword(bears[1], Keyword::Trample));
}

/// Thallid Germinator: upkeep spore counter; three make a Saproling;
/// "Sacrifice a Saproling: Target creature gets +1/+1 until end of turn."
#[test]
fn thallid_germinator_saprolings_pump_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID_GERMINATOR, GRIZZLY_BEARS])
        .counters(P0, &THALLID_GERMINATOR, spore_counter(), 3)
        .build();
    let germ = bf(&s, P0, &THALLID_GERMINATOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let make = ability_index(&s, germ, "Create a 1/1 green Saproling");
    let pump = ability_index(&s, germ, "Sacrifice a Saproling");
    let s = resolve_top(&activate(&s, P0, germ, make, vec![], Payment::default()).unwrap());
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            germ,
            pump,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(saprolings(&s, P0), 0);
}

/// Thallid Germinator and Shell-Dweller: a spore counter at each of your
/// upkeeps.
#[test]
fn thallids_gain_a_spore_counter_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID_GERMINATOR, THALLID_SHELL_DWELLER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = settle(&s);
    let germ = bf(&s, P0, &THALLID_GERMINATOR);
    let shell = bf(&s, P0, &THALLID_SHELL_DWELLER);
    assert_eq!(s.object(germ).unwrap().counter(&spore_counter()), 1);
    assert_eq!(s.object(shell).unwrap().counter(&spore_counter()), 1);
    assert!(s.has_keyword(shell, Keyword::Defender));
    assert_eq!((s.power(shell), s.toughness(shell)), (Some(0), Some(5)));
}

/// Thallid Shell-Dweller: three spore counters make a Saproling.
#[test]
fn thallid_shell_dweller_makes_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[THALLID_SHELL_DWELLER])
        .counters(P0, &THALLID_SHELL_DWELLER, spore_counter(), 3)
        .build();
    let shell = bf(&s, P0, &THALLID_SHELL_DWELLER);
    let i = ability_index(&s, shell, "Create a 1/1 green Saproling");
    let s = resolve_top(&activate(&s, P0, shell, i, vec![], Payment::default()).unwrap());
    assert_eq!(saprolings(&s, P0), 1);
}

/// Thelonite Hermit: all Saprolings (any player's) get +1/+1.
#[test]
fn thelonite_hermit_pumps_every_saproling() {
    let s = Scenario::new()
        .hand(P0, &[SPROUT])
        .hand(P1, &[SPROUT])
        .battlefield(P0, &[THELONITE_HERMIT])
        .active_player(P1)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let s = settle(&cast(&s, P1, &SPROUT, vec![], Payment::from_pool()));
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .unwrap();
    assert_eq!((s.power(sap), s.toughness(sap)), (Some(2), Some(2)));
}

/// Thelonite Hermit: morph {3}{G}{G}; when turned face up, four Saprolings.
#[test]
fn thelonite_hermit_makes_four_saprolings_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[THELONITE_HERMIT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let hermit = s.find_in_hand(P0, &THELONITE_HERMIT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, hermit)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    let s = settle(&s);
    assert_eq!(saprolings(&s, P0), 4);
}

/// Thrill of the Hunt: +1/+2; flashback {W}.
#[test]
fn thrill_of_the_hunt_pumps_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[THRILL_OF_THE_HUNT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &THRILL_OF_THE_HUNT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(4)));
    let card = s.find_in_graveyard(P0, &THRILL_OF_THE_HUNT).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(6)));
    exiled(&s, &THRILL_OF_THE_HUNT);
}

/// Tromp the Domains: creatures you control as it resolves gain trample and
/// get +1/+1 per basic land type among your lands; later arrivals and the
/// opponent's creatures don't.
#[test]
fn tromp_the_domains_counts_basic_land_types() {
    let s = Scenario::new()
        .hand(P0, &[TROMP_THE_DOMAINS, ASHCOAT_BEAR])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, MOUNTAIN, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &TROMP_THE_DOMAINS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(5), Some(5)));
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert_eq!(s.power(theirs), Some(2));
    let s = settle(&cast(&s, P0, &ASHCOAT_BEAR, vec![], Payment::from_pool()));
    let late = bf(&s, P0, &ASHCOAT_BEAR);
    assert_eq!(s.power(late), Some(2));
}

/// Unyaro Bees: flying; "{G}: +1/+1 until end of turn"; "{3}{G}, Sacrifice
/// this creature: It deals 2 damage to any target."
#[test]
fn unyaro_bees_pumps_and_stings() {
    let s = Scenario::new()
        .battlefield(P0, &[UNYARO_BEES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bees = bf(&s, P0, &UNYARO_BEES);
    assert!(s.has_keyword(bees, Keyword::Flying));
    let pump = ability_index(&s, bees, "+1/+1");
    let sting = ability_index(&s, bees, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, bees, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bees), s.toughness(bees)), (Some(1), Some(2)));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bees,
            sting,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &UNYARO_BEES).is_some());
}

/// Verdant Embrace: +3/+3, and at the beginning of each upkeep the
/// enchanted creature's controller (ruling: not the Aura's) makes a
/// Saproling.
#[test]
fn verdant_embrace_makes_saprolings_for_the_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &VERDANT_EMBRACE, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(saprolings(&s, P1), 1);
    assert_eq!(saprolings(&s, P0), 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(saprolings(&s, P1), 2, "each player's upkeep");
}

/// Wormwood Dryad: "{G}: gains forestwalk until end of turn and deals 1
/// damage to you"; the same for {B} and swampwalk.
#[test]
fn wormwood_dryad_walks_for_a_price() {
    let s = Scenario::new()
        .battlefield(P0, &[WORMWOOD_DRYAD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let dryad = bf(&s, P0, &WORMWOOD_DRYAD);
    let forest = ability_index(&s, dryad, "forestwalk");
    let swamp = ability_index(&s, dryad, "swampwalk");
    let s = resolve_top(&activate(&s, P0, dryad, forest, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(dryad, Keyword::Forestwalk));
    assert!(!s.has_keyword(dryad, Keyword::Swampwalk));
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&activate(&s, P0, dryad, swamp, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(dryad, Keyword::Swampwalk));
    assert_eq!(s.player(P0).life, 18);
}

/// Yavimaya Dryad: forestwalk; "When this creature enters, you may search
/// your library for a Forest card, put it onto the battlefield tapped under
/// target player's control, then shuffle."
#[test]
fn yavimaya_dryad_gives_a_forest_to_target_player() {
    let s = Scenario::new()
        .hand(P0, &[YAVIMAYA_DRYAD])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &YAVIMAYA_DRYAD, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = settle(&s);
    let f = bf(&s, P1, &FOREST);
    assert!(s.object(f).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

// ----- Thelon of Havenwood -----

fn spore() -> CounterKind {
    CounterKind::Named("spore".to_string())
}

/// "{B}{G}, Exile a Fungus card from a graveyard": an opponent's graveyard
/// too (rule 118.3); a spore counter goes on each Fungus on the
/// battlefield, whoever controls it, and each Fungus creature gets +1/+1
/// for each spore counter on it.
#[test]
fn thelon_of_havenwood_exiles_a_fungus_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[THELON_OF_HAVENWOOD, THALLID_GERMINATOR])
        .battlefield(P1, &[SPORESOWER_THALLID])
        .graveyard(P1, &[THALLID_GERMINATOR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let thelon = s.find_on_battlefield(P0, &THELON_OF_HAVENWOOD).unwrap();
    let germinator = s.find_on_battlefield(P0, &THALLID_GERMINATOR).unwrap();
    let sporesower = s.find_on_battlefield(P1, &SPORESOWER_THALLID).unwrap();
    let theirs = s.find_in_graveyard(P1, &THALLID_GERMINATOR).unwrap();
    assert!(queries::can_activate(&s, P0, thelon, 1));
    let s = resolve_stack(
        &activate(
            &s,
            P0,
            thelon,
            1,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(theirs)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        s.player(P1).graveyard.is_empty(),
        "exiled from their graveyard"
    );
    assert_eq!(s.power(germinator), Some(3), "2/2 plus one spore counter");
    assert_eq!(
        s.toughness(sporesower),
        Some(5),
        "the opponent's Fungus too"
    );
}

/// Ruling: damage stays marked, so a Fungus whose toughness came from
/// Thelon dies when Thelon leaves the battlefield.
#[test]
fn thelon_of_havenwood_leaving_makes_marked_damage_lethal() {
    let s = Scenario::new()
        .battlefield(P0, &[THELON_OF_HAVENWOOD, THALLID_GERMINATOR])
        .counters(P0, &THALLID_GERMINATOR, spore(), 2)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let thelon = s.find_on_battlefield(P0, &THELON_OF_HAVENWOOD).unwrap();
    let germinator = s.find_on_battlefield(P0, &THALLID_GERMINATOR).unwrap();
    assert_eq!(s.toughness(germinator), Some(4));
    let bolt = |s: &GameState, target: ObjectId| {
        let card = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        resolve_stack(&act(
            s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    let s = bolt(&s, germinator);
    assert!(
        s.find_on_battlefield(P0, &THALLID_GERMINATOR).is_some(),
        "3 damage on a 4/4"
    );
    let s = bolt(&s, thelon);
    assert!(s.find_in_graveyard(P0, &THELON_OF_HAVENWOOD).is_some());
    assert!(
        s.find_on_battlefield(P0, &THALLID_GERMINATOR).is_none(),
        "a 2/2 with 3 damage"
    );
}

/// Durkwood Tracker: "If this creature is on the battlefield" asks about the
/// present (rule 400.7); destroyed in response, its ability does nothing
/// (its last known power deals no damage).
#[test]
fn durkwood_tracker_gone_before_its_ability_resolves_does_nothing() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DURKWOOD_TRACKER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let tracker = bf(&s, P0, &DURKWOOD_TRACKER);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, tracker, "attacking creature");
    let s = activate(
        &s,
        P0,
        tracker,
        i,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(tracker)],
        Payment::from_pool(),
    ));
    assert!(s.object(tracker).is_none());
    assert_eq!(
        s.object(giant).unwrap().damage,
        0,
        "no damage from the gone tracker"
    );
}
