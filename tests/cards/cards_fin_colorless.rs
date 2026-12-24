//! Behaviour tests for the colorless Final Fantasy (FIN) cards and lands:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .map(|o| o.counter(&CounterKind::Named(kind.to_string())))
        .unwrap_or(0)
}

/// Taps `crew` to pay a crew cost.
fn crew_payment(crew: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(crew.to_vec())],
        ..Payment::from_pool()
    }
}

/// Crews `vehicle` with `crew` and runs the game to the declare attackers
/// decision (from the precombat main phase).
fn crew_and_reach_attackers(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = resolve_top(&activate(s, P0, vehicle, i, vec![], crew_payment(crew)).unwrap());
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Adventurer's Airship: "Whenever this Vehicle attacks, draw a card, then
/// discard a card."
#[test]
fn adventurers_airship_loots_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ADVENTURERS_AIRSHIP, BEAR_CUB])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let ship = bf(&s, P0, &ADVENTURERS_AIRSHIP);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(ship, Keyword::Flying));
    let s = crew_and_reach_attackers(&s, ship, &[bear]);
    let s = attack(&s, P0, &[ship], P1);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the drawn card");
}

/// Aettir and Priwen: "Equipped creature has base power and toughness X/X,
/// where X is your life total."
#[test]
fn aettir_and_priwen_sets_base_pt_to_your_life_total() {
    for life in [7, 31] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &AETTIR_AND_PRIWEN, P0, &BEAR_CUB)
            .life(P0, life)
            .build();
        let bear = bf(&s, P0, &BEAR_CUB);
        assert_eq!((s.power(bear), s.toughness(bear)), (Some(life), Some(life)));
    }
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, AETTIR_AND_PRIWEN])
        .life(P0, 7)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

/// Blitzball: "{T}: Add one mana of any color."
#[test]
fn blitzball_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[BLITZBALL]).build();
    let ball = bf(&s, P0, &BLITZBALL);
    let i = s
        .characteristics(ball)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, ball, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Blitzball, "GOOOOAAAALLL!": only if an opponent was dealt combat damage
/// by a legendary creature this turn.
#[test]
fn blitzball_draws_two_after_a_legendary_creature_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZBALL, ADELBERT_STEINER])
        .library(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let ball = bf(&s, P0, &BLITZBALL);
    let steiner = bf(&s, P0, &ADELBERT_STEINER);
    let i = ability_index(&s, ball, "GOOOOAAAALLL!");
    assert!(
        activate(&s, P0, ball, i, vec![], Payment::default()).is_err(),
        "nobody has been dealt damage yet"
    );
    let s = hit_unblocked(&s, steiner);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&activate(&s, P0, ball, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(
        s.find_on_battlefield(P0, &BLITZBALL).is_none(),
        "sacrificed"
    );
}

/// Blitzball: combat damage by a creature that isn't legendary doesn't
/// turn it on.
#[test]
fn blitzball_ignores_damage_from_nonlegendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZBALL, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let ball = bf(&s, P0, &BLITZBALL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, ball, "GOOOOAAAALLL!");
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.player(P1).life, 18);
    assert!(activate(&s, P0, ball, i, vec![], Payment::default()).is_err());
}

/// Buster Sword: "Equipped creature gets +3/+2." and, on combat damage to a
/// player, draw a card, then you may cast a spell from your hand with mana
/// value less than or equal to that damage without paying its mana cost.
#[test]
fn buster_sword_draws_and_casts_a_spell_up_to_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BUSTER_SWORD, P0, &BEAR_CUB)
        .hand(P0, &[SERRA_ANGEL, IRON_GIANT])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(4)));
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.player(P1).life, 15);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(cards, vec![angel], "mana value 5 fits, 7 and lands don't");
    let s = cast_from(&s, P0, angel, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Elixir: "This artifact enters tapped."
#[test]
fn elixir_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ELIXIR])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELIXIR, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P0, &ELIXIR)).unwrap().tapped);
}

/// Elixir: "{5}, {T}, Exile this artifact: Shuffle all nonland cards from
/// your graveyard into your library. You gain life equal to the number of
/// cards shuffled into your library this way."
#[test]
fn elixir_shuffles_nonland_cards_from_the_graveyard_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ELIXIR])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let elixir = bf(&s, P0, &ELIXIR);
    let i = ability_index(&s, elixir, "Shuffle all nonland");
    let s = resolve_top(&activate(&s, P0, elixir, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22, "two nonland cards");
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some(), "lands stay");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "not yours"
    );
    exiled(&s, &ELIXIR);
}

/// Excalibur II: "Whenever you gain life, put a charge counter on Excalibur
/// II. Equipped creature gets +1/+1 for each charge counter on Excalibur
/// II." (Instant Ramen gains the life.)
#[test]
fn excalibur_ii_grows_its_creature_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, INSTANT_RAMEN])
        .attached(P0, &EXCALIBUR_II, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let sword = bf(&s, P0, &EXCALIBUR_II);
    let ramen = bf(&s, P0, &INSTANT_RAMEN);
    assert_eq!(s.power(bear), Some(2));
    let i = ability_index(&s, ramen, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, ramen, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, sword, "charge"), 1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Genji Glove: "Equipped creature has double strike. Whenever equipped
/// creature attacks, if it's the first combat phase of the turn, untap it.
/// After this phase, there is an additional combat phase."
#[test]
fn genji_glove_untaps_the_attacker_and_adds_one_combat_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GENJI_GLOVE, P0, &BEAR_CUB)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped, "untapped");
    // Through combat damage to the additional combat phase.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.player(P1).life, 16, "double strike dealt 4");
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty(), "not the first combat phase: no trigger");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 12);
}

/// Instant Ramen: "Flash. When this artifact enters, draw a card."
#[test]
fn instant_ramen_has_flash_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[INSTANT_RAMEN])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = resolve_all(&cast(&s, P0, &INSTANT_RAMEN, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &INSTANT_RAMEN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Iron Giant: "Reach, vigilance, trample".
#[test]
fn iron_giant_has_reach_vigilance_and_trample() {
    let s = Scenario::new().battlefield(P0, &[IRON_GIANT]).build();
    let giant = bf(&s, P0, &IRON_GIANT);
    for k in [Keyword::Reach, Keyword::Vigilance, Keyword::Trample] {
        assert!(s.has_keyword(giant, k));
    }
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(6), Some(6)));
}

/// Lion Heart: "When this Equipment enters, it deals 2 damage to any
/// target. Equipped creature gets +2/+1."
#[test]
fn lion_heart_shocks_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[LION_HEART])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(&s, P0, &LION_HEART, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(), "2/1");
}

#[test]
fn lion_heart_shocks_a_player_and_pumps_its_creature() {
    let s = Scenario::new()
        .hand(P0, &[LION_HEART])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &LION_HEART, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LION_HEART, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
}

/// Lunatic Pandora: "{2}, {T}: Surveil 1."
#[test]
fn lunatic_pandora_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[LUNATIC_PANDORA])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pandora = bf(&s, P0, &LUNATIC_PANDORA);
    let i = ability_index(&s, pandora, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, pandora, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let bear = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Lunatic Pandora: "{6}, {T}, Sacrifice Lunatic Pandora: Destroy target
/// nonland permanent."
#[test]
fn lunatic_pandora_destroys_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[LUNATIC_PANDORA])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let pandora = bf(&s, P0, &LUNATIC_PANDORA);
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let i = ability_index(&s, pandora, "Destroy target");
    assert!(
        activate(
            &s,
            P0,
            pandora,
            i,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pandora,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &LUNATIC_PANDORA).is_some());
}

/// Magic Pot: "When this creature dies, create a Treasure token."
#[test]
fn magic_pot_leaves_a_treasure_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGIC_POT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let pot = bf(&s, P0, &MAGIC_POT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(pot)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &MAGIC_POT).is_none(), "4 toughness");
    let s = Scenario::new()
        .battlefield(P0, &[MAGIC_POT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let pot = bf(&s, P0, &MAGIC_POT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(pot)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(pot)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert!(s.find_in_graveyard(P0, &MAGIC_POT).is_some());
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 1);
}

/// Magic Pot: "{2}, {T}: Exile target card from a graveyard."
#[test]
fn magic_pot_exiles_a_card_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGIC_POT])
        .graveyard(P0, &[ISLAND])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pot = bf(&s, P0, &MAGIC_POT);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, pot, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pot,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Magitek Scythe: on entering, you may attach it to target creature you
/// control; if you do, that creature gains first strike until end of turn
/// and must be blocked this turn if able.
#[test]
fn magitek_scythe_attaches_and_gives_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[MAGITEK_SCYTHE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(&s, P0, &MAGITEK_SCYTHE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = option(&s, P0, 1);
    let scythe = bf(&s, P0, &MAGITEK_SCYTHE);
    assert_eq!(s.object(scythe).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
}

#[test]
fn magitek_scythe_declined_attaches_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MAGITEK_SCYTHE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &MAGITEK_SCYTHE, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = option(&s, P0, 0);
    let scythe = bf(&s, P0, &MAGITEK_SCYTHE);
    assert_eq!(s.object(scythe).unwrap().attached_to, None);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(s.power(bear), Some(2));
}

/// The Regalia: "Haste. Whenever The Regalia attacks, reveal cards from the
/// top of your library until you reveal a land card. Put that card onto the
/// battlefield tapped and the rest on the bottom of your library in a
/// random order."
#[test]
fn the_regalia_puts_the_first_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_REGALIA, BEAR_CUB])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND, FOREST])
        .unknown_library(P1, 3)
        .build();
    let regalia = bf(&s, P0, &THE_REGALIA);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(regalia, Keyword::Haste));
    let s = crew_and_reach_attackers(&s, regalia, &[bear]);
    let s = attack(&s, P0, &[regalia], P1);
    let s = resolve_top(&s);
    let island = bf(&s, P0, &ISLAND);
    assert!(s.object(island).unwrap().tapped);
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(
        s.object(lib[0]).unwrap().card.oracle_id,
        Some(FOREST),
        "the unrevealed card stays on top; the revealed ones go under it"
    );
}

/// Relentless X-ATM092: "This creature can't be blocked except by three or
/// more creatures."
#[test]
fn relentless_x_atm092_needs_three_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[RELENTLESS_X_ATM092])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let robot = bf(&s, P0, &RELENTLESS_X_ATM092);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[robot], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let two = GameAction::declare_blockers(
        P1,
        vec![
            BlockDeclaration {
                blocker: bear,
                attacker: robot,
            },
            BlockDeclaration {
                blocker: lions,
                attacker: robot,
            },
        ],
    )
    .build();
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err(), "two blockers");
    let three = GameAction::declare_blockers(
        P1,
        vec![
            BlockDeclaration {
                blocker: bear,
                attacker: robot,
            },
            BlockDeclaration {
                blocker: lions,
                attacker: robot,
            },
            BlockDeclaration {
                blocker: angel,
                attacker: robot,
            },
        ],
    )
    .build();
    assert!(
        apply(&s, three, &ApplyFlags::NONE).is_ok(),
        "three blockers"
    );
}

/// Relentless X-ATM092: "{8}: Return this card from your graveyard to the
/// battlefield tapped with a finality counter on it."
#[test]
fn relentless_x_atm092_returns_from_the_graveyard_with_a_finality_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[RELENTLESS_X_ATM092])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let card = s.find_in_graveyard(P0, &RELENTLESS_X_ATM092).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let robot = bf(&s, P0, &RELENTLESS_X_ATM092);
    let o = s.object(robot).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::finality()), 1);
}

/// Ring of the Lucii: "{T}: Add {C}{C}."
#[test]
fn ring_of_the_lucii_adds_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[RING_OF_THE_LUCII])
        .build();
    let ring = bf(&s, P0, &RING_OF_THE_LUCII);
    let i = s
        .characteristics(ring)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate(&s, P0, ring, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Ring of the Lucii: "{2}, {T}, Pay 1 life: Tap target nonland permanent."
#[test]
fn ring_of_the_lucii_taps_a_nonland_permanent_for_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[RING_OF_THE_LUCII])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = bf(&s, P0, &RING_OF_THE_LUCII);
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let i = ability_index(&s, ring, "Tap target nonland");
    assert!(
        activate(
            &s,
            P0,
            ring,
            i,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ring,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).life, 19);
}

/// Ultima Weapon: "Whenever equipped creature attacks, destroy target
/// creature an opponent controls. Equipped creature gets +7/+7."
#[test]
fn ultima_weapon_destroys_a_creature_when_its_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &ULTIMA_WEAPON, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(9), Some(9)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// World Map: "{1}, {T}, Sacrifice this artifact: Search your library for a
/// basic land card ..." and "{3}, {T}, Sacrifice this artifact: Search your
/// library for a land card ...".
#[test]
fn world_map_fetches_a_basic_land_or_any_land() {
    let s = Scenario::new()
        .battlefield(P0, &[WORLD_MAP])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND, AZORIUS_GUILDGATE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let map = bf(&s, P0, &WORLD_MAP);
    let basic = ability_index(&s, map, "basic land card");
    let any = ability_index(&s, map, "for a land card");
    let after = resolve_top(&activate(&s, P0, map, basic, vec![], Payment::from_pool()).unwrap());
    match &after.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let forest = find_in_library(&after, P0, &FOREST).unwrap();
            let wastes = find_in_library(&after, P0, &ISLAND).unwrap();
            assert!(candidates.contains(&forest) && candidates.contains(&wastes));
            assert_eq!(candidates.len(), 2, "basic lands only");
        }
        other => panic!("expected a search, got {other:?}"),
    }
    let after = resolve_top(&activate(&s, P0, map, any, vec![], Payment::from_pool()).unwrap());
    match &after.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 3, "any land"),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Summon: Bahamut: flying 9/9; chapters I and II destroy up to one target
/// nonland permanent.
#[test]
fn summon_bahamut_chapter_one_destroys_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_BAHAMUT])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let s = resolve_top(&cast(&s, P0, &SUMMON_BAHAMUT, vec![], Payment::from_pool()));
    let bahamut = bf(&s, P0, &SUMMON_BAHAMUT);
    assert!(s.has_keyword(bahamut, Keyword::Flying));
    assert_eq!((s.power(bahamut), s.toughness(bahamut)), (Some(9), Some(9)));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(island)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_none());
}

/// Summon: Bahamut, chapter III: "Draw two cards."
#[test]
fn summon_bahamut_chapter_three_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_BAHAMUT])
        .counters(P0, &SUMMON_BAHAMUT, CounterKind::lore(), 1)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 10)
        .build();
    // Starts with lore counter I; +1 here is II, and the turn-3 counter III.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "draw step and two");
}

/// Summon: Bahamut, chapter IV: "This creature deals damage equal to the
/// total mana value of other permanents you control to each opponent."
#[test]
fn summon_bahamut_chapter_four_burns_for_the_other_permanents_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_BAHAMUT, SERRA_ANGEL, BEAR_CUB, ISLAND])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &SUMMON_BAHAMUT, CounterKind::lore(), 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 13, "5 + 2 + 0, not the Saga's own 9");
    assert!(
        s.find_in_graveyard(P0, &SUMMON_BAHAMUT).is_some(),
        "sacrificed after IV"
    );
}

// ----- Lands ---------------------------------------------------------------

const ALL_COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

fn is_town(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_subtype("Town")
}

/// The index of the permanent's first mana ability, and all of them.
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// The Towns that enter tapped and tap for one of two colors: "This land
/// enters tapped. {T}: Add {A} or {B}."
#[test]
fn dual_towns_enter_tapped_and_tap_for_their_two_colors() {
    use ManaType::*;
    let towns: [(OracleId, [ManaType; 2]); 10] = [
        (BARON_AIRSHIP_KINGDOM, [Blue, Red]),
        (GOHN_TOWN_OF_RUIN, [Black, Green]),
        (GONGAGA_REACTOR_TOWN, [Red, Green]),
        (GUADOSALAM_FARPLANE_GATEWAY, [Green, Blue]),
        (INSOMNIA_CROWN_CITY, [White, Black]),
        (RABANASTRE_ROYAL_CITY, [Red, White]),
        (SHARLAYAN_NATION_OF_SCHOLARS, [White, Blue]),
        (TRENO_DARK_CITY, [Blue, Black]),
        (VECTOR_IMPERIAL_CAPITAL, [Black, Red]),
        (WINDURST_FEDERATION_CENTER, [Green, White]),
    ];
    for (town, colors) in towns {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&town))
            .build();
        let s = play_land(&s, P0, &town);
        let id = bf(&s, P0, &town);
        assert!(s.object(id).unwrap().tapped, "{town} enters tapped");
        assert!(is_town(&s, id), "{town} is a Town");
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&town))
            .build();
        let id = bf(&s, P0, &town);
        let i = mana_abilities(&s, id)[0];
        for color in ALL_COLORS {
            let result = activate_for_mana(&s, P0, id, i, Payment::default(), color);
            if colors.contains(&color) {
                let next = result.unwrap_or_else(|e| panic!("{town} for {color:?}: {e}"));
                assert_eq!(next.player(P0).mana_pool.get(color), 1);
                assert_eq!(next.player(P0).mana_pool.total(), 1);
            } else {
                assert!(result.is_err(), "{town} can't make {color:?}");
            }
        }
    }
}

/// Adventurer's Inn: "When this land enters, you gain 2 life. {T}: Add {C}."
#[test]
fn adventurers_inn_gains_two_life_and_taps_for_colorless() {
    let s = Scenario::new().hand(P0, &[ADVENTURERS_INN]).build();
    let s = play_land(&s, P0, &ADVENTURERS_INN);
    let inn = bf(&s, P0, &ADVENTURERS_INN);
    assert!(!s.object(inn).unwrap().tapped);
    assert!(is_town(&s, inn));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let i = mana_abilities(&s, inn)[0];
    let s = activate(&s, P0, inn, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Balamb Garden, SeeD Academy: "This land enters tapped. {T}: Add {G} or
/// {U}. {5}{G}{U}, {T}: Transform this land. This ability costs {1} less
/// to activate for each other Town you control."
#[test]
fn balamb_garden_transforms_for_less_with_other_towns() {
    let s = Scenario::new()
        .hand(P0, &[BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE])
        .build();
    let s = play_land(&s, P0, &BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE);
    let garden = bf(&s, P0, &BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE);
    assert!(s.object(garden).unwrap().tapped);
    let transform = |towns: &[OracleId], mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE])
            .battlefield(P0, towns)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let garden = bf(&s, P0, &BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE);
        let i = ability_index(&s, garden, "Transform this land");
        activate(&s, P0, garden, i, vec![], Payment::from_pool()).map(|s| resolve_top(&s))
    };
    assert!(transform(&[], 4).is_err(), "{{5}}{{G}}{{U}} with 4 generic");
    assert!(transform(&[], 5).is_ok());
    assert!(
        transform(&[TRENO_DARK_CITY, ADVENTURERS_INN, FOREST], 3).is_ok(),
        "two other Towns"
    );
    assert!(
        transform(&[TRENO_DARK_CITY, ADVENTURERS_INN, FOREST], 2).is_err(),
        "a Forest isn't a Town"
    );
    // The back face: a legendary 5/4 flying Vehicle with crew 1.
    let s = transform(&[], 5).unwrap();
    let airborne = bf(&s, P0, &BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE);
    assert_eq!(face_name(&s, airborne), "Balamb Garden, Airborne");
    assert!(s.has_keyword(airborne, Keyword::Flying));
    assert_eq!(s.power(airborne), None, "not a creature until crewed");
}

/// Balamb Garden, Airborne: "Whenever Balamb Garden attacks, draw a card."
#[test]
fn balamb_garden_airborne_draws_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_transformed(P0, &[BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let garden = bf(&s, P0, &BALAMB_GARDEN_SEED_ACADEMY_BALAMB_GARDEN_AIRBORNE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = crew_and_reach_attackers(&s, garden, &[bear]);
    assert_eq!((s.power(garden), s.toughness(garden)), (Some(5), Some(4)));
    let s = attack(&s, P0, &[garden], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Capital City: "{T}: Add {C}. {1}, {T}: Add one mana of any color.
/// Cycling {2}"
#[test]
fn capital_city_taps_for_colorless_or_any_color_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[CAPITAL_CITY]).build();
    let city = bf(&s, P0, &CAPITAL_CITY);
    let abilities = mana_abilities(&s, city);
    assert_eq!(abilities.len(), 2);
    let after = activate(&s, P0, city, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // The second ability pays {1} first.
    let s = Scenario::new()
        .battlefield(P0, &[CAPITAL_CITY])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let city = bf(&s, P0, &CAPITAL_CITY);
    let after = activate_for_mana(
        &s,
        P0,
        city,
        abilities[1],
        Payment::from_pool(),
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(after.player(P0).mana_pool.total(), 1, "the {{1}} was spent");
    let s = Scenario::new()
        .hand(P0, &[CAPITAL_CITY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &CAPITAL_CITY).unwrap();
    let i = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CAPITAL_CITY).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Crossroads Village: "This land enters tapped. As it enters, choose a
/// color. {T}: Add one mana of the chosen color."
#[test]
fn crossroads_village_taps_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[CROSSROADS_VILLAGE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play_land(&s, P0, &CROSSROADS_VILLAGE);
    let village = enter_choice_for(&s, &CROSSROADS_VILLAGE);
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(s.object(village).unwrap().tapped);
    assert!(is_town(&s, village));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let i = mana_abilities(&s, village)[0];
    let s = activate(&s, P0, village, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// The Gold Saucer: "{2}, {T}: Flip a coin. If you win the flip, create a
/// Treasure token."
#[test]
fn the_gold_saucer_flips_a_coin_for_a_treasure() {
    let mut results = [false; 2];
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[THE_GOLD_SAUCER])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let saucer = bf(&s, P0, &THE_GOLD_SAUCER);
        let i = ability_index(&s, saucer, "Flip a coin");
        let s = resolve_top(&activate(&s, P0, saucer, i, vec![], Payment::from_pool()).unwrap());
        let treasures = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Treasure Token")
            .count();
        assert!(treasures <= 1);
        results[treasures] = true;
        assert!(s.object(saucer).unwrap().tapped);
    }
    assert_eq!(results, [true, true], "both outcomes happen");
}

/// The Gold Saucer: "{3}, {T}, Sacrifice two artifacts: Draw a card."
#[test]
fn the_gold_saucer_sacrifices_two_artifacts_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GOLD_SAUCER, BLITZBALL, IRON_GIANT, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let saucer = bf(&s, P0, &THE_GOLD_SAUCER);
    let ball = bf(&s, P0, &BLITZBALL);
    let giant = bf(&s, P0, &IRON_GIANT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, saucer, "Sacrifice two artifacts");
    let pay = |sacrifice: &[ObjectId]| Payment {
        additional: sacrifice
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, saucer, i, vec![], pay(&[ball, bear])).is_err(),
        "a Bear isn't an artifact"
    );
    assert!(
        activate(&s, P0, saucer, i, vec![], pay(&[ball])).is_err(),
        "two are required"
    );
    let s = resolve_top(&activate(&s, P0, saucer, i, vec![], pay(&[ball, giant])).unwrap());
    assert!(s.find_in_graveyard(P0, &BLITZBALL).is_some());
    assert!(s.find_in_graveyard(P0, &IRON_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Starting Town: "This land enters tapped unless it's your first, second,
/// or third turn of the game."
#[test]
fn starting_town_enters_untapped_only_on_your_first_three_turns() {
    for (turns, tapped) in [(1, false), (3, false), (4, true), (9, true)] {
        let s = Scenario::new()
            .turns_taken(P0, turns)
            .hand(P0, &[STARTING_TOWN])
            .build();
        let s = play_land(&s, P0, &STARTING_TOWN);
        let town = bf(&s, P0, &STARTING_TOWN);
        assert_eq!(s.object(town).unwrap().tapped, tapped, "turn {turns}");
    }
}

/// Starting Town: "{T}: Add {C}. {T}, Pay 1 life: Add one mana of any
/// color."
#[test]
fn starting_town_taps_for_colorless_or_any_color_for_a_life() {
    let s = Scenario::new().battlefield(P0, &[STARTING_TOWN]).build();
    let town = bf(&s, P0, &STARTING_TOWN);
    let abilities = mana_abilities(&s, town);
    assert_eq!(abilities.len(), 2);
    let after = activate(&s, P0, town, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(after.player(P0).life, 20);
    let after = activate_for_mana(
        &s,
        P0,
        town,
        abilities[1],
        Payment::default(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(after.player(P0).life, 19);
}

/// Wastes: a basic land that taps for {C}.
#[test]
fn wastes_is_a_basic_land_that_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[WASTES]).build();
    let wastes = bf(&s, P0, &WASTES);
    assert!(
        s.characteristics(wastes)
            .unwrap()
            .supertypes
            .contains(&Supertype::Basic)
    );
    let i = mana_abilities(&s, wastes)[0];
    let s = activate(&s, P0, wastes, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Wastes has no land type (rule 205.3i lists none): it isn't a "Wastes".
#[test]
fn wastes_has_no_subtype() {
    let s = Scenario::new().battlefield(P0, &[WASTES]).build();
    let wastes = bf(&s, P0, &WASTES);
    assert!(s.characteristics(wastes).unwrap().subtypes.is_empty());
}

fn in_exile(s: &GameState, oracle: &OracleId) -> ObjectId {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(oracle))
        .expect("not in exile")
}

/// Plays the card on an adventure from exile as a land.
fn play_from_exile(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    act(s, GameAction::play_land(player, card).build())
}

/// The first permanent `p` controls with this name.
fn permanent_named(s: &GameState, p: PlayerId, name: &str) -> Option<ObjectId> {
    s.find_on_battlefield_named(p, name)
}

/// Lindblum, Industrial Regency // Mage Siege (an instant Adventure):
/// "Create a 0/1 black Wizard creature token with 'Whenever you cast a
/// noncreature spell, this token deals 1 damage to each opponent.'"
/// The Town is then played from exile, tapped.
#[test]
fn lindblum_mage_siege_makes_a_wizard_that_pings() {
    let s = Scenario::new()
        .hand(
            P0,
            &[LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Red, 4)
        .build();
    let lindblum = s
        .find_in_hand(P0, &LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, lindblum, vec![], Payment::from_pool()).unwrap());
    let wizard = permanent_named(&s, P0, "Wizard Token").expect("a Wizard token");
    assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(0), Some(1)));
    // A noncreature spell: the Wizard pings.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 20 - 3 - 1);
    let town = in_exile(&s, &LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE);
    let s = play_from_exile(&s, P0, town);
    let land = s
        .find_on_battlefield(P0, &LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE)
        .unwrap();
    assert!(s.object(land).unwrap().tapped);
}

/// Zanarkand, Ancient Metropolis // Lasting Fayth: "Create a 1/1 colorless
/// Hero creature token. Put a +1/+1 counter on it for each land you
/// control."
#[test]
fn zanarkand_lasting_fayth_makes_a_hero_with_a_counter_per_land() {
    let s = Scenario::new()
        .hand(P0, &[ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH])
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let zanarkand = s
        .find_in_hand(P0, &ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, zanarkand, vec![], Payment::from_pool()).unwrap());
    let hero = permanent_named(&s, P0, "Hero Token").expect("a Hero token");
    assert_eq!(
        (s.power(hero), s.toughness(hero)),
        (Some(4), Some(4)),
        "three lands"
    );
    in_exile(&s, &ZANARKAND_ANCIENT_METROPOLIS_LASTING_FAYTH);
}

// ----- Eden, Seat of the Sanctum -------------------------------------------------

/// "{5}, {T}: Mill two cards. Then you may sacrifice this land. When you
/// do, return another target permanent card from your graveyard to your
/// hand." Not Eden itself, nor a nonpermanent card; declining the
/// sacrifice returns nothing.
#[test]
fn eden_mills_then_trades_itself_for_a_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EDEN_SEAT_OF_THE_SANCTUM])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let eden = s
        .find_on_battlefield(P0, &EDEN_SEAT_OF_THE_SANCTUM)
        .unwrap();
    let i = ability_index(&s, eden, "Mill two cards");
    let s = resolve_top(&activate(&s, P0, eden, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2, "milled two");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert!(
        declined
            .find_on_battlefield(P0, &EDEN_SEAT_OF_THE_SANCTUM)
            .is_some()
    );
    let s = choose(&s, P0, vec![eden]);
    let in_gy = |card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let try_target = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_target(in_gy(&EDEN_SEAT_OF_THE_SANCTUM)).is_err(),
        "another"
    );
    assert!(
        try_target(in_gy(&LIGHTNING_BOLT)).is_err(),
        "a permanent card"
    );
    let s = resolve_top(&try_target(in_gy(&BEAR_CUB)).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

// ----- PuPu UFO ---------------------------------------------------------------

/// "{T}: You may put a land card from your hand onto the battlefield." It
/// isn't a land play.
#[test]
fn pupu_ufo_puts_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[PUPU_UFO])
        .hand(P0, &[FOREST, BEAR_CUB])
        .build();
    let ufo = s.find_on_battlefield(P0, &PUPU_UFO).unwrap();
    assert!(s.has_keyword(ufo, Keyword::Flying));
    let i = ability_index(&s, ufo, "put a land card");
    let s = resolve_top(&activate(&s, P0, ufo, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 0);
}

/// "{3}: Until end of turn, this creature's base power becomes equal to the
/// number of Towns you control." Only the power: it stays a 2/4.
#[test]
fn pupu_ufo_base_power_counts_towns() {
    let s = Scenario::new()
        .battlefield(P0, &[PUPU_UFO])
        .battlefield(
            P0,
            &[
                ISHGARD_THE_HOLY_SEE_FAITH_GRIEF,
                MIDGAR_CITY_OF_MAKO_REACTOR_RAID,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ufo = s.find_on_battlefield(P0, &PUPU_UFO).unwrap();
    assert_eq!((s.power(ufo), s.toughness(ufo)), (Some(0), Some(4)));
    let i = ability_index(&s, ufo, "base power");
    let s = resolve_top(&activate(&s, P0, ufo, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(ufo), s.toughness(ufo)), (Some(2), Some(4)));
}

// ----- Clive's Hideaway ---------------------------------------------------------

/// Plays Clive's Hideaway with `library` on top, hides away `hidden`
/// (Hideaway 4) and returns the state and the Hideaway's id. Azusa lets a
/// second land be played this turn; `legends` are the other legendary
/// creatures on the battlefield.
fn hide_away(
    library: &[OracleId],
    hidden: &OracleId,
    legends: &[OracleId],
) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[CLIVES_HIDEAWAY])
        .battlefield(P0, &[AZUSA_LOST_BUT_SEEKING])
        .battlefield(P0, legends)
        .library(P0, library)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&play_land(&s, P0, &CLIVES_HIDEAWAY));
    let card = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(hidden))
        .unwrap();
    let s = choose(&s, P0, vec![card]);
    let hideaway = s.find_on_battlefield(P0, &CLIVES_HIDEAWAY).unwrap();
    (s, hideaway)
}

const THREE_MORE_LEGENDS: [OracleId; 3] = [RUFUS_SHINRA, RED_HULK, RHINO_BARRELING_BRUTE];

/// "Hideaway 4": the top four are looked at, one exiled face down (its
/// controller may look at it), the rest put on the bottom.
#[test]
fn clives_hideaway_hides_a_card_away() {
    let (s, hideaway) = hide_away(
        &[BEAR_CUB, FOREST, ISLAND, MOUNTAIN, PLAINS],
        &MOUNTAIN,
        &[],
    );
    let hidden = s.object(hideaway).unwrap().exiled_with[0];
    assert!(s.object(hidden).unwrap().face_down);
    assert!(s.visible_to(hidden, P0) && !s.visible_to(hidden, P1));
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Plains",
        "the other three went to the bottom"
    );
    // {T}: Add {C}.
    let s = act(&s, GameAction::activate(P0, hideaway, 1).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// "{2}, {T}: You may play the exiled card without paying its mana cost if
/// you control four or more legendary creatures." A spell is cast for
/// free.
#[test]
fn clives_hideaway_casts_the_hidden_spell_for_free() {
    let (s, hideaway) = hide_away(
        &[SERRA_ANGEL, FOREST, ISLAND, MOUNTAIN],
        &SERRA_ANGEL,
        &THREE_MORE_LEGENDS,
    );
    let i = ability_index(&s, hideaway, "play the exiled card");
    let s = resolve_top(&activate(&s, P0, hideaway, i, vec![], Payment::from_pool()).unwrap());
    let angel = s.object(hideaway).unwrap().exiled_with[0];
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let s = cast_from(
        &s,
        P0,
        angel,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// A hidden land is played (a land play: Azusa's extra one here).
#[test]
fn clives_hideaway_plays_the_hidden_land() {
    let (s, hideaway) = hide_away(
        &[FOREST, ISLAND, MOUNTAIN, PLAINS],
        &FOREST,
        &THREE_MORE_LEGENDS,
    );
    let i = ability_index(&s, hideaway, "play the exiled card");
    let s = resolve_top(&activate(&s, P0, hideaway, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 2);
}

/// With fewer than four legendary creatures, nothing is played.
#[test]
fn clives_hideaway_needs_four_legendary_creatures() {
    let (s, hideaway) = hide_away(
        &[SERRA_ANGEL, FOREST, ISLAND, MOUNTAIN],
        &SERRA_ANGEL,
        &[RUFUS_SHINRA, RED_HULK],
    );
    let i = ability_index(&s, hideaway, "play the exiled card");
    let s = resolve_top(&activate(&s, P0, hideaway, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 1, "still hidden");
}

// ----- Adventure Towns ---------------------------------------------------------

/// Ishgard, the Holy See: "This land enters tapped. {T}: Add {W}." //
/// Faith & Grief: "Return up to two target artifact and/or enchantment
/// cards from your graveyard to your hand." Then the Town is played from
/// exile, tapped.
#[test]
fn ishgard_returns_two_cards_then_is_played_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[ISHGARD_THE_HOLY_SEE_FAITH_GRIEF])
        .graveyard(P0, &[SOL_RING, PACIFISM, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let ishgard = s
        .find_in_hand(P0, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF)
        .unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            ishgard,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card isn't an artifact or enchantment"
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            ishgard,
            vec![Target::Object(ring), Target::Object(pacifism)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    let town = in_exile(&s, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF);
    let s = play_from_exile(&s, P0, town);
    let land = s
        .find_on_battlefield(P0, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF)
        .unwrap();
    assert!(s.object(land).unwrap().tapped, "it enters tapped");
    assert!(s.characteristics(land).unwrap().has_subtype("Town"));
}

/// Ishgard played from the hand is a tapped land that taps for {W}.
#[test]
fn ishgard_is_a_tapped_town_that_taps_for_white() {
    let s = Scenario::new()
        .hand(P0, &[ISHGARD_THE_HOLY_SEE_FAITH_GRIEF])
        .build();
    let s = play_land(&s, P0, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF);
    let land = s
        .find_on_battlefield(P0, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF)
        .unwrap();
    assert!(s.object(land).unwrap().tapped);
    let untapped = Scenario::new()
        .battlefield(P0, &[ISHGARD_THE_HOLY_SEE_FAITH_GRIEF])
        .build();
    let land = untapped
        .find_on_battlefield(P0, &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF)
        .unwrap();
    let s = act(&untapped, GameAction::activate(P0, land, 1).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Jidoor, Aristocratic Capital // Overture: "Target opponent mills half
/// their library, rounded down."
#[test]
fn jidoor_overture_mills_half_the_opponents_library() {
    let s = Scenario::new()
        .hand(P0, &[JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE])
        .unknown_library(P1, 7)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let jidoor = s
        .find_in_hand(P0, &JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            jidoor,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 4, "3 of 7 milled");
    assert_eq!(s.player(P1).graveyard.len(), 3);
    in_exile(&s, &JIDOOR_ARISTOCRATIC_CAPITAL_OVERTURE);
}

/// Midgar, City of Mako // Reactor Raid: "You may sacrifice an artifact or
/// creature. If you do, draw two cards." Both branches.
#[test]
fn midgar_reactor_raid_sacrifices_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[MIDGAR_CITY_OF_MAKO_REACTOR_RAID])
        .battlefield(P0, &[SOL_RING, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let midgar = s
        .find_in_hand(P0, &MIDGAR_CITY_OF_MAKO_REACTOR_RAID)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, midgar, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&ring) && candidates.contains(&bear));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    in_exile(&s, &MIDGAR_CITY_OF_MAKO_REACTOR_RAID);
}

/// A 2/2 with "when this creature dies, you gain 1 life" and "whenever
/// another creature dies, you gain 1 life".
fn dier() -> CardDefinition {
    CardDefinition::creature(OracleId::new("dier"), "Dier", "{1}", &[], 2, 2)
        .with_ability(Ability::when_dies(Effect::gain_life(1)))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        ))
}

/// The Masamune: the equipped creature has first strike only while
/// attacking.
#[test]
fn the_masamune_gives_first_strike_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_MASAMUNE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// The Masamune: a creature dying makes the equipped creature's dies
/// abilities trigger an additional time, its own included (it looks back
/// as it dies, rule 603.10a).
#[test]
fn the_masamune_makes_dies_abilities_trigger_twice() {
    let s = Scenario::new()
        .permanent(P0, dier())
        .attached(P0, &THE_MASAMUNE, P0, &OracleId::new("dier"))
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 22, "another creature died: twice");
    let dier = s.find_on_battlefield_named(P0, "Dier").unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(dier)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 24, "its own dying: twice");
}

/// The Masamune: a triggered ability of an emblem you own triggers an
/// additional time when a creature dying causes it; the Equipment itself
/// does nothing when unattached.
#[test]
fn the_masamune_doubles_an_emblems_dies_ability() {
    let emblem_maker = CardDefinition::sorcery(OracleId::new("maker"), "Emblem Maker", "{0}")
        .spell(
            vec![],
            Effect::CreateEmblem {
                abilities: vec![Ability::triggered(
                    Trigger::dies(ObjectFilter::creature()),
                    vec![],
                    Effect::gain_life(1),
                )],
                player: PlayerRef::Controller,
            },
        );
    let position = |equipped: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, emblem_maker.clone())
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        let sc = if equipped {
            sc.attached(P0, &THE_MASAMUNE, P0, &GRIZZLY_BEARS)
        } else {
            sc.battlefield(P0, &[THE_MASAMUNE])
        };
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("maker"),
            vec![],
            Payment::from_pool(),
        ));
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        );
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(position(true).player(P0).life, 22);
    assert_eq!(position(false).player(P0).life, 21);
}

fn ultima_blights(owner: PlayerId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ULTIMA_ORIGIN_OF_OBLIVION])
        .battlefield(owner, &[FOREST])
        .build();
    let ultima = s
        .find_on_battlefield(P0, &ULTIMA_ORIGIN_OF_OBLIVION)
        .unwrap();
    let forest = s.find_on_battlefield(owner, &FOREST).unwrap();
    let s = attack(&s, P0, &[ultima], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    (resolve_top(&s), forest)
}

fn tap_for_mana(s: &GameState, player: PlayerId, land: ObjectId) -> GameState {
    let index = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability");
    activate(s, player, land, index, vec![], Payment::default()).unwrap()
}

#[test]
fn ultima_blights_a_land_into_a_colorless_source() {
    let (s, forest) = ultima_blights(P1);
    let chars = s.characteristics(forest).unwrap();
    assert!(!chars.has_subtype("Forest"));
    assert!(chars.is_land());
    let mana: Vec<_> = s
        .abilities_of(forest)
        .into_iter()
        .filter(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .collect();
    assert_eq!(mana.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = tap_for_mana(&s, P1, forest);
    // Ultima's other ability is for its controller's lands only.
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.player(P1).mana_pool.total(), 1);
}

#[test]
fn ultima_adds_an_additional_colorless_for_your_lands() {
    let (s, forest) = ultima_blights(P0);
    let s = tap_for_mana(&s, P0, forest);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn ultima_doesnt_add_for_colored_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTIMA_ORIGIN_OF_OBLIVION, FOREST, RELIQUARY_TOWER])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let tower = s.find_on_battlefield(P0, &RELIQUARY_TOWER).unwrap();
    let s = tap_for_mana(&s, P0, forest);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = tap_for_mana(&s, P0, tower);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn monks_fist_job_select_makes_a_two_one_monk() {
    let s = Scenario::new()
        .hand(P0, &[MONKS_FIST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MONKS_FIST, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s.find_on_battlefield_named(P0, "Hero Token").unwrap();
    let fist = s.find_on_battlefield(P0, &MONKS_FIST).unwrap();
    assert_eq!(s.object(fist).unwrap().attached_to, Some(hero));
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(1)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Monk"));
}
