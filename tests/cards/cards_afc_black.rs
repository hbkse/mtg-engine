//! Forgotten Realms Commander (AFC): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The game's next dice, with `sides` sides, come up `naturals`.
fn rigged(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn mine(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

// ----- Bag of Devouring

/// Another nontoken artifact or creature you sacrifice is exiled with the
/// Bag; the last ability returns up to the result of them.
#[test]
fn bag_of_devouring_exiles_and_returns_what_you_sacrifice() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BAG_OF_DEVOURING, GRIZZLY_BEARS, SOL_RING, ISLAND])
        .hand(
            P0,
            &[DRAGON_FODDER, VILLAGE_RITES, VILLAGE_RITES, VILLAGE_RITES],
        )
        .unknown_library(P0, 9)
        .build();
    let [bag, bears, ring, island] =
        [&BAG_OF_DEVOURING, &GRIZZLY_BEARS, &SOL_RING, &ISLAND].map(|c| bf(&s, P0, c));
    let i = ability_index(&s, bag, "Sacrifice another");
    for wrong in [bag, island] {
        assert!(activate(&s, P0, bag, i, vec![], sacrificing(wrong)).is_err());
    }
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&activate(&s, P0, bag, i, vec![], sacrificing(ring)).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    exiled(&s, &SOL_RING);
    let s = cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(bears));
    assert_eq!(s.stack.len(), 2, "sacrificed for something else");
    let s = resolve_stack(&s);
    exiled(&s, &GRIZZLY_BEARS);
    // A token doesn't trigger it.
    let s = resolve_stack(&cast(&s, P0, &DRAGON_FODDER, vec![], Payment::from_pool()));
    let token = s
        .permanents()
        .find(|o| o.card.name.starts_with("Goblin"))
        .unwrap()
        .id;
    let token = cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(token));
    assert_eq!(token.stack.len(), 1);

    let last = ability_index(&s, bag, "Roll a d10");
    let mut s = s.clone();
    s.object_mut(bag).unwrap().tapped = false;
    let s = activate(&s, P0, bag, last, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "it's not \"another\"");
    let cards = [exiled(&s, &GRIZZLY_BEARS), exiled(&s, &SOL_RING)];
    let one = resolve_top(&rigged(&s, 10, &[1]));
    let both = GameAction::ChooseObjects {
        player: P0,
        objects: cards.to_vec(),
    };
    assert!(apply(&one, both, &ApplyFlags::NONE).is_err(), "up to one");
    let one = choose(&one, P0, vec![cards[0]]);
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(one.find_in_hand(P0, &SOL_RING).is_none());
    let ten = resolve_top(&rigged(&s, 10, &[10]));
    let none = choose(&ten, P0, vec![]);
    assert!(none.find_in_hand(P0, &SOL_RING).is_none());
    let ten = choose(&ten, P0, cards.to_vec());
    assert!(
        ten.find_in_hand(P0, &GRIZZLY_BEARS).is_some() && ten.find_in_hand(P0, &SOL_RING).is_some()
    );
}

/// Ruling: a card no longer in the graveyard isn't exiled.
#[test]
fn bag_of_devouring_misses_a_card_that_left_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BAG_OF_DEVOURING, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-return"), "Test Return", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .build();
    let [bag, bears] = [&BAG_OF_DEVOURING, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let i = ability_index(&s, bag, "Sacrifice another");
    let s = activate(&s, P0, bag, i, vec![], sacrificing(bears)).unwrap();
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Return").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(dead)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some() && s.exile.is_empty());
}

// ----- Danse Macabre

/// Only your creature's toughness (as it was) is added; 1-14 returns one
/// of the cards, 15+ up to two.
#[test]
fn danse_macabre_returns_the_sacrificed_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[DANSE_MACABRE])
        .build();
    let s = cast(&s, P0, &DANSE_MACABRE, vec![], Payment::from_pool());
    // 10 + 4 = 14.
    let low = resolve_top(&rigged(&s, 20, &[10]));
    assert!(low.pending.is_some());
    let bears = low.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let dragon = low.find_in_graveyard(P1, &SHIVAN_DRAGON).unwrap();
    let giant = low.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    for wrong in [vec![], vec![giant], vec![bears, dragon]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: wrong,
        };
        assert!(apply(&low, action, &ApplyFlags::NONE).is_err());
    }
    let low = choose(&low, P0, vec![dragon]);
    assert!(low.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert!(low.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // 11 + 4 = 15.
    let high = resolve_top(&rigged(&s, 20, &[11]));
    let both = choose(&high, P0, vec![bears, dragon]);
    assert!(both.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert!(both.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let none = choose(&high, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Each player chooses, nontoken creatures only; with no creature of
/// yours nothing is added.
#[test]
fn danse_macabre_without_a_creature_of_yours() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
        .hand(P0, &[DRAGON_FODDER, DANSE_MACABRE])
        .build();
    let s = resolve_stack(&cast(&s, P0, &DRAGON_FODDER, vec![], Payment::from_pool()));
    let s = cast(&s, P0, &DANSE_MACABRE, vec![], Payment::from_pool());
    let asked = resolve_top(&rigged(&s, 20, &[14]));
    let bears = bf(&asked, P1, &GRIZZLY_BEARS);
    let s = choose(&asked, P1, vec![bears]);
    // One card: the engine may put it back without asking.
    let s = match s.pending {
        Some(_) => {
            let card = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
            choose(&s, P0, vec![card])
        }
        None => s,
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name.starts_with("Goblin"))
            .count(),
        2
    );
}

/// "The creature you sacrificed" counts even if another player owns it, and
/// one you own that an opponent sacrificed doesn't.
#[test]
fn danse_macabre_counts_a_borrowed_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[CONTROL_MAGIC, DANSE_MACABRE])
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTROL_MAGIC,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &DANSE_MACABRE, vec![], Payment::from_pool());
    // 10 + 5 = 15: "up to", so it may be declined.
    let s = resolve_top(&rigged(&s, 20, &[10]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
}

// ----- Death Tyrant

/// An attacker of yours and a blocker of theirs each make a Zombie; an
/// attacker of theirs and other deaths don't.
#[test]
fn death_tyrant_makes_zombies_in_combat() {
    let zombies = |s: &GameState| mine(s, P0, "Zombie Token").len();
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEATH_TYRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let tyrant = bf(&s, P0, &DEATH_TYRANT);
    assert!(s.has_keyword(tyrant, Keyword::Menace));
    let attacker = bf(&s, P0, &GRIZZLY_BEARS);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
    let s = resolve_stack(&to_damage(&block(&s, P1, blocker, attacker)));
    assert_eq!(zombies(&s), 2);

    let theirs = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers),
        P1,
    )
    .battlefield(P0, &[DEATH_TYRANT, HILL_GIANT])
    .battlefield(P1, &[GRIZZLY_BEARS])
    .build();
    let attacker = bf(&theirs, P1, &GRIZZLY_BEARS);
    let blocker = bf(&theirs, P0, &HILL_GIANT);
    let theirs = to_declare_blockers(&attack(&theirs, P1, &[attacker], P0));
    let theirs = resolve_stack(&to_damage(&block(&theirs, P0, blocker, attacker)));
    assert_eq!(zombies(&theirs), 0);

    let main = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DEATH_TYRANT, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bears = bf(&main, P0, &GRIZZLY_BEARS);
    let main = resolve_stack(&cast(
        &main,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(zombies(&main), 0);
}

/// It returns from the graveyard tapped.
#[test]
fn death_tyrant_returns_tapped() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[DEATH_TYRANT])
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &DEATH_TYRANT,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(s.object(bf(&s, P0, &DEATH_TYRANT)).unwrap().tapped);
}

// ----- Lorcan, Warlock Collector

/// A creature card put into an opponent's graveyard, from anywhere, may be
/// bought for its mana value in life; it's a Warlock, exiled if it would
/// die.
#[test]
fn lorcan_collects_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LORCAN_WARLOCK_COLLECTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[SHIVAN_DRAGON, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[MURDER, MURDER, MURDER, TOME_SCOUR])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let kill = |s: &GameState, id| {
        resolve_top(&cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let asked = resolve_top(&kill(&s, giant));
    let no = pay(&asked, P0, None);
    assert_eq!(no.player(P0).life, 20);
    assert!(no.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let yes = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(yes.player(P0).life, 16);
    let giant = bf(&yes, P0, &HILL_GIANT);
    let c = yes.characteristics(giant).unwrap();
    assert!(c.has_subtype("Warlock") && c.has_subtype("Giant"));
    let dead = kill(&yes, giant);
    assert!(dead.stack.is_empty(), "exiled instead");
    exiled(&dead, &HILL_GIANT);
    // From the library.
    let milled = resolve_top(&cast(
        &s,
        P0,
        &TOME_SCOUR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(milled.stack.len(), 1, "one creature card");
    let milled = pay(&resolve_top(&milled), P0, Some(Payment::from_pool()));
    assert_eq!(milled.player(P0).life, 14);
    assert!(milled.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    // Your own creature isn't collected, nor exiled.
    let own = kill(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(own.stack.is_empty() && own.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Wand of Orcus

/// Attacking: the creature and your Zombies gain deathtouch; its combat
/// damage to a player makes that many Zombies.
#[test]
fn wand_of_orcus_makes_zombies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .attached(P0, &WAND_OF_ORCUS, P0, &HILL_GIANT)
        .build();
    let [giant, zombie, bears] =
        [&HILL_GIANT, &WALKING_CORPSE, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let theirs = bf(&s, P1, &WALKING_CORPSE);
    let s = resolve_top(&attack(&s, P0, &[giant], P1));
    let deathtouch = |id| s.has_keyword(id, Keyword::Deathtouch);
    assert!(deathtouch(giant) && deathtouch(zombie));
    assert!(!deathtouch(bears) && !deathtouch(theirs));
    let s = resolve_stack(&to_damage(&s));
    assert_eq!(mine(&s, P0, "Zombie Token").len(), 3);
}

/// Blocking: deathtouch, and no Zombies for damage to a creature.
#[test]
fn wand_of_orcus_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON, SERRA_ANGEL, HILL_GIANT])
        .attached(P0, &WAND_OF_ORCUS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = resolve_top(&block(&s, P0, bears, giant));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let s = to_damage(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(mine(&s, P0, "Zombie Token").is_empty());
}

/// Rule 400.7: the card in the graveyard has its own mana value, not that of
/// what it was a copy of.
#[test]
fn lorcan_costs_the_cards_mana_value() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[LORCAN_WARLOCK_COLLECTOR])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P1, &[CLONE, MURDER, MURDER])
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = resolve_top(&cast(&s, P1, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P1, vec![dragon]);
    let clone = *s.battlefield.last().unwrap();
    assert_eq!(s.power(clone), Some(5));
    let kill = |s: &GameState, id| {
        resolve_top(&cast(
            s,
            P1,
            &MURDER,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let bought = resolve_top(&kill(&s, clone));
    let bought = pay(&bought, P0, Some(Payment::from_pool()));
    assert_eq!(bought.player(P0).life, 16, "Clone's mana value");
}

/// "Put into a graveyard from anywhere" doesn't look back in time (rule
/// 603.10a): Lorcan dying with the creature collects nothing.
#[test]
fn lorcan_dying_too_collects_nothing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LORCAN_WARLOCK_COLLECTOR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DAMNATION])
        .build();
    let s = resolve_top(&cast(&s, P0, &DAMNATION, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Hellish Rebuke ----------------------------------------------------------------------

/// Hellish Rebuke: a permanent an opponent controls that deals damage to
/// the player who cast it is sacrificed, and its controller loses 2 life,
/// for each Rebuke cast; damage to anyone else does nothing.
#[test]
fn hellish_rebuke_punishes_damage_to_its_caster() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[HELLISH_REBUKE, HELLISH_REBUKE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let pyro = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let rebuke = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        resolve_top(&cast(&s, P0, &HELLISH_REBUKE, vec![], Payment::from_pool()))
    };
    let ping = |s: &GameState, at: Target| {
        let ability = ability_index(s, pyro, "1 damage");
        resolve_top(&activate(s, P1, pyro, ability, vec![at], Payment::default()).unwrap())
    };
    let once = rebuke(&s);
    assert!(ping(&once, Target::Player(P1)).stack.is_empty());
    let t = resolve_stack(&ping(&once, Target::Player(P0)));
    assert!(t.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).is_none());
    assert_eq!((t.player(P0).life, t.player(P1).life), (19, 18));

    let t = resolve_stack(&ping(&rebuke(&once), Target::Player(P0)));
    assert_eq!((t.player(P0).life, t.player(P1).life), (19, 16));
}

/// Hellish Rebuke: under another player's control as it resolves, the
/// permanents of that player's opponents gain the ability, which is still
/// about the player who cast it (ruling).
#[test]
fn hellish_rebuke_names_its_caster_whoever_controls_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[HELLISH_REBUKE])
        .hand(P1, &[COMMANDEER])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Blue, 7)
        .build();
    let s = cast(&s, P0, &HELLISH_REBUKE, vec![], Payment::from_pool());
    let spell = Target::Object(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &COMMANDEER,
        vec![spell],
        Payment::from_pool(),
    ));
    let pyro = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let ping = |at: PlayerId| {
        let i = ability_index(&s, pyro, "1 damage");
        let at = vec![Target::Player(at)];
        resolve_stack(&activate(&s, P0, pyro, i, at, Payment::default()).unwrap())
    };
    assert_eq!(ping(P1).player(P1).life, 19);
    let t = ping(P0);
    assert!(t.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).is_none());
    assert_eq!(t.player(P0).life, 17);
}

// ----- Grave Endeavor

/// The creature is chosen as it resolves, and enters with the counters; the
/// other result is lost and gained even with no creature card there.
#[test]
fn grave_endeavor_returns_a_creature_and_drains() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRAVE_ENDEAVOR])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .graveyard(P1, &[AIR_ELEMENTAL])
        .build();
    let s = cast(&s, P0, &GRAVE_ENDEAVOR, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 10, &[3, 9]));
    let s = option(&s, P0, 0);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    for wrong in [
        s.find_in_graveyard(P0, &SOL_RING).unwrap(),
        s.find_in_graveyard(P1, &AIR_ELEMENTAL).unwrap(),
    ] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 5));
    assert_eq!((s.player(P0).life, s.player(P1).life), (29, 11));

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRAVE_ENDEAVOR])
        .build();
    let s = cast(&s, P0, &GRAVE_ENDEAVOR, vec![], Payment::from_pool());
    let s = option(&resolve_top(&rigged(&s, 10, &[3, 9])), P0, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}
