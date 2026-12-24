//! Behaviour tests for the colorless Dissension (DIS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Magewright's Stone: "{1}, {T}: Untap target creature that has an
/// activated ability with {T} in its cost." It untaps Llanowar Elves (a
/// {T} mana ability) but can't target Grizzly Bears.
#[test]
fn magewrights_stone_untaps_a_tapper() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGEWRIGHTS_STONE])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stone = s.find_on_battlefield(P0, &MAGEWRIGHTS_STONE).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, stone, "{1}, {T}: Untap");
    assert!(
        activate(
            &s,
            P0,
            stone,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stone,
            index,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(elves).unwrap().tapped);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn lands(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_land() && !o.tapped)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack: a sacrifice or discard choice takes the first
/// candidates, a "choose objects" takes `pick`, optional choices say yes.
fn resolve(s: &GameState, pick: &[ObjectId]) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::Sacrifice {
                        count, candidates, ..
                    },
                ..
            }) => choose(&s, player, candidates.into_iter().take(count).collect()),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    s.player(player).hand.iter().take(count).copied().collect();
                choose(&s, player, hand)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => choose(
                &s,
                player,
                candidates
                    .into_iter()
                    .filter(|c| pick.contains(c))
                    .collect(),
            ),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// The Signets: "{1}, {T}: Add" both colors.
#[test]
fn signets_add_two_colors() {
    for (signet, a, b) in [
        (AZORIUS_SIGNET, ManaType::White, ManaType::Blue),
        (RAKDOS_SIGNET, ManaType::Black, ManaType::Red),
        (SIMIC_SIGNET, ManaType::Green, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&signet))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = bf(&s, P0, &signet);
        let s = activate_for_mana(&s, P0, id, 0, Payment::from_pool(), a).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(a), 1);
        assert_eq!(s.player(P0).mana_pool.get(b), if a == b { 2 } else { 1 });
        assert!(s.object(id).unwrap().tapped);
    }
}

/// The karoos: enter tapped, return a land you control (itself with no other
/// land), tap for two colors.
#[test]
fn karoos_bounce_a_land_and_tap_for_two_colors() {
    for (karoo, a, b) in [
        (AZORIUS_CHANCERY, ManaType::White, ManaType::Blue),
        (RAKDOS_CARNARIUM, ManaType::Black, ManaType::Red),
        (SIMIC_GROWTH_CHAMBER, ManaType::Green, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, std::slice::from_ref(&karoo))
            .build();
        let forest = bf(&s, P0, &FOREST);
        let s = play_land(&s, P0, &karoo);
        let s = resolve(&s, &[forest]);
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "the Forest returned");
        let land = bf(&s, P0, &karoo);
        assert!(s.object(land).unwrap().tapped, "enters tapped");
        // Untapped, it makes both colors.
        let s2 = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&karoo))
            .build();
        let land = bf(&s2, P0, &karoo);
        let s2 = activate_for_mana(&s2, P0, land, 2, Payment::default(), a).unwrap();
        assert_eq!(s2.player(P0).mana_pool.get(a), 1);
        assert_eq!(s2.player(P0).mana_pool.get(b), 1);
    }
    // With no other land it returns itself.
    let s = Scenario::new().hand(P0, &[RAKDOS_CARNARIUM]).build();
    let s = play_land(&s, P0, &RAKDOS_CARNARIUM);
    let s = resolve(&s, &[]);
    assert!(s.find_in_hand(P0, &RAKDOS_CARNARIUM).is_some());
}

/// Bronze Bombshell: when a player other than its owner controls it, they
/// sacrifice it and it deals 7 damage to them.
#[test]
fn bronze_bombshell_blows_up_in_a_thiefs_hands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRONZE_BOMBSHELL])
        .hand(P1, &[ACT_OF_TREASON])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bomb = bf(&s, P0, &BRONZE_BOMBSHELL);
    let s = resolve_top(&cast(
        &s,
        P1,
        &ACT_OF_TREASON,
        vec![Target::Object(bomb)],
        Payment::from_pool(),
    ));
    let s = resolve(&s, &[]);
    assert!(s.find_on_battlefield(P1, &BRONZE_BOMBSHELL).is_none());
    assert!(
        s.find_in_graveyard(P0, &BRONZE_BOMBSHELL).is_some(),
        "goes to its owner's graveyard"
    );
    assert_eq!(s.player(P1).life, 13, "7 damage to the thief");
    assert_eq!(s.player(P0).life, 20);
}

/// Evolution Vat: "{3}, {T}: Tap target creature and put a +1/+1 counter on
/// it. Until end of turn, that creature gains '{2}{G}{U}: Double the number of
/// +1/+1 counters on this creature.'"
#[test]
fn evolution_vat_taps_adds_a_counter_and_grants_doubling() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLUTION_VAT, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vat = bf(&s, P0, &EVOLUTION_VAT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vat,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let counters = |s: &GameState| {
        s.object(bears)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0)
    };
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(counters(&s), 2);
    let i = ability_index(&s, bears, "Double the number");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s), 4, "doubled");
}

/// Muse Vessel: exile a card from a player's hand, then play a card exiled
/// with it this turn.
#[test]
fn muse_vessel_exiles_a_card_and_lets_you_play_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MUSE_VESSEL])
        .hand(P1, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let vessel = bf(&s, P0, &MUSE_VESSEL);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, vessel, "exiles a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vessel,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // The target player chooses their card.
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
    let j = ability_index(&s, vessel, "Choose a card exiled");
    let s = resolve_top(&activate(&s, P0, vessel, j, vec![], Payment::from_pool()).unwrap());
    let s = resolve(&s, &[]);
    let exiled = exiled_owned_by(&s, P1)[0];
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rakdos Riteknife: +1/+0 for each blood counter, a granted
/// "{T}, Sacrifice a creature: Put a blood counter", and a sacrifice ability.
#[test]
fn rakdos_riteknife_collects_blood_and_makes_the_opponent_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .attached(P0, &RAKDOS_RITEKNIFE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let knife = bf(&s, P0, &RAKDOS_RITEKNIFE);
    let i = ability_index(&s, bears, "blood counter");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(elves)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.power(bears), Some(3), "one blood counter: +1/+0");
    let j = ability_index(&s, knife, "Target player sacrifices");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            knife,
            j,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve(&s, &[]);
    assert!(s.find_in_graveyard(P0, &RAKDOS_RITEKNIFE).is_some());
    assert_eq!(
        s.permanents().filter(|o| o.controller == P1).count(),
        1,
        "one permanent for the one blood counter"
    );
}

/// Skullmead Cauldron: "{T}: You gain 1 life." and "{T}, Discard a card: You
/// gain 3 life."
#[test]
fn skullmead_cauldron_gains_one_or_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULLMEAD_CAULDRON])
        .hand(P0, &[PLAINS])
        .build();
    let cauldron = bf(&s, P0, &SKULLMEAD_CAULDRON);
    let one = resolve_top(&activate(&s, P0, cauldron, 0, vec![], Payment::default()).unwrap());
    assert_eq!(one.player(P0).life, 21);
    let card = s.find_in_hand(P0, &PLAINS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let three = resolve_top(&activate(&s, P0, cauldron, 1, vec![], payment).unwrap());
    assert_eq!(three.player(P0).life, 23);
    assert!(three.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Transguild Courier: "is all colors".
#[test]
fn transguild_courier_is_all_five_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSGUILD_COURIER])
        .build();
    let courier = bf(&s, P0, &TRANSGUILD_COURIER);
    assert_eq!(s.characteristics(courier).unwrap().colors.len(), 5);
    assert_eq!((s.power(courier), s.toughness(courier)), (Some(3), Some(3)));
}

/// Walking Archive: enters with a +1/+1 counter; at each player's upkeep that
/// player draws a card for each +1/+1 counter on it.
#[test]
fn walking_archive_draws_for_each_player_each_upkeep() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[WALKING_ARCHIVE])
        .counters(P0, &WALKING_ARCHIVE, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let archive = bf(&s, P0, &WALKING_ARCHIVE);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "two counters: two cards at upkeep"
    );
    assert!(s.has_keyword(archive, Keyword::Defender));
    // The opponent's upkeep draws for them too.
    let s = Scenario::new()
        .step(Step::Untap)
        .active_player(P1)
        .battlefield(P0, &[WALKING_ARCHIVE])
        .counters(P0, &WALKING_ARCHIVE, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);

    // It enters with a counter, and {2}{W}{U} adds another.
    let s = Scenario::new()
        .hand(P0, &[WALKING_ARCHIVE])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WALKING_ARCHIVE,
        vec![],
        Payment::from_pool(),
    ));
    let archive = bf(&s, P0, &WALKING_ARCHIVE);
    assert_eq!(s.power(archive), Some(2));
    let i = ability_index(&s, archive, "Put a +1/+1");
    let s = resolve_top(&activate(&s, P0, archive, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(archive), Some(3));
}

/// Novijen, Heart of Progress: "{G}{U}, {T}: Put a +1/+1 counter on each
/// creature that entered this turn."
#[test]
fn novijen_counters_only_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NOVIJEN_HEART_OF_PROGRESS, LLANOWAR_ELVES])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let novijen = bf(&s, P0, &NOVIJEN_HEART_OF_PROGRESS);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, novijen, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, novijen, i, vec![], Payment::from_pool()).unwrap());
    let counters = |id| {
        s.object(id)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(counters(bears), 1);
    assert_eq!(counters(elves), 0);
}

/// Pillar of the Paruns: mana only for multicolored spells.
#[test]
fn pillar_of_the_paruns_mana_casts_only_multicolored_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PILLAR_OF_THE_PARUNS, ISLAND])
        .hand(P0, &[AZORIUS_FIRST_WING])
        .build();
    let pillar = bf(&s, P0, &PILLAR_OF_THE_PARUNS);
    let island = bf(&s, P0, &ISLAND);
    let s = activate_for_mana(&s, P0, pillar, 0, Payment::default(), ManaType::White).unwrap();
    // {W}{U}: the Pillar's W and the Island's U.
    let ok = try_cast(&s, P0, &AZORIUS_FIRST_WING, vec![], Payment::tap(&[island]));
    assert!(ok.is_ok());
    // A mono-colored spell can't use it.
    let s = Scenario::new()
        .battlefield(P0, &[PILLAR_OF_THE_PARUNS, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let pillar = bf(&s, P0, &PILLAR_OF_THE_PARUNS);
    let forest = bf(&s, P0, &FOREST);
    let s = activate_for_mana(&s, P0, pillar, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&[forest])).is_err(),
        "the restricted mana can't pay for Grizzly Bears"
    );
}

/// Prahv, Spires of Order: "{4}{W}{U}, {T}: Prevent all damage a source of
/// your choice would deal this turn."
#[test]
fn prahv_prevents_all_damage_from_a_chosen_source() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(
            P0,
            &[
                PRAHV_SPIRES_OF_ORDER,
                PLAINS,
                ISLAND,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let prahv = bf(&s, P0, &PRAHV_SPIRES_OF_ORDER);
    let lands: Vec<ObjectId> = lands(&s, P0).into_iter().filter(|l| *l != prahv).collect();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, prahv, "Prevent all damage");
    let s = resolve_top(&activate(&s, P0, prahv, i, vec![], Payment::tap(&lands)).unwrap());
    let s = resolve(&s, &[giant]);
    let s = advance_until(&s, |s| {
        s.player(P0).life < 20 || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(
        s.player(P0).life,
        18,
        "the Giant's 3 is prevented; the Bears' 2 isn't"
    );
}

/// Rix Maadi, Dungeon Palace: "{1}{B}{R}, {T}: Each player discards a card.
/// Activate only as a sorcery."
#[test]
fn rix_maadi_makes_each_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[RIX_MAADI_DUNGEON_PALACE])
        .hand(P0, &[PLAINS])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let rix = bf(&s, P0, &RIX_MAADI_DUNGEON_PALACE);
    let i = ability_index(&s, rix, "Each player discards");
    let s = resolve_top(&activate(&s, P0, rix, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve(&s, &[]);
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
}

/// Muse Vessel ruling: only cards exiled with this Vessel can be played.
#[test]
fn muse_vessel_ignores_cards_exiled_with_another_vessel() {
    let s = Scenario::new()
        .battlefield(P0, &[MUSE_VESSEL, MUSE_VESSEL])
        .hand(P1, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let vessels: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Muse Vessel")
        .map(|o| o.id)
        .collect();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, vessels[0], "exiles a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vessels[0],
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P1, vec![bears]);
    let exiled = exiled_owned_by(&s, P1)[0];
    let j = ability_index(&s, vessels[1], "Choose a card exiled");
    let s = resolve_top(&activate(&s, P0, vessels[1], j, vec![], Payment::from_pool()).unwrap());
    let s = resolve(&s, &[]);
    assert!(
        cast_from(&s, P0, exiled, vec![], Payment::from_pool()).is_err(),
        "exiled with the other Vessel"
    );
}
