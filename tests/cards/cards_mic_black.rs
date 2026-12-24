//! Midnight Hunt Commander (MIC): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The state with plenty of mana in this player's pool.
fn full(s: &GameState, p: PlayerId) -> GameState {
    let mut s = s.clone();
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.player_mut(p).mana_pool.add(m, 12);
    }
    s
}

/// Casts a card from hand with plenty of mana and lets it resolve.
fn spell(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(&full(s, p), p, card, targets, Payment::from_pool()))
}

/// The permanents with this name a player controls (rule 111.4: a token's
/// name ends in "Token").
fn named_all(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            s.characteristics(*id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .collect()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn rejects(s: &GameState, p: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player: p, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts it from the graveyard for its flashback cost with exactly `n` mana
/// of this color.
fn flashback(
    s: &GameState,
    card: &OracleId,
    mana: ManaType,
    n: u32,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(mana, n);
    let card = s.find_in_graveyard(P0, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, card, targets, payment)
}

/// Sacrifices a creature to Ashnod's Altar.
fn feed(s: &GameState, creature: ObjectId) -> GameState {
    let altar = bf(s, P0, &ASHNODS_ALTAR);
    activate(s, P0, altar, 0, vec![], sacrificing(creature)).unwrap()
}

// ----- Crowded Crypt ---------------------------------------------------------------------

#[test]
fn crowded_crypt_counts_your_dead_and_raises_that_many() {
    let s = Scenario::new()
        .battlefield(P0, &[CROWDED_CRYPT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let crypt = bf(&s, P0, &CROWDED_CRYPT);
    let corpses = |s: &GameState| {
        s.object(crypt)
            .unwrap()
            .counter(&CounterKind::Named("corpse".into()))
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(corpses(&s), 1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(giant)]));
    assert_eq!(corpses(&s), 1, "only creatures you control");
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(elves)]));
    assert_eq!(corpses(&s), 2);
    let s = resolve_top(
        &use_ability(&full(&s, P0), P0, &CROWDED_CRYPT, "Create a 2/2", vec![]).unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &CROWDED_CRYPT).is_some());
    let zombies = named_all(&s, P0, "Zombie");
    assert_eq!(zombies.len(), 2);
    assert_eq!(pt(&s, zombies[0]), (2, 2));
    assert!(s.has_keyword(zombies[0], Keyword::Decayed));
}

#[test]
fn crowded_crypt_taps_for_black() {
    let s = Scenario::new().battlefield(P0, &[CROWDED_CRYPT]).build();
    let crypt = bf(&s, P0, &CROWDED_CRYPT);
    let s = activate(&s, P0, crypt, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

// ----- Curse of the Restless Dead ----------------------------------------------------------

#[test]
fn curse_of_the_restless_dead_makes_its_controller_a_zombie_for_each_land() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THE_RESTLESS_DEAD, FOREST])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = spell(
        &s,
        P0,
        &CURSE_OF_THE_RESTLESS_DEAD,
        vec![Target::Player(P1)],
    );
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "the other player's land");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&play_land(&s, P1, &FOREST));
    assert_eq!(named_all(&s, P0, "Zombie").len(), 1);
    assert!(named_all(&s, P1, "Zombie").is_empty());
    assert!(s.has_keyword(named_all(&s, P0, "Zombie")[0], Keyword::Decayed));
}

// ----- Ghouls' Night Out -------------------------------------------------------------------

#[test]
fn ghouls_night_out_takes_a_creature_card_from_each_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GHOULS_NIGHT_OUT])
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = spell(&s, P0, &GHOULS_NIGHT_OUT, vec![]);
    assert!(rejects(&s, P0, vec![]), "a card must be chosen");
    assert!(rejects(&s, P0, vec![forest]));
    let s = choose(&s, P0, vec![bears]);
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        let id = bf(&s, P0, &card);
        let c = s.characteristics(id).unwrap();
        assert!(c.has_subtype("Zombie") && c.colors.contains(&Color::Black));
        assert!(s.has_keyword(id, Keyword::Decayed));
    }
    let bears = s.characteristics(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert!(bears.has_subtype("Bear") && bears.colors.contains(&Color::Green));
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn ghouls_night_out_gives_a_noncreature_permanent_decayed_only() {
    // Ruling: a card that isn't a creature on the battlefield is no Zombie.
    let s = Scenario::new()
        .hand(P0, &[GHOULS_NIGHT_OUT])
        .graveyard(P1, &[THASSA_GOD_OF_THE_SEA])
        .build();
    let s = spell(&s, P0, &GHOULS_NIGHT_OUT, vec![]);
    let thassa = bf(&s, P0, &THASSA_GOD_OF_THE_SEA);
    assert!(!s.characteristics(thassa).unwrap().has_subtype("Zombie"));
    assert!(s.has_keyword(thassa, Keyword::Decayed));
}

// ----- Prowling Geistcatcher -----------------------------------------------------------------

#[test]
fn prowling_geistcatcher_keeps_what_you_sacrifice_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLING_GEISTCATCHER, ASHNODS_ALTAR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAISE_THE_ALARM, ACT_OF_TREASON])
        .build();
    let geist = bf(&s, P0, &PROWLING_GEISTCATCHER);
    let s = resolve_stack(&feed(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(plus(&s, geist), 0, "not a token");
    let s = spell(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_stack(&feed(&s, named_all(&s, P0, "Soldier")[0]));
    assert_eq!(plus(&s, geist), 1, "a token");
    // Ruling: a card you controlled but don't own comes back to you.
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = spell(&s, P0, &ACT_OF_TREASON, vec![Target::Object(giant)]);
    let s = resolve_stack(&feed(&s, giant));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(plus(&s, geist), 1);
    // Its own sacrifice isn't "another creature".
    let s = resolve_stack(&feed(&s, geist));
    assert!(s.find_in_graveyard(P0, &PROWLING_GEISTCATCHER).is_some());
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().owner, P1);
    assert!(s.exile.is_empty());
}

// ----- Ravenous Rotbelly ---------------------------------------------------------------------

fn rotbelly() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_ROTBELLY])
        .battlefield(
            P0,
            &[
                WALKING_CORPSE,
                WALKING_CORPSE,
                SCATHE_ZOMBIES,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    resolve_top(&spell(&s, P0, &RAVENOUS_ROTBELLY, vec![]))
}

#[test]
fn ravenous_rotbelly_trades_zombies_for_creatures() {
    let s = rotbelly();
    let zombies = named_all(&s, P0, "Walking Corpse");
    let mut all = zombies.clone();
    all.push(bf(&s, P0, &SCATHE_ZOMBIES));
    all.push(bf(&s, P0, &RAVENOUS_ROTBELLY));
    assert!(rejects(&s, P0, all), "up to three");
    assert!(rejects(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]));
    let s = choose(&s, P0, zombies);
    // Rule 603.12: the second ability uses the stack.
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
    let s = resolve_top(&s);
    let picks = vec![bf(&s, P1, &LLANOWAR_ELVES), bf(&s, P1, &GRIZZLY_BEARS)];
    let s = choose(&s, P1, picks);
    assert_eq!(
        s.permanents_controlled_by(P1),
        vec![bf(&s, P1, &HILL_GIANT)]
    );
}

#[test]
fn ravenous_rotbelly_may_sacrifice_none() {
    let s = choose(&rotbelly(), P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P1).len(), 3);
}

// ----- Tomb Tyrant ---------------------------------------------------------------------------

#[test]
fn tomb_tyrant_leads_zombies_and_returns_one_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMB_TYRANT, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[SCATHE_ZOMBIES])
        .graveyard(
            P0,
            &[WALKING_CORPSE, WALKING_CORPSE, WALKING_CORPSE, HILL_GIANT],
        )
        .build();
    let tyrant = bf(&s, P0, &TOMB_TYRANT);
    assert_eq!(pt(&s, tyrant), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &WALKING_CORPSE)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &SCATHE_ZOMBIES)), (2, 2));
    let i = ability_index(&s, tyrant, "at random");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = activate(&full(&s, P0), P0, tyrant, i, vec![], sacrificing(bears)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(named_all(&s, P0, "Walking Corpse").len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 4, "two Zombies, Bears, Giant");
}

#[test]
fn tomb_tyrant_needs_three_zombie_cards_first_and_your_turn() {
    // Ruling: the Zombie sacrificed as a cost doesn't make the third.
    let two = Scenario::new()
        .battlefield(P0, &[TOMB_TYRANT, WALKING_CORPSE])
        .graveyard(P0, &[WALKING_CORPSE, WALKING_CORPSE])
        .build();
    let try_it = |s: &GameState| {
        let tyrant = bf(s, P0, &TOMB_TYRANT);
        let i = ability_index(s, tyrant, "at random");
        let corpse = bf(s, P0, &WALKING_CORPSE);
        activate(&full(s, P0), P0, tyrant, i, vec![], sacrificing(corpse))
    };
    assert!(try_it(&two).is_err());
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOMB_TYRANT, WALKING_CORPSE])
        .graveyard(P0, &[WALKING_CORPSE, WALKING_CORPSE, WALKING_CORPSE])
        .build();
    assert!(try_it(&act(&theirs, GameAction::pass(P1))).is_err());
}

// ----- Visions of Dread ----------------------------------------------------------------------

#[test]
fn visions_of_dread_the_opponent_chooses_and_flashback_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_DREAD])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .build();
    let s = spell(&s, P0, &VISIONS_OF_DREAD, vec![Target::Player(P1)]);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(rejects(&s, P0, vec![bears]), "the opponent chooses");
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().owner, P1);
    // No commander, so the flashback cost is the whole {8}{B}{B}.
    assert!(
        flashback(
            &s,
            &VISIONS_OF_DREAD,
            ManaType::Black,
            9,
            vec![Target::Player(P1)]
        )
        .is_err()
    );
    let s = flashback(
        &s,
        &VISIONS_OF_DREAD,
        ManaType::Black,
        10,
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = resolve_top(&s);
    bf(&s, P0, &HILL_GIANT);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn ghouls_night_out_brings_them_in_as_zombies() {
    // Rule 611.2e: "they're black Zombies" applies as they enter, so
    // Wayward Servant sees two Zombies enter.
    let s = Scenario::new()
        .hand(P0, &[GHOULS_NIGHT_OUT])
        .battlefield(P0, &[WAYWARD_SERVANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&spell(&s, P0, &GHOULS_NIGHT_OUT, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

#[test]
fn prowling_geistcatcher_sacrificed_with_another_creature() {
    // Both abilities trigger; the creature is exiled, then comes back.
    let s = Scenario::new()
        .hand(P0, &[REPROCESS])
        .battlefield(P0, &[PROWLING_GEISTCATCHER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let both = vec![
        bf(&s, P0, &PROWLING_GEISTCATCHER),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = spell(&s, P0, &REPROCESS, vec![]);
    let s = choose(&s, P0, both);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P0, &PROWLING_GEISTCATCHER).is_some());
}
