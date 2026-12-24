//! Modern Horizons (mh1): the multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 attacks with Grizzly Bears that nobody blocks, then brings `ninja` in
/// with ninjutsu, paid from the pool `cost`: the state once it's attacking.
fn ninja_in(scenario: Scenario, ninja: &OracleId, cost: &[(ManaType, u32)]) -> GameState {
    let s = scenario
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, std::slice::from_ref(ninja))
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let mut extra = Scenario::new();
    for (kind, n) in cost {
        extra = extra.mana(P0, *kind, *n);
    }
    let pool = extra.build().player(P0).mana_pool.clone();
    let mut s = s.clone();
    s.player_mut(P0).mana_pool = pool;
    let card = s.find_in_hand(P0, ninja).unwrap();
    let index = ability_index(&s, card, "Ninjutsu");
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bears)],
        ..Payment::from_pool()
    };
    resolve_top(&activate(&s, P0, card, index, vec![], payment).unwrap())
}

/// Abominable Treefolk: its size counts every snow permanent you control,
/// itself included, in any zone; entering, it taps and holds down a creature
/// an opponent controls.
#[test]
fn abominable_treefolk_counts_snow_and_holds_a_creature_down() {
    let s = Scenario::new()
        .hand(P0, &[ABOMINABLE_TREEFOLK])
        .battlefield(P0, &[SNOW_COVERED_FOREST, SNOW_COVERED_ISLAND, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SNOW_COVERED_ISLAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let in_hand = s.find_in_hand(P0, &ABOMINABLE_TREEFOLK).unwrap();
    assert_eq!(pt(&s, in_hand), (2, 2), "in every zone");
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ABOMINABLE_TREEFOLK, vec![]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert_eq!(pt(&s, bf(&s, P0, &ABOMINABLE_TREEFOLK)), (3, 3));
    assert!(s.object(theirs).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(theirs).unwrap().tapped, "it didn't untap");
}

/// Cloudshredder Sliver: your Slivers, itself included, fly and have haste.
#[test]
fn cloudshredder_sliver_grants_flying_and_haste_to_your_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSHREDDER_SLIVER, GALERIDER_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[GALERIDER_SLIVER])
        .build();
    for card in [CLOUDSHREDDER_SLIVER, GALERIDER_SLIVER] {
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Flying));
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Haste));
    }
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &GALERIDER_SLIVER), Keyword::Haste));
}

/// Collected Conjuring: up to two sorceries with mana value 3 or less, each
/// judged alone; the rest go to the bottom.
#[test]
fn collected_conjuring_casts_two_cheap_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTED_CONJURING])
        .library(
            P0,
            &[
                DIVINATION,
                LAVA_SPIKE,
                LIGHTNING_BOLT,
                CRUEL_EDICT,
                FOREST,
                TOOTH_AND_NAIL,
                ISLAND,
                PLAINS,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &COLLECTED_CONJURING, vec![]);
    let try_it = |s: &GameState, card: &OracleId, targets: Vec<Target>| {
        cast_from(s, P0, exiled(s, card), targets, free())
    };
    assert!(try_it(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]).is_err());
    assert!(try_it(&s, &TOOTH_AND_NAIL, vec![]).is_err(), "mana value 7");
    let s = try_it(&s, &DIVINATION, vec![]).unwrap();
    let s = try_it(&s, &LAVA_SPIKE, vec![Target::Player(P1)]).unwrap();
    // Two is the limit: Cruel Edict isn't offered.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.exile.len(), 0);
    assert_eq!(s.player(P0).library.len(), 7);
    let bottom: Vec<_> = s.player(P0).library[3..].to_vec();
    assert!(bottom.contains(&find_in_library(&s, P0, &CRUEL_EDICT).unwrap()));
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew from the top");
}

/// Collected Conjuring: casting none is allowed.
#[test]
fn collected_conjuring_may_cast_nothing() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTED_CONJURING])
        .library(P0, &[DIVINATION, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &COLLECTED_CONJURING, vec![]);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.stack.is_empty());
}

/// Etchings of the Chosen: +1/+1 for the chosen type; a creature of that
/// type is sacrificed to make any creature of yours indestructible.
#[test]
fn etchings_of_the_chosen_pumps_and_sacrifices_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[ETCHINGS_OF_THE_CHOSEN])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &ETCHINGS_OF_THE_CHOSEN, vec![]);
    let s = name(&s, P0, "Bear");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, giant), (3, 3), "a Giant isn't pumped");
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let etchings = bf(&s, P0, &ETCHINGS_OF_THE_CHOSEN);
    let i = ability_index(&s, etchings, "indestructible");
    let use_it = |what: ObjectId, target: ObjectId| {
        activate(
            &s,
            P0,
            etchings,
            i,
            vec![Target::Object(target)],
            sacrificing(what),
        )
    };
    assert!(use_it(giant, bears).is_err(), "not of the chosen type");
    let s = resolve_top(&use_it(bears, giant).unwrap());
    assert!(s.has_keyword(giant, Keyword::Indestructible));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Fallen Shinobi: its damage exiles the player's top two cards, playable
/// this turn for free with the usual timing, a land as the turn's land.
#[test]
fn fallen_shinobi_plays_the_exiled_cards_for_free() {
    let s = ninja_in(
        Scenario::new().library(P1, &[DIVINATION, FOREST, PLAINS]),
        &FALLEN_SHINOBI,
        &[(ManaType::Blue, 3), (ManaType::Black, 1)],
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 15);
    let s = settle(&s);
    let (sorcery, land) = (exiled(&s, &DIVINATION), exiled(&s, &FOREST));
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(
        cast_from(&s, P0, sorcery, vec![], free()).is_err(),
        "a sorcery waits for the main phase"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = cast_from(&s, P0, sorcery, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Fallen Shinobi: only until end of turn; what isn't played stays exiled.
#[test]
fn fallen_shinobi_cards_stay_exiled_after_the_turn() {
    let s = ninja_in(
        Scenario::new()
            .unknown_library(P0, 5)
            .library(P1, &[LIGHTNING_BOLT, FOREST, PLAINS, PLAINS, PLAINS]),
        &FALLEN_SHINOBI,
        &[(ManaType::Blue, 3), (ManaType::Black, 1)],
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = act(&s, GameAction::pass(P1));
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err());
}

/// The First Sliver: cascade, and your Sliver spells have it only while the
/// First Sliver is on the battlefield.
#[test]
fn the_first_sliver_gives_sliver_spells_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRST_SLIVER])
        .hand(P0, &[CLOUDSHREDDER_SLIVER, GRIZZLY_BEARS])
        .library(P0, &[LLANOWAR_ELVES, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let t = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(t.stack.len(), 1, "a Bear has no cascade");
    let pool = Payment::from_pool().with_pool(vec![0, 1]);
    let s = cast(&s, P0, &CLOUDSHREDDER_SLIVER, vec![], pool);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let elves = exiled(&s, &LLANOWAR_ELVES);
    let s = settle(&cast_from(&s, P0, elves, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &CLOUDSHREDDER_SLIVER).is_some());
}

/// Ruling: a Sliver cast with The First Sliver's own cascade doesn't have
/// cascade: The First Sliver is still on the stack.
#[test]
fn the_first_slivers_own_cascade_finds_a_sliver_without_cascade() {
    let mut scenario = Scenario::new()
        .hand(P0, &[THE_FIRST_SLIVER])
        .library(P0, &[FOREST, CLOUDSHREDDER_SLIVER, FOREST]);
    for kind in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        scenario = scenario.mana(P0, kind, 1);
    }
    let s = scenario.build();
    let s = cast(&s, P0, &THE_FIRST_SLIVER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let found = exiled(&s, &CLOUDSHREDDER_SLIVER);
    let s = cast_from(&s, P0, found, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "two spells and no trigger");
}

/// Hogaak: no amount of mana casts it. Creatures and graveyard cards do,
/// delve paying only the generic part.
#[test]
fn hogaak_is_cast_with_no_mana_at_all() {
    let position = |bears: usize, yard: usize, lands: usize| {
        let mut scenario = Scenario::new().hand(P0, &[HOGAAK_ARISEN_NECROPOLIS]);
        for _ in 0..bears {
            scenario = scenario.battlefield(P0, &[GRIZZLY_BEARS]);
        }
        for _ in 0..yard {
            scenario = scenario.graveyard(P0, &[SHOCK]);
        }
        for _ in 0..lands {
            scenario = scenario.battlefield(P0, &[FOREST]);
        }
        scenario
    };
    // Plenty of mana, from lands and floating: never castable.
    let s = position(0, 0, 9).mana(P0, ManaType::Green, 9).build();
    let hogaak = s.find_in_hand(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(cast_from(&s, P0, hogaak, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, hogaak, vec![], Payment::tap(&forests[..7])).is_err());
    assert!(!mtg_engine::queries::can_cast(&s, hogaak, false, None));
    let info = mtg_engine::queries::cast_info(&s, hogaak, false).unwrap();
    assert_eq!(
        info.labels.mana_from.as_deref(),
        Some("You can't spend mana to cast it")
    );

    // Two green creatures and five cards.
    let s = position(2, 5, 0).build();
    let hogaak = s.find_in_hand(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let yard = s.player(P0).graveyard.clone();
    let pay = |bears: &[ObjectId], yard: &[ObjectId]| Payment {
        additional: vec![
            AdditionalCost::Convoke(bears.to_vec()),
            AdditionalCost::Delve(yard.to_vec()),
        ],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, hogaak, vec![], pay(&bears[..1], &yard)).is_err());
    let s = resolve_top(&cast_from(&s, P0, hogaak, vec![], pay(&bears, &yard)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &HOGAAK_ARISEN_NECROPOLIS)), (8, 8));
    assert_eq!(s.exile.len(), 5);

    // Seven cards can't pay for the colored part.
    let s = position(1, 7, 0).build();
    let hogaak = s.find_in_hand(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let yard = s.player(P0).graveyard.clone();
    assert!(cast_from(&s, P0, hogaak, vec![], pay(&bears, &yard)).is_err());
}

/// Hogaak: one creature short, a Forest doesn't make up the difference, even
/// for a client's automatic payment.
#[test]
fn hogaak_automatic_payment_uses_no_mana() {
    let base = |bears: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[HOGAAK_ARISEN_NECROPOLIS])
            .battlefield(P0, bears)
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .graveyard(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
            .build()
    };
    let castable = |s: &GameState| {
        let id = s.find_in_hand(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
        mtg_engine::queries::can_cast(s, id, false, None)
    };
    assert!(!castable(&base(&[GRIZZLY_BEARS])));
    assert!(castable(&base(&[GRIZZLY_BEARS, GRIZZLY_BEARS])));
}

/// Hogaak: cast from the graveyard, where it can't delve itself.
#[test]
fn hogaak_is_cast_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .graveyard(P0, &[HOGAAK_ARISEN_NECROPOLIS, SHOCK, SHOCK, SHOCK, SHOCK])
        .build();
    let hogaak = s.find_in_graveyard(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let pay = |yard: Vec<ObjectId>| Payment {
        additional: vec![
            AdditionalCost::Convoke(bears.clone()),
            AdditionalCost::Delve(yard),
        ],
        ..Payment::default()
    };
    let yard = s.player(P0).graveyard.clone();
    assert!(cast_from(&s, P0, hogaak, vec![], pay(yard)).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, &[HOGAAK_ARISEN_NECROPOLIS, SHOCK, SHOCK, SHOCK, SHOCK])
        .build();
    let hogaak = s.find_in_graveyard(P0, &HOGAAK_ARISEN_NECROPOLIS).unwrap();
    let mut creatures = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    creatures.push(bf(&s, P0, &HILL_GIANT));
    let mut yard = s.player(P0).graveyard.clone();
    yard.retain(|id| *id != hogaak);
    let payment = Payment {
        additional: vec![
            AdditionalCost::Convoke(creatures),
            AdditionalCost::Delve(yard),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, hogaak, vec![], payment).unwrap());
    assert!(
        s.find_on_battlefield(P0, &HOGAAK_ARISEN_NECROPOLIS)
            .is_some()
    );
}

/// Ice-Fang Coatl: draws a card, and has deathtouch with three other snow
/// permanents.
#[test]
fn ice_fang_coatl_draws_and_gains_deathtouch() {
    let snow = [
        SNOW_COVERED_FOREST,
        SNOW_COVERED_ISLAND,
        SNOW_COVERED_ISLAND,
    ];
    let position = |lands: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[ICE_FANG_COATL])
            .battlefield(P0, lands)
            .battlefield(P1, &snow)
            .library(P0, &[SHOCK])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        settle(&play(&s, P0, &ICE_FANG_COATL, vec![]))
    };
    let s = position(&snow);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.has_keyword(bf(&s, P0, &ICE_FANG_COATL), Keyword::Deathtouch));
    let s = position(&snow[..2]);
    assert!(!s.has_keyword(bf(&s, P0, &ICE_FANG_COATL), Keyword::Deathtouch));
}

/// Ingenious Infiltrator: a card for each Ninja of yours that deals combat
/// damage to a player.
#[test]
fn ingenious_infiltrator_draws_for_ninjas() {
    let s = ninja_in(
        Scenario::new().library(P0, &[FOREST, ISLAND]),
        &INGENIOUS_INFILTRATOR,
        &[(ManaType::Blue, 1), (ManaType::Black, 1)],
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // A creature that isn't a Ninja draws nothing.
    let s = Scenario::new()
        .battlefield(P0, &[INGENIOUS_INFILTRATOR, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.stack.is_empty());
}

fn guile(modes: Vec<usize>, black: u32) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .hand(P0, &[KAYAS_GUILE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[SHOCK])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, black)
        .build();
    let card = s.find_in_hand(P0, &KAYAS_GUILE).unwrap();
    apply(
        &s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Kaya's Guile: two different modes; the sacrificed creature is exiled with
/// the graveyard.
#[test]
fn kayas_guile_two_modes() {
    assert!(guile(vec![0], 2).is_err(), "two modes");
    assert!(guile(vec![3, 3], 2).is_err(), "two different ones");
    let s = resolve_top(&guile(vec![0, 1], 2).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 20);
    // Yours stays: the Shock and Kaya's Guile.
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Kaya's Guile entwined for {3}: every mode.
#[test]
fn kayas_guile_entwined() {
    assert!(guile(vec![0, 1, 2, 3], 4).is_err(), "entwine costs {{3}}");
    let s = resolve_top(&guile(vec![0, 1, 2, 3], 5).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.exile.len(), 2);
    let spirit = *s.permanents_controlled_by(P0).first().unwrap();
    assert_eq!(pt(&s, spirit), (1, 1));
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// Lavabelly Sliver: each Sliver that enters under your control, itself
/// included, pings and gains you a life.
#[test]
fn lavabelly_sliver_gives_slivers_an_enters_trigger() {
    let s = Scenario::new()
        .hand(P0, &[LAVABELLY_SLIVER, GALERIDER_SLIVER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let pool = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&cast(&s, P0, &LAVABELLY_SLIVER, vec![], pool));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
    let s = play(&s, P0, &GALERIDER_SLIVER, vec![]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P1).life, s.player(P0).life), (18, 22));
}

/// Lightning Skelemental: two cards discarded, then sacrificed at the end
/// step.
#[test]
fn lightning_skelemental_hits_and_goes() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_SKELEMENTAL])
        .hand(P1, &[SHOCK, FOREST, ISLAND])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &LIGHTNING_SKELEMENTAL));
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&s);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_SKELEMENTAL).is_some());
}

/// Munitions Expert: damage equal to your Goblins, itself included, counted
/// on resolution; you may decline.
#[test]
fn munitions_expert_counts_goblins() {
    let s = Scenario::new()
        .hand(P0, &[MUNITIONS_EXPERT])
        .battlefield(P0, &[RAGING_GOBLIN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &MUNITIONS_EXPERT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(option(&s, P0, 0).object(giant).unwrap().damage, 0);
    assert_eq!(option(&s, P0, 1).object(giant).unwrap().damage, 2);
}

/// Nature's Chant: {G/W} takes either color.
#[test]
fn natures_chant_destroys_for_green_or_white() {
    for color in [ManaType::Green, ManaType::White] {
        let s = Scenario::new()
            .hand(P0, &[NATURES_CHANT])
            .battlefield(P1, &[TALISMAN_OF_DOMINANCE, GRIZZLY_BEARS])
            .mana(P0, color, 2)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let bad = vec![Target::Object(bears)];
        assert!(try_cast(&s, P0, &NATURES_CHANT, bad, Payment::from_pool()).is_err());
        let it = bf(&s, P1, &TALISMAN_OF_DOMINANCE);
        let s = play(&s, P0, &NATURES_CHANT, vec![Target::Object(it)]);
        assert!(s.find_in_graveyard(P1, &TALISMAN_OF_DOMINANCE).is_some());
    }
}

/// Reap the Past: X different cards at random, all of them when X is more,
/// never itself, which is exiled.
#[test]
fn reap_the_past_returns_x_random_cards() {
    let reap = |x: u32, seed: u64| {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[REAP_THE_PAST])
            .graveyard(P0, &[SHOCK, FOREST, ISLAND, GRIZZLY_BEARS])
            .graveyard(P1, &[PLAINS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1 + x)
            .build();
        let card = s.find_in_hand(P0, &REAP_THE_PAST).unwrap();
        resolve_top(&act(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    let names = |s: &GameState| -> Vec<String> {
        let mut names: Vec<String> = s
            .player(P0)
            .hand
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect();
        names.sort();
        names
    };
    for (x, back) in [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (6, 4)] {
        let s = reap(x, 7);
        assert_eq!(s.player(P0).hand.len(), back, "X = {x}");
        assert_eq!(s.player(P0).graveyard.len(), 4 - back);
        assert_eq!(s.player(P1).graveyard.len(), 1);
        assert_eq!(s.exile.len(), 1, "Reap the Past is exiled");
    }
    let outcomes: std::collections::HashSet<_> = (0..40).map(|i| names(&reap(2, i))).collect();
    assert!(outcomes.len() > 3, "{outcomes:?}");
}

/// Rotwidow Pack: the new Spider counts, and so does the Pack.
#[test]
fn rotwidow_pack_drains_for_each_spider() {
    let s = Scenario::new()
        .battlefield(P0, &[ROTWIDOW_PACK])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let pack = bf(&s, P0, &ROTWIDOW_PACK);
    let i = ability_index(&s, pack, "Spider");
    let use_it = |card: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Exile(
                s.find_in_graveyard(P0, card).unwrap(),
            )],
            ..Payment::from_pool()
        };
        activate(&s, P0, pack, i, vec![], payment)
    };
    assert!(use_it(&SHOCK).is_err(), "a creature card");
    let s = resolve_top(&use_it(&GRIZZLY_BEARS).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
    let spider = *s.battlefield.last().unwrap();
    assert_eq!(pt(&s, spider), (1, 2));
    assert!(s.has_keyword(spider, Keyword::Reach));
}

/// Ruination Rioter: damage equal to the land cards in your graveyard, if
/// you want it.
#[test]
fn ruination_rioter_counts_your_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RUINATION_RIOTER])
        .graveyard(P0, &[FOREST, FOREST, ISLAND, SHOCK])
        .graveyard(P1, &[FOREST])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let rioter = bf(&s, P0, &RUINATION_RIOTER);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(rioter)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(option(&s, P0, 0).player(P1).life, 20);
    assert_eq!(option(&s, P0, 1).player(P1).life, 17);
}

/// Soulherder: a counter for each creature exiled from the battlefield, its
/// own exiling included; the creature comes back as a new one.
#[test]
fn soulherder_flickers_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULHERDER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let herder = bf(&s, P0, &SOULHERDER);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::End);
    let choose_it = |target: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(target)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose_it(herder).is_err(), "another creature");
    assert!(choose_it(bf(&s, P1, &HILL_GIANT)).is_err(), "you control");
    let s = resolve_top(&choose_it(bears).unwrap());
    let declined = settle(&option(&s, P0, 0));
    assert_eq!(pt(&declined, herder), (1, 1));
    assert!(declined.object(bears).is_some());
    let s = settle(&option(&s, P0, 1));
    assert_eq!(pt(&s, herder), (2, 2));
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), bears);
}

/// Soulherder: a creature an opponent exiles counts, a creature card exiled
/// from a graveyard doesn't.
#[test]
fn soulherder_sees_only_creatures_leaving_the_battlefield_for_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULHERDER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SWORDS_TO_PLOWSHARES, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let herder = bf(&s, P0, &SOULHERDER);
    let exile = settle(&play(&s, P0, &SWORDS_TO_PLOWSHARES, giant.clone()));
    assert_eq!(pt(&exile, herder), (2, 2));
    let die = settle(&play(&s, P0, &LIGHTNING_BOLT, giant));
    assert_eq!(pt(&die, herder), (1, 1));
}

/// Thundering Djinn: damage equal to the cards you drew this turn, counted
/// as it resolves.
#[test]
fn thundering_djinn_counts_cards_drawn_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERING_DJINN])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let hit = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[bf(&s, P0, &THUNDERING_DJINN)], P1);
        resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
            .player(P1)
            .life
    };
    assert_eq!(hit(&s), 20);
    assert_eq!(hit(&play(&s, P0, &DIVINATION, vec![])), 18);
}

fn mariner(theirs: &[OracleId], red: u32) -> GameState {
    Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[UNSETTLED_MARINER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, theirs)
        .mana(P1, ManaType::Red, red)
        .build()
}

/// Unsettled Mariner: a spell an opponent aims at you, at a permanent of
/// yours or at the Mariner itself is countered unless they pay {1}.
#[test]
fn unsettled_mariner_taxes_spells_that_target_you_or_yours() {
    let s = mariner(&[LIGHTNING_BOLT], 2);
    let (own, bears) = (bf(&s, P0, &UNSETTLED_MARINER), bf(&s, P0, &GRIZZLY_BEARS));
    for target in [
        Target::Player(P0),
        Target::Object(own),
        Target::Object(bears),
    ] {
        let t = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        assert_eq!(t.stack.len(), 2);
        let t = resolve_top(&t);
        assert!(pay(&t, P1, None).stack.is_empty(), "countered");
        let paid = pay(&t, P1, Some(Payment::from_pool()));
        assert_eq!(paid.stack.len(), 1, "it's still there");
    }
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    for target in [Target::Player(P1), giant] {
        let t = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        assert_eq!(t.stack.len(), 1);
    }
}

/// Unsettled Mariner: your own spells aren't taxed.
#[test]
fn unsettled_mariner_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSETTLED_MARINER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bears, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Ruling: a spell with two of yours as targets triggers it twice.
#[test]
fn unsettled_mariner_triggers_for_each_target() {
    let s = mariner(&[LAVABELLY_SLIVER], 0);
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[ELECTROLYZE])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 1)
        .add_to(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let two = vec![Target::Player(P0), Target::Object(bears)];
    let t = cast(&s, P1, &ELECTROLYZE, two, Payment::from_pool());
    assert_eq!(t.stack.len(), 3);
    let twice = vec![Target::Player(P0), Target::Player(P0)];
    let t = cast(&s, P1, &ELECTROLYZE, twice, Payment::from_pool());
    assert_eq!(t.stack.len(), 2, "the same target twice is one");
}

fn wrenn(loyalty: u32) -> Scenario {
    Scenario::new().battlefield(P0, &[WRENN_AND_SIX]).counters(
        P0,
        &WRENN_AND_SIX,
        CounterKind::Loyalty,
        loyalty,
    )
}

/// Wrenn and Six: +1 returns up to one land card, −1 deals 1 damage.
#[test]
fn wrenn_and_six_returns_a_land_or_pings() {
    let s = wrenn(0)
        .graveyard(P0, &[FOREST, SHOCK])
        .graveyard(P1, &[ISLAND])
        .build();
    let land = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let up = |t: Vec<Target>| use_ability(&s, P0, &WRENN_AND_SIX, "Return up to one", t);
    assert!(up(vec![Target::Object(shock)]).is_err());
    assert!(up(vec![Target::Object(theirs)]).is_err());
    assert!(up(vec![]).is_ok(), "up to one");
    let t = resolve_top(&up(vec![Target::Object(land)]).unwrap());
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    let t = use_ability(
        &s,
        P0,
        &WRENN_AND_SIX,
        "deals 1 damage",
        vec![Target::Player(P1)],
    );
    assert_eq!(resolve_top(&t.unwrap()).player(P1).life, 19);
}

/// Wrenn and Six's emblem: instants and sorceries in your graveyard have
/// retrace, which discards a land and lets them be cast again; other cards
/// don't.
#[test]
fn wrenn_and_sixs_emblem_gives_retrace() {
    let s = wrenn(4)
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[FOREST, FOREST, ISLAND, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &WRENN_AND_SIX, "emblem", vec![]).unwrap());
    let with = |s: &GameState, discard: &OracleId, spell: &OracleId, targets: Vec<Target>| {
        let id = s.find_in_graveyard(P0, spell).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(
                s.find_in_hand(P0, discard).unwrap(),
            )],
            ..Payment::from_pool()
        };
        cast_from(s, P0, id, targets, payment)
    };
    let face = || vec![Target::Player(P1)];
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(mtg_engine::queries::can_cast(&s, shock, false, None));
    let info = mtg_engine::queries::cast_info(&s, shock, false).unwrap();
    assert_eq!(info.costs.len(), 1, "a client is told to discard");
    assert!(cast_from(&s, P0, shock, face(), Payment::from_pool()).is_err());
    assert!(
        with(&s, &LIGHTNING_BOLT, &SHOCK, face()).is_err(),
        "a land card"
    );
    assert!(with(&s, &FOREST, &GRIZZLY_BEARS, vec![]).is_err());
    let s = resolve_top(&with(&s, &FOREST, &SHOCK, face()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    // It's back in the graveyard, and can be retraced again.
    let s = resolve_top(&with(&s, &FOREST, &SHOCK, face()).unwrap());
    assert_eq!(s.player(P1).life, 16);
}
