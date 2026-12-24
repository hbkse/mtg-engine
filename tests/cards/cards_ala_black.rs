//! Behaviour tests for the black Shards of Alara (ALA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Tar Fiend: devour 2; "target player discards a card for each creature
/// it devoured".
#[test]
fn tar_fiend_discards_for_each_creature_it_devoured() {
    let s = Scenario::new()
        .hand(P0, &[TAR_FIEND])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &TAR_FIEND, vec![], Payment::from_pool()));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    assert_eq!(s.power(object), Some(8));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand[..2].to_vec())
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Tar Fiend ruling: you may devour nothing; then no card is discarded.
#[test]
fn tar_fiend_devouring_nothing_discards_nothing() {
    let s = Scenario::new()
        .hand(P0, &[TAR_FIEND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &TAR_FIEND, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Ad Nauseam: "Reveal the top card of your library and put that card into
/// your hand. You lose life equal to its mana value. You may repeat this
/// process any number of times."
#[test]
fn ad_nauseam_repeats_while_you_choose() {
    let s = Scenario::new()
        .hand(P0, &[AD_NAUSEAM])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &AD_NAUSEAM, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 14);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.pending.is_none());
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

/// Archdemon of Unx: flying, trample; at your upkeep sacrifice a non-Zombie
/// creature (your choice; itself if it's the only one), then create a 2/2
/// Zombie.
#[test]
fn archdemon_of_unx_feeds_on_non_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHDEMON_OF_UNX, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &ARCHDEMON_OF_UNX).is_some());
    let zombies: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Zombie Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(zombies.len(), 1);
    assert_eq!(
        (s.power(zombies[0]), s.toughness(zombies[0])),
        (Some(2), Some(2))
    );
    let a = bf(&s, P0, &ARCHDEMON_OF_UNX);
    assert!(s.has_keyword(a, Keyword::Flying) && s.has_keyword(a, Keyword::Trample));
    // The Zombie isn't sacrificable: next upkeep only the Archdemon is left.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bf(&s, P0, &ARCHDEMON_OF_UNX)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ARCHDEMON_OF_UNX).is_none());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Zombie Token")
            .count(),
        2
    );
}

/// Banewasp Affliction: when the enchanted creature dies, its controller
/// loses life equal to its toughness (as it last existed).
#[test]
fn banewasp_affliction_drains_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &BANEWASP_AFFLICTION, P1, &HILL_GIANT)
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// Blister Beetle: -1/-1 on a target creature; alone, it must target itself.
#[test]
fn blister_beetle_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BLISTER_BEETLE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &BLISTER_BEETLE, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    let s = Scenario::new()
        .hand(P0, &[BLISTER_BEETLE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLISTER_BEETLE, vec![], Payment::from_pool()));
    let beetle = bf(&s, P0, &BLISTER_BEETLE);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(beetle)]));
    assert!(s.find_in_graveyard(P0, &BLISTER_BEETLE).is_some());
}

/// Corpse Connoisseur: may search for a creature card and put it into the
/// graveyard; unearth {3}{B}.
#[test]
fn corpse_connoisseur_stocks_the_graveyard() {
    for search in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CORPSE_CONNOISSEUR])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 5)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &CORPSE_CONNOISSEUR,
            vec![],
            Payment::from_pool(),
        )));
        let s = option(&s, P0, usize::from(search));
        let s = if search {
            let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
            choose(&s, P0, vec![bears])
        } else {
            s
        };
        assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(), search);
    }
    let s = Scenario::new()
        .graveyard(P0, &[CORPSE_CONNOISSEUR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_graveyard(P0, &CORPSE_CONNOISSEUR).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let c = bf(&s, P0, &CORPSE_CONNOISSEUR);
    assert!(s.has_keyword(c, Keyword::Haste));
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Answers P0's pending decisions: targets as given, a discard with the
/// first card, a card choice with all candidates, a payment or yes/no with
/// `yes`; then resolves the stack.
fn run(s: &GameState, targets: Vec<Target>, yes: bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..16 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, targets.clone()),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                let card = s.player(*player).hand[0];
                choose(&s, *player, vec![card])
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, yes.then(Payment::from_pool)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.clone()),
            Some(_) => option(&s, P0, usize::from(yes)),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Cunning Lethemancer: at your upkeep each player discards a card.
#[test]
fn cunning_lethemancer_makes_everyone_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[CUNNING_LETHEMANCER])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = run(&s, vec![], true);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // P0 drew a card for turn, then... the card discarded is its hand's.
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Cunning Lethemancer (ruling): each player chooses a card first, nobody
/// seeing the others' choices, and then all the cards are discarded at once.
#[test]
fn cunning_lethemancer_discards_simultaneously() {
    let s = Scenario::new()
        .battlefield(P0, &[CUNNING_LETHEMANCER])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P1, &[HILL_GIANT, ISLAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    // P0 chooses first.
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::Discard { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected P0 to choose, got {:?}", s.pending);
    };
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    // P1 chooses while P0's card is still in P0's hand.
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::Discard { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected P1 to choose, got {:?}", s.pending);
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Deathgreeter: another creature dying (anyone's) lets you gain 1 life; its
/// own death doesn't.
#[test]
fn deathgreeter_gains_life_for_other_deaths() {
    for (accept, life) in [(true, 21), (false, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[DEATHGREETER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DOOM_BLADE])
            .mana(P0, ManaType::Black, 2)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &DOOM_BLADE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = run(&s, vec![], accept);
        assert_eq!(s.player(P0).life, life);
    }
    let s = Scenario::new()
        .battlefield(P0, &[DEATHGREETER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &DEATHGREETER);
    let s = run(
        &cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(g)],
            Payment::from_pool(),
        ),
        vec![],
        true,
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Demon's Herald: sacrifice a blue, a black and a red creature (it may be
/// one of them) to fetch Prince of Thralls.
#[test]
fn demons_herald_fetches_the_prince() {
    let prince = CardDefinition::creature(
        OracleId::new("test-prince-of-thralls"),
        "Prince of Thralls",
        "{2}{U}{B}{R}",
        &["Demon"],
        6,
        6,
    );
    let s = Scenario::new()
        .battlefield(P0, &[DEMONS_HERALD, CLOUDHEATH_DRAKE, BLOODTHORN_TAUNTER])
        .card_in_library(P0, prince)
        .mana(P0, ManaType::Black, 3)
        .build();
    let herald = bf(&s, P0, &DEMONS_HERALD);
    let blue = bf(&s, P0, &CLOUDHEATH_DRAKE);
    let red = bf(&s, P0, &BLOODTHORN_TAUNTER);
    let pay = |a: ObjectId, b: ObjectId, c: ObjectId| Payment {
        additional: [a, b, c]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let t = run(
        &activate(&s, P0, herald, 0, vec![], pay(blue, herald, red)).unwrap(),
        vec![],
        true,
    );
    assert_eq!(named(&t, "Prince of Thralls").len(), 1);
    assert!(activate(&s, P0, herald, 0, vec![], pay(blue, blue, red)).is_err());
}

/// Dreg Reaver is a vanilla 4/3; Dregscape Zombie unearths for {B}.
#[test]
fn dreg_reaver_and_dregscape_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[DREG_REAVER])
        .graveyard(P0, &[DREGSCAPE_ZOMBIE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let r = bf(&s, P0, &DREG_REAVER);
    assert_eq!((s.power(r), s.toughness(r)), (Some(4), Some(3)));
    let card = s.find_in_graveyard(P0, &DREGSCAPE_ZOMBIE).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let z = bf(&s, P0, &DREGSCAPE_ZOMBIE);
    assert!(s.has_keyword(z, Keyword::Haste));
}

/// Executioner's Capsule: destroys a nonblack creature only.
#[test]
fn executioners_capsule_destroys_nonblack() {
    let s = Scenario::new()
        .battlefield(P0, &[EXECUTIONERS_CAPSULE])
        .battlefield(P1, &[GRIZZLY_BEARS, DREG_REAVER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cap = bf(&s, P0, &EXECUTIONERS_CAPSULE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let reaver = bf(&s, P1, &DREG_REAVER);
    assert!(
        activate(
            &s,
            P0,
            cap,
            0,
            vec![Target::Object(reaver)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            cap,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Glaze Fiend: another artifact you control entering gives +2/+2 until end
/// of turn; an opponent's artifact or a nonartifact doesn't.
#[test]
fn glaze_fiend_grows_with_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GLAZE_FIEND])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &GLAZE_FIEND);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(g), s.toughness(g)), (Some(0), Some(1)));
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(g), s.toughness(g)), (Some(2), Some(3)));
}

/// Grixis Battlemage: {U},{T}: draw then discard; {R},{T}: a creature can't
/// block this turn.
#[test]
fn grixis_battlemage_loots_and_stops_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIXIS_BATTLEMAGE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = bf(&s, P0, &GRIXIS_BATTLEMAGE);
    let i = ability_index(&s, m, "Draw a card");
    let s = run(
        &activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap(),
        vec![],
        true,
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIXIS_BATTLEMAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let m = bf(&s, P0, &GRIXIS_BATTLEMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "block");
    // Declared attackers first, then the ability, then blocks.
    let s = attack(&s, P0, &[bears], P1);
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Infest: all creatures (everyone's) get -2/-2.
#[test]
fn infest_shrinks_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INFEST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &INFEST, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

/// Onyx Goblet: {T}: target player loses 1 life.
#[test]
fn onyx_goblet_drains() {
    let s = Scenario::new().battlefield(P0, &[ONYX_GOBLET]).build();
    let g = bf(&s, P0, &ONYX_GOBLET);
    let s = settle(&activate(&s, P0, g, 0, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
}

/// Puppet Conjurer: {U},{T}: a Homunculus; at your upkeep sacrifice a
/// Homunculus (any, none is fine).
#[test]
fn puppet_conjurer_makes_and_sacrifices_homunculi() {
    let s = Scenario::new()
        .battlefield(P0, &[PUPPET_CONJURER])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let c = bf(&s, P0, &PUPPET_CONJURER);
    let i = ability_index(&s, c, "Homunculus");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let h = named(&s, "Homunculus Token");
    assert_eq!(h.len(), 1);
    assert_eq!((s.power(h[0]), s.toughness(h[0])), (Some(0), Some(1)));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = run(&s, vec![], true);
    assert!(named(&s, "Homunculus Token").is_empty());
    // With no Homunculus: nothing happens, no penalty.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let s = run(&s, vec![], true);
    assert!(s.find_on_battlefield(P0, &PUPPET_CONJURER).is_some());
}

/// Resounding Scream: a random discard; cycling discards two at random.
#[test]
fn resounding_scream_discards_at_random() {
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_SCREAM])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESOUNDING_SCREAM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    let s = Scenario::new()
        .hand(P0, &[RESOUNDING_SCREAM])
        .library(P0, &[FOREST])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &RESOUNDING_SCREAM).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = run(&s, vec![Target::Player(P1)], true);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Scavenger Drake: another creature dying lets you put a +1/+1 counter.
#[test]
fn scavenger_drake_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGER_DRAKE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = run(
        &cast(
            &s,
            P0,
            &DOOM_BLADE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ),
        vec![],
        true,
    );
    let d = bf(&s, P0, &SCAVENGER_DRAKE);
    assert_eq!((s.power(d), s.toughness(d)), (Some(2), Some(2)));
}

/// Shadowfeed: exile a card from any graveyard and gain 3 life.
#[test]
fn shadowfeed_exiles_and_gains() {
    let s = Scenario::new()
        .hand(P0, &[SHADOWFEED])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOWFEED,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 23);
}

/// Shore Snapper: {U}: islandwalk until end of turn (can't be blocked by a
/// player with an Island).
#[test]
fn shore_snapper_gains_islandwalk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHORE_SNAPPER])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let snapper = bf(&s, P0, &SHORE_SNAPPER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, snapper, "islandwalk");
    let s = attack(&s, P0, &[snapper], P1);
    let s = settle(&activate(&s, P0, snapper, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, snapper)]).is_err());
}

/// Skeletal Kathari: {B}, sacrifice a creature: regenerate it; sacrificing
/// itself doesn't regenerate.
#[test]
fn skeletal_kathari_regenerates_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETAL_KATHARI, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let k = bf(&s, P0, &SKELETAL_KATHARI);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, k, "Regenerate");
    let t = settle(&activate(&s, P0, k, i, vec![], pay).unwrap());
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let t = settle(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(k)],
        Payment::from_pool(),
    ));
    let k = bf(&t, P0, &SKELETAL_KATHARI);
    assert!(t.object(k).unwrap().tapped, "regenerated");
    // Sacrificing itself pays but doesn't regenerate anything.
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(k)],
        ..Payment::from_pool()
    };
    let s = Scenario::new()
        .battlefield(P0, &[SKELETAL_KATHARI])
        .mana(P0, ManaType::Black, 1)
        .build();
    let k = bf(&s, P0, &SKELETAL_KATHARI);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(k)],
        ..pay
    };
    let t = settle(&activate(&s, P0, k, i, vec![], pay).unwrap());
    assert!(t.find_in_graveyard(P0, &SKELETAL_KATHARI).is_some());
}

/// Undead Leotau: {R}: +1/-1; unearth {2}{B}.
#[test]
fn undead_leotau_pumps_and_unearths() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDEAD_LEOTAU])
        .mana(P0, ManaType::Red, 1)
        .build();
    let l = bf(&s, P0, &UNDEAD_LEOTAU);
    let s = settle(&activate(&s, P0, l, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(l), s.toughness(l)), (Some(4), Some(3)));
    let s = Scenario::new()
        .graveyard(P0, &[UNDEAD_LEOTAU])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &UNDEAD_LEOTAU).unwrap();
    let i = ability_index(&s, card, "Unearth");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &UNDEAD_LEOTAU), Keyword::Haste));
}

/// Vein Drinker: damage equal to its power to a creature, which hits back
/// with its power; a creature it damaged dying gives it a counter, unless it
/// died too.
#[test]
fn vein_drinker_duels_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[VEIN_DRINKER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vd = bf(&s, P0, &VEIN_DRINKER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, vd, "deals damage equal to its power");
    let s = run(
        &activate(
            &s,
            P0,
            vd,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
        vec![],
        true,
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(vd).unwrap().damage, 3);
    assert_eq!(
        s.object(vd).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Both lethal: both die, no counter.
    let s = Scenario::new()
        .battlefield(P0, &[VEIN_DRINKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 0)
        .mana(P0, ManaType::Red, 1)
        .build();
    let vd = bf(&s, P0, &VEIN_DRINKER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, vd, "deals damage equal to its power");
    let s = run(
        &activate(
            &s,
            P0,
            vd,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
        vec![],
        true,
    );
    assert!(s.find_in_graveyard(P0, &VEIN_DRINKER).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Viscera Dragger: cycling {2}; unearth {1}{B}.
#[test]
fn viscera_dragger_cycles_and_unearths() {
    let s = Scenario::new()
        .hand(P0, &[VISCERA_DRAGGER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &VISCERA_DRAGGER).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let card = s.find_in_graveyard(P0, &VISCERA_DRAGGER).unwrap();
    let u = ability_index(&s, card, "Unearth");
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let s = settle(&activate(&s, P0, card, u, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &VISCERA_DRAGGER), Keyword::Haste));
}

// ----- Immortal Coil -----

/// Immortal Coil prevents Lightning Bolt's 3 damage to its controller and
/// asks which three graveyard cards to exile (rule 615.5).
#[test]
fn immortal_coil_prevents_damage_and_exiles_that_many_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTAL_COIL])
        .graveyard(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&act(&s, GameAction::pass(P1)), GameAction::pass(P0));
    let candidates = match &s.pending {
        Some(Decision::ReplacementEffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the choice of cards, got {other:?}"),
    };
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: candidates[..3].to_vec(),
        },
    );
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Immortal Coil: "When there are no cards in your graveyard, you lose the
/// game" (rule 603.8).
#[test]
fn immortal_coil_loses_the_game_with_an_empty_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTAL_COIL])
        .graveyard(P0, &[ISLAND, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let coil = s.find_on_battlefield(P0, &IMMORTAL_COIL).unwrap();
    let cards = s.player(P0).graveyard.clone();
    let pay = Payment {
        additional: cards.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let s = activate(&s, P0, coil, 0, vec![], pay).unwrap();
    // The state trigger goes on the stack above the draw and resolves first.
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

/// Ruling: Immortal Coil prevents all the damage however few cards are in
/// the graveyard; with two cards and 3 damage, both are exiled, and the
/// empty graveyard then loses the game.
#[test]
fn immortal_coil_prevents_all_damage_with_fewer_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTAL_COIL])
        .graveyard(P0, &[ISLAND, FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let mut s = act(&act(&s, GameAction::pass(P1)), GameAction::pass(P0));
    if let Some(Decision::ReplacementEffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    {
        let objects = candidates.clone();
        s = act(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
        );
    }
    assert_eq!(s.player(P0).life, 20, "all 3 damage prevented");
    assert!(s.player(P0).graveyard.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

// ----- Salvage Titan -----

/// Salvage Titan: exiling three other artifact cards returns it to hand.
#[test]
fn salvage_titan_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SALVAGE_TITAN, ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .build();
    let titan = s.find_in_graveyard(P0, &SALVAGE_TITAN).unwrap();
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|&id| id != titan)
        .collect();
    let pay = Payment {
        additional: others.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, titan, 1, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &SALVAGE_TITAN).is_some());
}

/// Ruling: Salvage Titan may be one of the three cards exiled to pay the
/// cost, but then it isn't returned to hand (rule 400.7).
#[test]
fn salvage_titan_exiled_for_its_own_cost_stays_in_exile() {
    let s = Scenario::new()
        .graveyard(P0, &[SALVAGE_TITAN, ORNITHOPTER, ORNITHOPTER])
        .build();
    let titan = s.find_in_graveyard(P0, &SALVAGE_TITAN).unwrap();
    let cards = s.player(P0).graveyard.clone();
    let pay = Payment {
        additional: cards.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, titan, 1, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &SALVAGE_TITAN).is_none());
    assert_eq!(s.exile.len(), 3, "the Titan stays exiled");
}

/// Salvage Titan cast by sacrificing three artifacts instead of its mana
/// cost.
#[test]
fn salvage_titan_cast_by_sacrificing_three_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SALVAGE_TITAN])
        .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .build();
    let titan = s.find_in_hand(P0, &SALVAGE_TITAN).unwrap();
    let thopters = s.find_all_on_battlefield(P0, &ORNITHOPTER);
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, titan)
            .payment(Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: thopters
                    .iter()
                    .map(|id| AdditionalCost::Sacrifice(*id))
                    .collect(),
                ..Payment::default()
            })
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &SALVAGE_TITAN).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Immortal Coil: "for each 1 damage prevented this way": none of damage
/// that can't be prevented (rule 615.12).
#[test]
fn immortal_coil_exiles_nothing_for_unpreventable_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTAL_COIL])
        .graveyard(P0, &[ISLAND, FOREST])
        .battlefield(P1, &[LEYLINE_OF_PUNISHMENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).graveyard.len(), 3, "the Bolt too");
}
