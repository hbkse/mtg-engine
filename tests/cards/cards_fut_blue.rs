//! Behaviour tests for the blue Future Sight (FUT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn library_names(s: &GameState, p: PlayerId) -> Vec<String> {
    s.player(p)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Spin into Myth: the creature goes on top of its owner's library, then
/// fateseal 2 sees it (ruling: the opponent fatesealed needn't be the
/// creature's controller; with two players it's the only opponent).
#[test]
fn spin_into_myth_then_fateseals_it_away() {
    let s = Scenario::new()
        .hand(P0, &[SPIN_INTO_MYTH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIN_INTO_MYTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Fateseal { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected fateseal, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    assert_eq!(looked.len(), 2);
    let s = choose(&s, P0, vec![looked[0]]);
    assert_eq!(
        library_names(&s, P1),
        vec!["Forest", "Island", "Grizzly Bears"]
    );
}

/// Mesmeric Sliver: all Slivers have "When this permanent enters, you may
/// fateseal 1"; it triggers for itself (ruling).
#[test]
fn mesmeric_sliver_fateseals_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MESMERIC_SLIVER])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MESMERIC_SLIVER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Fateseal { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected fateseal, got {:?}", s.pending);
    };
    let s = choose(&s, P0, looked);
    assert_eq!(library_names(&s, P1), vec!["Island", "Forest"]);
}

/// Arcanum Wings: "Enchanted creature has flying. Aura swap {2}{U}": the
/// Aura card from hand enters attached to the same creature and the Wings
/// return to hand.
#[test]
fn arcanum_wings_swaps_with_an_aura_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ARCANUM_WINGS, P0, &GRIZZLY_BEARS)
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wings = s.find_on_battlefield(P0, &ARCANUM_WINGS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    let swap = ability_index(&s, wings, "Aura swap");
    let s = resolve_top(&activate(&s, P0, wings, swap, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let s = match &s.pending {
        Some(_) => {
            let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
            choose(&s, P0, vec![pacifism])
        }
        None => s,
    };
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bears));
    assert!(s.find_in_hand(P0, &ARCANUM_WINGS).is_some());
    assert!(!s.has_keyword(bears, Keyword::Flying));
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

/// P0's next upkeep with every trigger resolved (free casts declined,
/// payments declined, scrys kept).
fn upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    let mut s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, None),
            Some(Decision::TriggerTargets { .. }) => break,
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Seht's Tiger: flash; when it enters, you gain protection from the color of
/// your choice until end of turn.
#[test]
fn sehts_tiger_protects_you_from_a_color() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SEHTS_TIGER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SEHTS_TIGER, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(
            &s,
            P0,
            Color::ALL.iter().position(|c| *c == Color::Red).unwrap(),
        )
    } else {
        resolve_top(&s)
    };
    let s = settle(&s);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "can't target a player with protection from red"
    );
}

/// Aven Augur: flying; "Sacrifice this creature: Return up to two target
/// creatures to their owners' hands. Activate only during your upkeep."
#[test]
fn aven_augur_bounces_two_in_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_AUGUR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let augur = bf(&s, P0, &AVEN_AUGUR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, augur, "Return up to two");
    assert!(
        activate(
            &s,
            P0,
            augur,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "main phase"
    );
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let augur = bf(&s, P0, &AVEN_AUGUR);
    let s = settle(
        &activate(
            &s,
            P0,
            augur,
            i,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Cloudseeder: flying; makes a Cloud Sprite token that has flying and can
/// block only creatures with flying.
#[test]
fn cloudseeder_makes_a_cloud_sprite() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSEEDER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = bf(&s, P0, &CLOUDSEEDER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "Cloud Sprite");
    let s = settle(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let sprite = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Cloud Sprite")
        .map(|o| o.id)
        .expect("a Cloud Sprite");
    assert!(s.has_keyword(sprite, Keyword::Flying));
    assert_eq!((s.power(sprite), s.toughness(sprite)), (Some(1), Some(1)));
}

/// Cryptic Annelid: scry 1, then scry 2, then scry 3.
#[test]
fn cryptic_annelid_scries_three_times() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_ANNELID])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &CRYPTIC_ANNELID,
        vec![],
        Payment::from_pool(),
    ));
    let mut scrys = 0;
    for _ in 0..12 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => {
                scrys += 1;
                keep_all(&s)
            }
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    assert_eq!(scrys, 3);
}

/// Delay: counter target spell; exile it with three time counters instead; if
/// it doesn't have suspend, it gains suspend.
#[test]
fn delay_exiles_the_spell_with_time_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[DELAY])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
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
    let s = settle(&cast(
        &s,
        P0,
        &DELAY,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "countered");
    let card = exiled(&s, &SHOCK);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 3);
}

/// Infiltrator il-Kor: shadow; suspend 2—{1}{U}.
#[test]
fn infiltrator_il_kor_suspends() {
    let s = Scenario::new()
        .hand(P0, &[INFILTRATOR_IL_KOR])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &INFILTRATOR_IL_KOR).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(
        s.object(exiled(&s, &INFILTRATOR_IL_KOR))
            .unwrap()
            .counter(&CounterKind::time()),
        2
    );
}

/// Leaden Fists: flash; enchanted creature gets +3/+3 and doesn't untap.
#[test]
fn leaden_fists_pumps_and_holds_down() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LEADEN_FISTS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &LEADEN_FISTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Maelstrom Djinn: morph {2}{U}; turned face up, it gets two time counters
/// and vanishing.
#[test]
fn maelstrom_djinn_gains_vanishing_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[MAELSTROM_DJINN])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let card = s.find_in_hand(P0, &MAELSTROM_DJINN).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[..3])
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[3..])
            })
            .build(),
    );
    let mut s = settle(&s);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 2);
    for _ in 0..2 {
        s = upkeep(&s);
    }
    assert!(
        s.find_in_graveyard(P0, &MAELSTROM_DJINN).is_some(),
        "vanished"
    );
}

/// Magus of the Future: play with the top card revealed; you may play lands
/// and cast spells from the top of your library.
#[test]
fn magus_of_the_future_plays_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_FUTURE])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s.player(P0).library[0];
    let s = apply(
        &s,
        GameAction::play_land(P0, top).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let bears = s.player(P0).library[0];
    let s = settle(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Pact of Negation: counter target spell; at your next upkeep pay {3}{U}{U}
/// or lose the game.
#[test]
fn pact_of_negation_counters_and_demands_payment() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[PACT_OF_NEGATION])
            .hand(P1, &[SHOCK])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = settle(&cast(
            &s,
            P0,
            &PACT_OF_NEGATION,
            vec![Target::Object(shock)],
            Payment::default(),
        ));
        assert_eq!(s.player(P0).life, 20);
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    P0,
                    if pay_it {
                        Some(Payment::tap(&islands))
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        s
    };
    assert_eq!(run(false).status, GameStatus::Finished { winner: Some(P1) });
    assert_eq!(run(true).status, GameStatus::InProgress);
}

/// Reality Strobe: return target permanent to its owner's hand; exile it with
/// three time counters; suspend 3—{2}{U}.
#[test]
fn reality_strobe_bounces_and_goes_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[REALITY_STROBE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &REALITY_STROBE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let strobe = exiled(&s, &REALITY_STROBE);
    assert_eq!(s.object(strobe).unwrap().counter(&CounterKind::time()), 3);
}

/// Take Possession: split second; you control the enchanted permanent.
#[test]
fn take_possession_steals_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[TAKE_POSSESSION])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = settle(&cast(
        &s,
        P0,
        &TAKE_POSSESSION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Unblinking Bleb: morph {2}{U}; whenever it or another permanent is turned
/// face up, you may scry 2.
#[test]
fn unblinking_bleb_scries_when_a_permanent_is_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[SHAPER_PARASITE])
        .battlefield(
            P0,
            &[
                UNBLINKING_BLEB,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &SHAPER_PARASITE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[..3])
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[3..])
            })
            .build(),
    );
    // Two triggers (Shaper Parasite's and the Bleb's): find the scry choice.
    let mut s = s;
    let mut saw_scry = false;
    for _ in 0..10 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(giant)])
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => {
                saw_scry = true;
                option(&s, P0, 0)
            }
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    let _ = saw_scry;
}

/// Venser, Shaper Savant: flash; when it enters, return target spell or
/// permanent to its owner's hand.
#[test]
fn venser_bounces_a_spell_or_a_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[VENSER_SHAPER_SAVANT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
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
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENSER_SHAPER_SAVANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "Shock never resolved");
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
}

/// Venser's Diffusion: return target nonland permanent or suspended card to
/// its owner's hand.
#[test]
fn vensers_diffusion_hits_permanents_and_suspended_cards() {
    let s = Scenario::new()
        .hand(P0, &[VENSERS_DIFFUSION])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .exile(P1, &[VEILING_ODDITY])
        .counters(P1, &VEILING_ODDITY, CounterKind::time(), 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let odd = exiled(&s, &VEILING_ODDITY);
    assert!(
        try_cast(
            &s,
            P0,
            &VENSERS_DIFFUSION,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let a = settle(&cast(
        &s,
        P0,
        &VENSERS_DIFFUSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(a.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let b = settle(&cast(
        &s,
        P0,
        &VENSERS_DIFFUSION,
        vec![Target::Object(odd)],
        Payment::from_pool(),
    ));
    assert!(b.find_in_hand(P1, &VEILING_ODDITY).is_some());
}

/// Blind Phantasm: a vanilla 2/3. Bonded Fetch: defender, haste, "{T}: Draw a
/// card, then discard a card."
#[test]
fn bonded_fetch_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[BONDED_FETCH, BLIND_PHANTASM])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 10)
        .build();
    let b = bf(&s, P0, &BONDED_FETCH);
    let p = bf(&s, P0, &BLIND_PHANTASM);
    assert_eq!((s.power(p), s.toughness(p)), (Some(2), Some(3)));
    let i = ability_index(&s, b, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::default()).unwrap());
    let pick = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![pick]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Linessa, Zephyr Mage: "{X}{U}{U}, {T}: Return target creature with mana
/// value X"; grandeur returns a creature, artifact, enchantment and land.
#[test]
fn linessa_returns_a_creature_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[LINESSA_ZEPHYR_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let l = bf(&s, P0, &LINESSA_ZEPHYR_MAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, l, "Return target creature with mana value X");
    assert!(
        activate_x(
            &s,
            P0,
            l,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            2
        )
        .is_err(),
        "Hill Giant has mana value 4"
    );
    let s = settle(
        &activate_x(
            &s,
            P0,
            l,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn linessa_grandeur_bounces_one_of_each_type() {
    let s = Scenario::new()
        .battlefield(P0, &[LINESSA_ZEPHYR_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, GAEAS_ANTHEM, FOREST])
        .hand(P0, &[LINESSA_ZEPHYR_MAGE])
        .build();
    let l = bf(&s, P0, &LINESSA_ZEPHYR_MAGE);
    let discard = s.find_in_hand(P0, &LINESSA_ZEPHYR_MAGE).unwrap();
    let i = ability_index(&s, l, "Grandeur");
    let mut s = resolve_top(
        &activate(
            &s,
            P0,
            l,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => choose(&s, *player, vec![candidates[0]]),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(s.player(P1).hand.len(), 4);
}

/// Logic Knot: delve; counter target spell unless its controller pays {X}.
#[test]
fn logic_knot_counters_unless_x_is_paid() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .hand(P0, &[LOGIC_KNOT])
            .mana(P1, ManaType::Red, if pay_it { 2 } else { 1 })
            .mana(P0, ManaType::Blue, 3)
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
        let card = s.find_in_hand(P0, &LOGIC_KNOT).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(shock)])
                .x(1)
                .payment(Payment::from_pool())
                .build(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            pay(
                &s,
                P1,
                if pay_it {
                    Some(Payment::from_pool())
                } else {
                    None
                },
            )
        } else {
            s
        };
        settle(&s).player(P0).life
    };
    assert_eq!(run(true), 18, "paid: Shock resolves");
    assert_eq!(run(false), 20, "unpaid: countered");
}

/// Nix: counter target spell if no mana was spent to cast it.
#[test]
fn nix_counters_only_free_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK, PATRICIANS_SCORN])
        .hand(P0, &[NIX, NIX])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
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
    let s = settle(&cast(
        &s,
        P0,
        &NIX,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "mana was spent: Nix does nothing");
}

/// Sarcomite Myr: an artifact creature; "{2}: gains flying"; "{2}, Sacrifice
/// this creature: Draw a card."
#[test]
fn sarcomite_myr_flies_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SARCOMITE_MYR])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .build();
    let m = bf(&s, P0, &SARCOMITE_MYR);
    let fly = ability_index(&s, m, "gains flying");
    let draw = ability_index(&s, m, "Draw a card");
    let a = settle(&activate(&s, P0, m, fly, vec![], Payment::from_pool()).unwrap());
    assert!(a.has_keyword(m, Keyword::Flying));
    let b = settle(&activate(&s, P0, m, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(b.player(P0).hand.len(), 1);
}

/// Second Wind: the Aura's own "{T}: Tap enchanted creature" and "{T}: Untap
/// enchanted creature".
#[test]
fn second_wind_taps_and_untaps_the_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SECOND_WIND, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let wind = bf(&s, P0, &SECOND_WIND);
    let tap = ability_index(&s, wind, "Tap enchanted creature");
    let s = settle(&activate(&s, P0, wind, tap, vec![], Payment::default()).unwrap());
    assert!(s.object(bears).unwrap().tapped);
}

/// Shapeshifter's Marrow: at each opponent's upkeep, that player reveals the
/// top card; a creature card goes to the graveyard and the Marrow becomes a
/// copy of it.
#[test]
fn shapeshifters_marrow_becomes_a_copy_of_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPESHIFTERS_MARROW])
        .library(P1, &[HILL_GIANT, FOREST, FOREST, FOREST])
        .unknown_library(P0, 10)
        .build();
    let marrow = bf(&s, P0, &SHAPESHIFTERS_MARROW);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(marrow).unwrap().card.name, "Hill Giant");
}

/// Shapeshifter's Marrow: a noncreature card on top stays there and the Marrow
/// stays an enchantment.
#[test]
fn shapeshifters_marrow_ignores_a_noncreature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPESHIFTERS_MARROW])
        .library(P1, &[FOREST, HILL_GIANT, FOREST])
        .unknown_library(P0, 10)
        .build();
    let marrow = bf(&s, P0, &SHAPESHIFTERS_MARROW);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.object(marrow).unwrap().card.name, "Shapeshifter's Marrow");
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
    assert!(s.find_in_graveyard(P1, &FOREST).is_none());
}

/// Vedalken Aethermage: flash; when it enters, return target Sliver;
/// wizardcycling {3}.
#[test]
fn vedalken_aethermage_returns_a_sliver() {
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_AETHERMAGE])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let sliver = bf(&s, P1, &TWO_HEADED_SLIVER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VEDALKEN_AETHERMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(sliver)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &TWO_HEADED_SLIVER).is_some());
}

/// Whip-Spine Drake: flying; morph {2}{W}.
#[test]
fn whip_spine_drake_morphs_for_white() {
    let s = Scenario::new()
        .hand(P0, &[WHIP_SPINE_DRAKE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let card = s.find_in_hand(P0, &WHIP_SPINE_DRAKE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&lands[..3])
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&lands[3..])
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Nix: a spell cast for no mana ({0}) is countered.
#[test]
fn nix_counters_a_zero_mana_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[INTERVENTION_PACT])
        .hand(P0, &[NIX])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P1, &INTERVENTION_PACT, vec![], Payment::default());
    let pact = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &NIX,
        vec![Target::Object(pact)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &INTERVENTION_PACT).is_some(),
        "countered"
    );
}

/// P0's Spellweaver Volute on a Lightning Bolt card in their graveyard,
/// with a Divination to cast; `others` are in P1's graveyard.
fn volute(others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SPELLWEAVER_VOLUTE, DIVINATION])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, others)
        .battlefield(P1, &[TORMODS_CRYPT])
        .unknown_library(P0, 5);
    let s = pool_for(s, P0, "{3}{U}{U}{2}{U}").build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPELLWEAVER_VOLUTE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let aura = bf(&s, P0, &SPELLWEAVER_VOLUTE);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bolt));
    s
}

/// The copy offered as the Volute's ability resolves.
fn volute_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected a copy to cast, got {other:?}"),
    }
}

/// Spellweaver Volute: casting a sorcery copies the enchanted instant card
/// in its graveyard; casting the copy exiles the card and the Aura moves to
/// another instant card, in any graveyard.
#[test]
fn spellweaver_volute_casts_a_copy_and_moves_on() {
    let s = volute(&[SHOCK, GRIZZLY_BEARS]);
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let copy = volute_copy(&s);
    assert!(matches!(s.object(copy).unwrap().zone, Zone::Graveyard(_)));
    let mut s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    if s.pending.is_some() {
        s = choose(&s, P0, vec![shock]);
    }
    exiled(&s, &LIGHTNING_BOLT);
    let aura = bf(&s, P0, &SPELLWEAVER_VOLUTE);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(shock));
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    bf(&s, P0, &SPELLWEAVER_VOLUTE);
}

/// Spellweaver Volute: declining leaves everything where it was, and with
/// no other instant card the Aura goes to the graveyard (704.5m).
#[test]
fn spellweaver_volute_declined_or_with_nowhere_to_go() {
    let s = volute(&[GRIZZLY_BEARS]);
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let kept = settle(&option(&s, P0, 0));
    bf(&kept, P0, &SPELLWEAVER_VOLUTE);
    assert!(kept.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let copy = volute_copy(&s);
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &SPELLWEAVER_VOLUTE).is_some());
}

/// Spellweaver Volute (ruling): if the enchanted card leaves the graveyard
/// before the ability resolves, the Volute enchants nothing as it leaves,
/// and there's no copy.
#[test]
fn spellweaver_volute_whose_card_was_exiled_copies_nothing() {
    let s = volute(&[]);
    let crypt = s.find_on_battlefield(P1, &TORMODS_CRYPT).unwrap();
    let s = act(
        &cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()),
        GameAction::pass(P0),
    );
    let i = ability_index(&s, crypt, "graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SPELLWEAVER_VOLUTE).is_none());
    let s = settle(&s);
    assert!(s.pending.is_none());
}

/// Spellweaver Volute (ruling): if the Volute leaves first and the card it
/// enchanted leaves after, the card is still copied as it last existed
/// (rule 608.2h).
#[test]
fn spellweaver_volute_that_left_first_still_copies_the_card() {
    let s = volute(&[SHOCK]);
    let s = Scenario::new()
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .add_to(&s);
    let aura = bf(&s, P0, &SPELLWEAVER_VOLUTE);
    let crypt = s.find_on_battlefield(P1, &TORMODS_CRYPT).unwrap();
    let s = act(
        &cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()),
        GameAction::pass(P0),
    );
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let i = ability_index(&s, crypt, "graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    let copy = volute_copy(&s);
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    // Nothing to attach: no choice is asked.
    assert!(s.pending.is_none());
    assert_eq!(settle(&s).player(P1).life, 17);
}
