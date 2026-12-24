//! Behaviour tests for the black Planar Chaos (PLC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Shrouded Lore: "Target opponent chooses a card in your graveyard. You
/// may pay {B}. If you do, repeat this process except that opponent can't
/// choose a card already chosen for Shrouded Lore. Then put the last
/// chosen card into your hand."
#[test]
fn shrouded_lore_lets_you_pay_for_another_choice() {
    let s = Scenario::new()
        .hand(P0, &[SHROUDED_LORE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHROUDED_LORE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "already chosen"
    );
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    let s = pay(&s, P0, None);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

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

/// Discards `card` from P0's hand with the test discarder and resolves the
/// madness trigger: the cast is offered.
fn discard_for_madness(sc: Scenario, card: &OracleId) -> GameState {
    let s = sc.permanent(P0, discarder()).build();
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Casts the card offered by the pending madness decision for its madness
/// cost.
fn cast_madness(s: &GameState) -> GameState {
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    };
    act(
        s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            })
            .build(),
    )
}

/// Big Game Hunter: "When this creature enters, destroy target creature with
/// power 4 or greater. It can't be regenerated."
#[test]
fn big_game_hunter_destroys_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[BIG_GAME_HUNTER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIG_GAME_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 2 isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Big Game Hunter: madness {B}: discarded, it can be cast for {B}, and then
/// its enters trigger destroys a big creature.
#[test]
fn big_game_hunter_can_be_cast_for_its_madness_cost() {
    let s = discard_for_madness(
        Scenario::new()
            .hand(P0, &[BIG_GAME_HUNTER])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 1),
        &BIG_GAME_HUNTER,
    );
    let s = cast_madness(&s);
    let s = resolve_top(&s);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Blightspeaker: "{T}: Target player loses 1 life." and "{4}, {T}: Search
/// for a Rebel permanent card with mana value 3 or less onto the battlefield."
#[test]
fn blightspeaker_drains_and_tutors_rebels() {
    let s = Scenario::new().battlefield(P0, &[BLIGHTSPEAKER]).build();
    let b = bf(&s, P0, &BLIGHTSPEAKER);
    let i = ability_index(&s, b, "loses 1 life");
    let s =
        resolve_top(&activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTSPEAKER])
        .library(P0, &[GRIZZLY_BEARS, SALTFIELD_RECLUSE, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let b = bf(&s, P0, &BLIGHTSPEAKER);
    let i = ability_index(&s, b, "Search your library");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let s = if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    {
        assert_eq!(candidates.len(), 1, "only the Rebel with mana value 3");
        choose(&s, P0, candidates.clone())
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &SALTFIELD_RECLUSE).is_some());
}

/// Brain Gorgers: "When you cast this spell, any player may sacrifice a
/// creature of their choice. If a player does, counter Brain Gorgers."
#[test]
fn brain_gorgers_is_countered_when_a_player_sacrifices() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BRAIN_GORGERS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let play = |sacrifice: bool| {
        let s = cast(&build(), P0, &BRAIN_GORGERS, vec![], Payment::from_pool());
        let mut s = resolve_top(&s);
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::Sacrifice { candidates, .. },
                    ..
                }) => {
                    let picks = if sacrifice {
                        candidates.clone()
                    } else {
                        vec![]
                    };
                    choose(&s, *player, picks)
                }
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = play(true);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P0, &BRAIN_GORGERS).is_none(),
        "countered"
    );
    assert!(s.find_in_graveyard(P0, &BRAIN_GORGERS).is_some());
    let s = play(false);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &BRAIN_GORGERS).is_some(),
        "everyone declined"
    );
}

/// Circle of Affliction: whenever a source of the chosen color deals damage
/// to you, you may pay {1}; if you do, target player loses 1 life and you gain
/// 1 life. A source of another color doesn't trigger it.
#[test]
fn circle_of_affliction_drains_when_a_chosen_color_source_hurts_you() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let run = |pay_it: bool, chosen: usize| {
        let s = Scenario::new()
            .hand(P0, &[CIRCLE_OF_AFFLICTION, SHOCK])
            .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN, FOREST])
            .build();
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        let mountain = bf(&s, P0, &MOUNTAIN);
        let forest = bf(&s, P0, &FOREST);
        let s = resolve_top(&cast(
            &s,
            P0,
            &CIRCLE_OF_AFFLICTION,
            vec![],
            Payment::tap(&swamps),
        ));
        let s = option(&s, P0, chosen);
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        );
        let mut s = resolve_top(&s);
        for _ in 0..5 {
            s = match &s.pending {
                Some(Decision::TriggerTargets { .. }) => {
                    choose_targets(&s, P0, vec![Target::Player(P1)])
                }
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    P0,
                    if pay_it {
                        Some(Payment::tap(&[forest]))
                    } else {
                        None
                    },
                ),
                Some(_) => break,
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        s
    };
    let s = run(true, red);
    assert_eq!(s.player(P0).life, 19, "2 from Shock, 1 gained");
    assert_eq!(s.player(P1).life, 19);
    let s = run(false, red);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let s = run(true, blue);
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (18, 20),
        "a red source, blue chosen"
    );
}

/// Brain Gorgers ruling: as soon as any player sacrifices, the spell is
/// countered, but the remaining players still get the option.
#[test]
fn brain_gorgers_still_offers_the_rest_after_a_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[BRAIN_GORGERS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast(&s, P0, &BRAIN_GORGERS, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    let mut offered = vec![];
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Sacrifice { candidates, .. },
                ..
            }) => {
                offered.push(*player);
                choose(&s, *player, candidates.clone())
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    assert_eq!(offered, vec![P0, P1], "both were offered, you first");
    let s = settle(&s);
    assert!(s.permanents().all(|o| o.card.name != "Grizzly Bears"));
    assert!(s.find_in_graveyard(P0, &BRAIN_GORGERS).is_some());
}

/// Runs P0's next upkeep, resolving every trigger (declining free casts).
fn upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    let mut s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            _ => resolve_top(&s),
        };
    }
    s
}

/// Cradle to Grave: "Destroy target nonblack creature that entered this
/// turn."
#[test]
fn cradle_to_grave_needs_a_nonblack_creature_that_entered_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, CRADLE_TO_GRAVE, BRAIN_GORGERS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &CRADLE_TO_GRAVE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "it entered earlier"
    );
    let s = settle(&cast(
        &s,
        P0,
        &CRADLE_TO_GRAVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Cradle to Grave: a black creature that entered this turn is refused.
#[test]
fn cradle_to_grave_refuses_a_black_creature() {
    let s = Scenario::new()
        .hand(P0, &[WANING_WURM, CRADLE_TO_GRAVE])
        .mana(P0, ManaType::Black, 6)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast(&s, P0, &WANING_WURM, vec![], Payment::from_pool()));
    let wurm = bf(&s, P0, &WANING_WURM);
    assert!(
        try_cast(
            &s,
            P0,
            &CRADLE_TO_GRAVE,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Dash Hopes: "When you cast this spell, any player may pay 5 life. If a
/// player does, counter Dash Hopes. Counter target spell."
#[test]
fn dash_hopes_is_countered_when_a_player_pays_five_life() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .hand(P0, &[DASH_HOPES])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Black, 2)
            .build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &DASH_HOPES,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        );
        let mut s = resolve_top(&s);
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    *player,
                    if pay_it && *player == P1 {
                        Some(Payment::default())
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = run(true);
    assert_eq!(s.player(P1).life, 15, "P1 paid 5 life");
    assert_eq!(s.player(P0).life, 18, "Dash Hopes was countered; Shock hit");
    let s = run(false);
    assert_eq!(s.player(P0).life, 20, "Shock was countered");
}

/// Deadly Grub: vanishing 3; when it dies with no time counters, create a
/// 6/1 green Insect token with shroud; not when it dies with counters.
#[test]
fn deadly_grub_leaves_an_insect_only_when_it_vanishes() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_GRUB])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let mut s = settle(&cast(&s, P0, &DEADLY_GRUB, vec![], Payment::from_pool()));
    for _ in 0..3 {
        s = upkeep(&s);
    }
    let insect = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Insect Token")
        .map(|o| o.id)
        .expect("an Insect token");
    assert_eq!((s.power(insect), s.toughness(insect)), (Some(6), Some(1)));
    assert!(s.has_keyword(insect, Keyword::Shroud));
    // Killed with counters on it: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[DEADLY_GRUB])
        .counters(P0, &DEADLY_GRUB, CounterKind::time(), 2)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let g = bf(&s, P0, &DEADLY_GRUB);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DEADLY_GRUB).is_some());
    assert!(s.permanents().all(|o| o.card.name != "Insect Token"));
}

/// Extirpate: exile every card with the target's name from its owner's
/// graveyard, and the ones the searcher finds in hand and library; shuffle.
/// A basic land card can't be targeted.
#[test]
fn extirpate_exiles_every_copy() {
    let s = Scenario::new()
        .hand(P0, &[EXTIRPATE])
        .graveyard(P1, &[HILL_GIANT, HILL_GIANT, FOREST])
        .hand(P1, &[HILL_GIANT])
        .library(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let gy = s.find_in_graveyard(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXTIRPATE,
            vec![Target::Object(gy)],
            Payment::from_pool()
        )
        .is_err(),
        "a basic land card"
    );
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &EXTIRPATE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    assert!(find_in_library(&s, P1, &HILL_GIANT).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Imp's Mischief: "Change the target of target spell with a single target.
/// You lose life equal to that spell's mana value."
#[test]
fn imps_mischief_redirects_and_costs_life() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[IMPS_MISCHIEF])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &IMPS_MISCHIEF,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    assert_eq!(
        s.player(P0).life,
        19,
        "lost life equal to Shock's mana value"
    );
    assert_eq!(s.player(P1).life, 18, "Shock was redirected to its caster");
}

/// Magus of the Coffers: "{2}, {T}: Add {B} for each Swamp you control."
#[test]
fn magus_of_the_coffers_adds_a_black_for_each_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_COFFERS, SWAMP, SWAMP, FOREST])
        .build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_COFFERS);
    let lands = s.find_all_on_battlefield(P0, &SWAMP);
    let i = (0..s.characteristics(magus).unwrap().abilities.len())
        .find(|i| {
            matches!(
                s.characteristics(magus).unwrap().abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .unwrap();
    let s = activate_for_mana(&s, P0, magus, i, Payment::tap(&lands), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 2);
}

/// Midnight Charm: 1 damage and 1 life; first strike; tap.
#[test]
fn midnight_charm_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[MIDNIGHT_CHARM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let go = |mode: usize| {
        let s = build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = settle(&cast_mode(
            &s,
            P0,
            &MIDNIGHT_CHARM,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            Some(mode),
        ));
        (s, bears)
    };
    let (s, bears) = go(0);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.player(P0).life, 21);
    let (s, bears) = go(1);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let (s, bears) = go(2);
    assert!(s.object(bears).unwrap().tapped);
}

/// Mirri the Cursed: whenever it deals combat damage to a creature, put a
/// +1/+1 counter on it.
#[test]
fn mirri_grows_when_it_hits_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRI_THE_CURSED])
        .battlefield(P1, &[GOSSAMER_PHANTASM])
        .build();
    let mirri = bf(&s, P0, &MIRRI_THE_CURSED);
    let bears = bf(&s, P1, &GOSSAMER_PHANTASM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mirri], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bears, mirri);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(
        s.object(mirri)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.find_in_graveyard(P1, &GOSSAMER_PHANTASM).is_some());
}

/// Muck Drubb: flash; when it enters, change the target of target spell that
/// targets only a single creature to this creature.
#[test]
fn muck_drubb_takes_a_spell_aimed_at_a_single_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .hand(P0, &[MUCK_DRUBB])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &MUCK_DRUBB, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(shock)])
    } else {
        s
    };
    let s = settle(&s);
    let drubb = bf(&s, P0, &MUCK_DRUBB);
    assert_eq!(s.object(drubb).unwrap().damage, 2, "Shock hit Muck Drubb");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Muck Drubb: a spell aimed at a player isn't a legal target.
#[test]
fn muck_drubb_cannot_take_a_spell_aimed_at_a_player() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[MUCK_DRUBB])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(&s, P0, &MUCK_DRUBB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &MUCK_DRUBB).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Phantasmagorian: "When you cast this spell, any player may discard three
/// cards. If a player does, counter it." Discard three cards from the
/// graveyard: return it to hand.
#[test]
fn phantasmagorian_is_countered_by_a_three_card_discard() {
    let run = |discard: bool| {
        let s = Scenario::new()
            .hand(P0, &[PHANTASMAGORIAN])
            .hand(P1, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Black, 7)
            .build();
        let s = cast(&s, P0, &PHANTASMAGORIAN, vec![], Payment::from_pool());
        let mut s = resolve_top(&s);
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::Discard { .. },
                    ..
                }) => {
                    let picks = if discard && *player == P1 {
                        s.player(P1).hand.clone()
                    } else {
                        vec![]
                    };
                    choose(&s, *player, picks)
                }
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = run(true);
    assert!(
        s.find_in_graveyard(P0, &PHANTASMAGORIAN).is_some(),
        "countered"
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = run(false);
    assert!(s.find_on_battlefield(P0, &PHANTASMAGORIAN).is_some());
}

/// Phantasmagorian: with fewer than three cards a player can't pay; and the
/// graveyard ability returns it to hand.
#[test]
fn phantasmagorian_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[PHANTASMAGORIAN])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let card = s.find_in_graveyard(P0, &PHANTASMAGORIAN).unwrap();
    let hand = s.player(P0).hand.clone();
    let s = apply(
        &s,
        GameAction::activate(P0, card, ability_index(&s, card, "Return this card"))
            .payment(Payment {
                additional: hand.into_iter().map(AdditionalCost::Discard).collect(),
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &PHANTASMAGORIAN).is_some());
}

/// Ridged Kusite: "{1}{B}, {T}, Discard a card: Target creature gets +1/+0 and
/// gains first strike until end of turn."
#[test]
fn ridged_kusite_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RIDGED_KUSITE, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let k = bf(&s, P0, &RIDGED_KUSITE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, k, "first strike");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Roiling Horror: power and toughness are your life minus the highest
/// opponent life; suspend X; whenever a time counter is removed from it while
/// exiled, target player loses 1 life and you gain 1 life.
#[test]
fn roiling_horror_tracks_the_life_difference() {
    let s = Scenario::new()
        .battlefield(P0, &[ROILING_HORROR])
        .life(P0, 25)
        .life(P1, 20)
        .build();
    let h = bf(&s, P0, &ROILING_HORROR);
    assert_eq!((s.power(h), s.toughness(h)), (Some(5), Some(5)));
    let s = Scenario::new()
        .battlefield(P0, &[ROILING_HORROR])
        .life(P0, 20)
        .life(P1, 20)
        .build();
    let h = bf(&s, P0, &ROILING_HORROR);
    assert_eq!(
        (s.power(h), s.toughness(h)),
        (Some(0), Some(0)),
        "dies to state-based actions"
    );
}

/// Roiling Horror: suspended, each time counter removed drains 1.
#[test]
fn roiling_horror_drains_as_counters_come_off() {
    let s = Scenario::new()
        .hand(P0, &[ROILING_HORROR])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &ROILING_HORROR).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = upkeep(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Spitting Sliver: all Sliver creatures have first strike.
#[test]
fn spitting_sliver_gives_every_sliver_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITTING_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER, GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SPITTING_SLIVER), Keyword::FirstStrike));
    assert!(s.has_keyword(bf(&s, P1, &TWO_HEADED_SLIVER), Keyword::FirstStrike));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::FirstStrike));
}

/// Temporal Extortion: any player may pay half their life, rounded up; if a
/// player does, counter it. Otherwise take an extra turn.
#[test]
fn temporal_extortion_is_countered_by_paying_half_a_life_total() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[TEMPORAL_EXTORTION])
            .life(P1, 15)
            .mana(P0, ManaType::Black, 4)
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build();
        let s = cast(&s, P0, &TEMPORAL_EXTORTION, vec![], Payment::from_pool());
        let mut s = resolve_top(&s);
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    *player,
                    if pay_it && *player == P1 {
                        Some(Payment::default())
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = run(true);
    assert_eq!(s.player(P1).life, 7, "half of 15 rounded up is 8");
    assert!(s.find_in_graveyard(P0, &TEMPORAL_EXTORTION).is_some());
    let s = run(false);
    let s = advance_until(&s, |s| s.turn.number >= 2);
    assert_eq!(s.turn.active_player, P0, "an extra turn");
}

/// Treacherous Urge: target opponent reveals their hand; you may put a
/// creature card from it onto the battlefield under your control; it gains
/// haste; sacrifice it at the beginning of the next end step.
#[test]
fn treacherous_urge_borrows_a_creature_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[TREACHEROUS_URGE])
        .hand(P1, &[HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &TREACHEROUS_URGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                assert_eq!(candidates, &vec![giant], "creature cards only");
                choose(&s, P0, vec![giant])
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    let stolen = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Hill Giant")
        .map(|o| o.id)
        .expect("under your control");
    assert!(s.has_keyword(stolen, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "sacrificed: to its owner's graveyard"
    );
}

/// Waning Wurm: vanishing 2.
#[test]
fn waning_wurm_vanishes_after_two_upkeeps() {
    let s = Scenario::new()
        .hand(P0, &[WANING_WURM])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let mut s = settle(&cast(&s, P0, &WANING_WURM, vec![], Payment::from_pool()));
    let id = bf(&s, P0, &WANING_WURM);
    assert_eq!((s.power(id), s.toughness(id)), (Some(7), Some(6)));
    s = upkeep(&s);
    assert!(s.object(id).is_some());
    s = upkeep(&s);
    assert!(s.find_in_graveyard(P0, &WANING_WURM).is_some());
}

/// Bog Serpent: can't attack unless defending player controls a Swamp; when
/// you control no Swamps, sacrifice it.
#[test]
fn bog_serpent_needs_a_swamp_to_attack_and_to_stay() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_SERPENT, SWAMP])
        .battlefield(P1, &[FOREST])
        .build();
    let serpent = bf(&s, P0, &BOG_SERPENT);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[serpent], P1).is_err(),
        "no Swamp over there"
    );
    let s = Scenario::new()
        .battlefield(P0, &[BOG_SERPENT, SWAMP])
        .battlefield(P1, &[SWAMP])
        .build();
    let serpent = bf(&s, P0, &BOG_SERPENT);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[serpent], P1).is_ok());
    let s = Scenario::new().battlefield(P0, &[BOG_SERPENT]).build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &BOG_SERPENT).is_some(),
        "no Swamps: sacrificed"
    );
}

/// Damnation: destroy all creatures; they can't be regenerated.
#[test]
fn damnation_destroys_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[DAMNATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, REVERED_DEAD])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::White, 1)
        .build();
    let dead = bf(&s, P1, &REVERED_DEAD);
    let s = cast(&s, P0, &DAMNATION, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, dead, "Regenerate this creature");
    let s = activate(&s, P1, dead, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(
        s.permanents()
            .all(|o| !o.card.types.contains(&CardType::Creature))
    );
}

/// Dunerider Outlaw: protection from green; at the beginning of each end
/// step, if it dealt damage to an opponent this turn, put a +1/+1 counter on
/// it.
#[test]
fn dunerider_outlaw_grows_after_hitting_an_opponent() {
    let s = Scenario::new().battlefield(P0, &[DUNERIDER_OUTLAW]).build();
    let o = bf(&s, P0, &DUNERIDER_OUTLAW);
    let s = hit_unblocked(&s, o);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(
        s.object(o).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // No damage, no counter.
    let s = Scenario::new()
        .battlefield(P0, &[DUNERIDER_OUTLAW])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.number > 1);
    let o = bf(&s, P0, &DUNERIDER_OUTLAW);
    assert_eq!(
        s.object(o).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Kor Dirge: all damage that would be dealt this turn to target creature you
/// control by a source of your choice is dealt to another target creature
/// instead.
#[test]
fn kor_dirge_redirects_damage_from_the_chosen_source() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .hand(P0, &[KOR_DIRGE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &KOR_DIRGE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            })
            | Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                let pick = if candidates.contains(&shock) {
                    shock
                } else {
                    candidates[0]
                };
                choose(&s, P0, vec![pick])
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "damage redirected"
    );
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Melancholy: enters tapping the creature; it doesn't untap; at your upkeep
/// sacrifice it unless you pay {B}.
#[test]
fn melancholy_locks_the_creature_down_until_unpaid() {
    let s = Scenario::new()
        .hand(P0, &[MELANCHOLY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MELANCHOLY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(
        s.find_in_graveyard(P0, &MELANCHOLY).is_some(),
        "sacrificed unless paid"
    );
}

/// Null Profusion: skip your draw step; whenever you play a card, draw a
/// card; maximum hand size two.
#[test]
fn null_profusion_draws_when_you_play_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NULL_PROFUSION])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 20)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew for the land");
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2, "drew for the spell");
}

/// Rathi Trapper: "{B}, {T}: Tap target creature."
#[test]
fn rathi_trapper_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RATHI_TRAPPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let t = bf(&s, P0, &RATHI_TRAPPER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Vampiric Link: whenever enchanted creature deals damage, you gain that
/// much life.
#[test]
fn vampiric_link_gains_life_for_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VAMPIRIC_LINK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hit_unblocked(&s, bears);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Extirpate: the hand and library copies may be left alone; only the
/// graveyard copies must go.
#[test]
fn extirpate_may_leave_hand_and_library_copies() {
    let s = Scenario::new()
        .hand(P0, &[EXTIRPATE])
        .graveyard(P1, &[HILL_GIANT, HILL_GIANT])
        .hand(P1, &[HILL_GIANT])
        .library(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &EXTIRPATE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice:
                    EffectChoice::ChooseCards {
                        candidates, min, ..
                    },
                ..
            }) => {
                if *min == 0 {
                    choose(&s, P0, vec![])
                } else {
                    choose(&s, P0, candidates.clone())
                }
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(find_in_library(&s, P1, &HILL_GIANT).is_some());
}

/// "Any player may" asks the active player first (rule 101.4), even when the
/// caster isn't the active player.
#[test]
fn any_player_may_asks_the_active_player_first() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[DASH_HOPES])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DASH_HOPES,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("choice: {:?}", s.pending)
    };
    assert_eq!(*player, P1, "the active player is asked first");
}

/// Null Profusion: casting a copy of a card isn't playing a card.
#[test]
fn null_profusion_draws_for_cards_played_and_not_for_copies() {
    let copier = CardDefinition::instant(OracleId::new("test-copier"), "Copier", "{0}").spell(
        vec![],
        Effect::cast_copies_free(Objects::Matching(ObjectFilter::card_in_exile()), 1),
    );
    let s = Scenario::new()
        .battlefield(P0, &[NULL_PROFUSION])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, copier)
        .exile(P0, &[SHOCK])
        .unknown_library(P0, 9)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let card = s.find_in_hand_named(P0, "Copier").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "drew for the Copier");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let s = cast_from(&s, P0, copies[0], vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "a copy of a card isn't a card");
}
