//! Commander Legends: Battle for Baldur's Gate (CLB): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Kills the creatures these `targets` name, all at once.
fn felisa_after_destroying(s: &GameState, filter: ObjectFilter) -> GameState {
    let wrath = CardDefinition::sorcery(OracleId::new("test-wrath"), "Test Wrath", "{0}")
        .spell(vec![], Effect::Destroy(Objects::Matching(filter)));
    let mut s = s.clone();
    s = Scenario::new().card_in_hand(P0, wrath).add_to(&s);
    let card = s.find_in_hand_named(P0, "Test Wrath").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

fn felisa_inklings(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Inkling Token")
        .map(|o| o.id)
        .collect()
}

/// Felisa: a nontoken creature of yours that dies makes a tapped Inkling for
/// each counter of any kind it had; one with none makes nothing.
#[test]
fn felisa_makes_an_inkling_for_each_counter_of_any_kind() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FELISA_FANG_OF_SILVERQUILL, GRIZZLY_BEARS, SERRA_ANGEL],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("charge".into()), 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 3)
        .build();
    let not_felisa = ObjectFilter::creature().not_supertype(Supertype::Legendary);
    let t = felisa_after_destroying(&s, not_felisa);
    // The Angel had no counters, and the Giant was an opponent's.
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    let inklings = felisa_inklings(&t);
    assert_eq!(inklings.len(), 3);
    for i in inklings {
        assert!(t.object(i).unwrap().tapped);
        assert_eq!(pt(&t, i), (2, 1));
        assert!(t.has_keyword(i, Keyword::Flying));
    }
}

/// Felisa counts itself, and creatures dying with it; a token doesn't count.
#[test]
fn felisa_sees_itself_die_but_not_tokens() {
    let token = CardDefinition::creature_token("Test Token", &[], &["Test"], 2, 2);
    let mut s = Scenario::new()
        .battlefield(P0, &[FELISA_FANG_OF_SILVERQUILL, GRIZZLY_BEARS])
        .counters(
            P0,
            &FELISA_FANG_OF_SILVERQUILL,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-make"), "Test Make", "{0}").spell(
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token, 1).named("made"),
                    Effect::PutCounters {
                        on: Objects::named("made"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(4),
                    },
                ]),
            ),
        )
        .build();
    let make = s.find_in_hand_named(P0, "Test Make").unwrap();
    s = resolve_top(&cast_from(&s, P0, make, vec![], Payment::from_pool()).unwrap());
    let t = felisa_after_destroying(&s, ObjectFilter::creature());
    assert_eq!(t.stack.len(), 2);
    assert_eq!(felisa_inklings(&resolve_stack(&t)).len(), 2);
}

/// Felisa has flying and mentor: a counter on an attacker with less power,
/// checked again as it resolves.
#[test]
fn felisa_mentors_a_weaker_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FELISA_FANG_OF_SILVERQUILL, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let felisa = bf(&s, P0, &FELISA_FANG_OF_SILVERQUILL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(felisa, Keyword::Flying));
    let s = attack(&s, P0, &[felisa, bears, giant], P1);
    let equal = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(apply(&s, equal, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(pt(&resolve_top(&s), bears), (3, 3));
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)]);
    assert_eq!(pt(&resolve_top(&s), bears), (5, 5));
}

use mtg_engine::mechanics::dungeon::UNDERCITY;

/// The tokens named `name` (rule 111.4) the player controls.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    let full = format!("{name} Token");
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            let card = &s.object(*id).unwrap().card;
            card.is_token && (card.name == full || card.name == name)
        })
        .collect()
}

fn on_battlefield(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

fn time(s: &GameState, id: ObjectId) -> u32 {
    let time = CounterKind::Named("time".into());
    s.object(id)
        .unwrap()
        .counters
        .get(&time)
        .copied()
        .unwrap_or(0)
}

fn plus_one(s: &GameState, id: ObjectId) -> u32 {
    let counters = &s.object(id).unwrap().counters;
    counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// A creature card "`name`" with the given types and power/toughness.
fn creature(name: &str, cost: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("clb-m-{name}")),
        name,
        cost,
        types,
        power,
        toughness,
    )
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// `player` answers a choice of objects.
fn try_choose(
    s: &GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects { player, objects },
        &ApplyFlags::NONE,
    )
}

/// From P0's main phase to its end step's first priority or question.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Alaundo's ability, resolved, exiling `card` from hand; Alaundo is
/// untapped again.
fn alaundo(s: &GameState, card: ObjectId) -> GameState {
    let s = resolve_top(&use_ability(s, P0, &ALAUNDO_THE_SEER, "Draw a card", vec![]).unwrap());
    let mut s = choose(&s, P0, vec![card]);
    let it = bf(&s, P0, &ALAUNDO_THE_SEER);
    s.object_mut(it).unwrap().tapped = false;
    s
}

/// Alaundo the Seer: a card is exiled with its mana value in time counters;
/// each later one removes one from every other card you own in exile (even
/// one exiled some other way), not from an opponent's. The last one removed:
/// a creature may be cast free and has haste until end of turn only.
#[test]
fn alaundo_foretells_a_creature() {
    let kind = CounterKind::Named("time".into());
    let s = Scenario::new()
        .battlefield(P0, &[ALAUNDO_THE_SEER])
        .hand(P0, &[BEAR_CUB, FOREST, ISLAND])
        .exile(P0, &[DIVINATION])
        .counters(P0, &DIVINATION, kind.clone(), 5)
        .exile(P1, &[DIVINATION])
        .counters(P1, &DIVINATION, kind, 5)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let hand = |s: &GameState, card: &OracleId| s.find_in_hand(P0, card).unwrap();
    let s = alaundo(&s, hand(&s, &BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 3);
    let bear = exiled(&s, &BEAR_CUB);
    let theirs = exiled_owned_by(&s, P1)[0];
    let mine = exiled(&s, &DIVINATION);
    let (mine, theirs) = if s.object(mine).unwrap().owner == P0 {
        (mine, theirs)
    } else {
        panic!("{theirs:?} is first")
    };
    assert_eq!(
        (time(&s, bear), time(&s, mine), time(&s, theirs)),
        (2, 4, 5)
    );
    // A land: no counters, and so it never triggers.
    let s = alaundo(&s, hand(&s, &FOREST));
    assert_eq!(time(&s, exiled(&s, &FOREST)), 0);
    assert_eq!(time(&s, bear), 1);
    assert!(s.stack.is_empty());
    let s = alaundo(&s, hand(&s, &ISLAND));
    assert_eq!(
        (time(&s, bear), time(&s, mine), time(&s, theirs)),
        (0, 2, 5)
    );
    assert_eq!(s.stack.len(), 1, "the Bear Cub's trigger");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(exiled(&declined, &BEAR_CUB), bear);
    let s = resolve_stack(&cast_from(&s, P0, bear, vec![], free()).unwrap());
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::Haste));
}

/// Astarion, the Decadent: the opponent loses again what they lost this
/// turn, or you gain again what you gained.
#[test]
fn astarion_feeds_or_befriends() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASTARION_THE_DECADENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let astarion = bf(&s, P0, &ASTARION_THE_DECADENT);
    let s = attack(&s, P0, &[astarion], P1);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 13));
    let feed = option(&s, P0, 0);
    let feed = if feed.pending.is_some() {
        choose_targets(&feed, P0, vec![Target::Player(P1)])
    } else {
        feed
    };
    let feed = resolve_top(&feed);
    assert_eq!((feed.player(P0).life, feed.player(P1).life), (24, 6));
    let friends = resolve_top(&option(&s, P0, 1));
    assert_eq!((friends.player(P0).life, friends.player(P1).life), (28, 13));
}

/// Baba Lysaga, Night Witch: up to three permanents; three card types among
/// them (one can have two) drain 3 and draw three, fewer do nothing.
#[test]
fn baba_lysaga_counts_the_types_she_eats() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BABA_LYSAGA_NIGHT_WITCH,
                ORNITHOPTER,
                BEAR_CUB,
                FOREST,
                SOL_RING,
            ],
        )
        .unknown_library(P0, 9)
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let baba = id(&BABA_LYSAGA_NIGHT_WITCH);
    let i = ability_index(&s, baba, "Sacrifice up to three");
    let eat = |food: &[ObjectId]| {
        let payment = Payment {
            additional: food.iter().map(|f| AdditionalCost::Sacrifice(*f)).collect(),
            ..Default::default()
        };
        let s = resolve_top(&activate(&s, P0, baba, i, vec![], payment)?);
        assert!(food.iter().all(|f| !on_battlefield(&s, *f)));
        Ok::<_, InvalidAction>((
            s.player(P0).life,
            s.player(P1).life,
            s.player(P0).hand.len(),
        ))
    };
    let (thopter, bear) = (id(&ORNITHOPTER), id(&BEAR_CUB));
    let (forest, ring) = (id(&FOREST), id(&SOL_RING));
    assert_eq!(eat(&[bear, forest, ring]).unwrap(), (23, 17, 3));
    assert_eq!(eat(&[thopter, forest]).unwrap(), (23, 17, 3));
    assert_eq!(eat(&[thopter, bear, ring]).unwrap(), (20, 20, 0));
    assert_eq!(eat(&[]).unwrap(), (20, 20, 0));
    assert!(eat(&[thopter, bear, ring, forest]).is_err());
}

/// Bane, Bhaal and Myrkul are indestructible while their controller's life
/// is at most half the starting total, even when both fall at once (their
/// ruling); the opponent's life doesn't matter.
#[test]
fn the_dead_three_are_indestructible_at_half_life() {
    for god in [
        BANE_LORD_OF_DARKNESS,
        BHAAL_LORD_OF_MURDER,
        MYRKUL_LORD_OF_BONES,
    ] {
        let at = |mine: i32, theirs: i32| {
            Scenario::new()
                .battlefield(P0, std::slice::from_ref(&god))
                .life(P0, mine)
                .life(P1, theirs)
                .build()
        };
        for (mine, theirs, safe) in [
            (20, 5, false),
            (11, 5, false),
            (10, 20, true),
            (1, 20, true),
        ] {
            let s = at(mine, theirs);
            let id = bf(&s, P0, &god);
            assert_eq!(s.has_keyword(id, Keyword::Indestructible), safe, "{mine}");
        }
        // Seven damage to it and one to its controller at the same time.
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&god))
            .permanent(P1, creature("Brute", "{0}", &[], 9, 9))
            .permanent(P1, creature("Imp", "{0}", &[], 1, 1))
            .life(P0, 11)
            .build();
        let id = bf(&s, P0, &god);
        let (brute, imp) = (named(&s, P1, "Brute"), named(&s, P1, "Imp"));
        let s = to_declare_blockers(&attack(&s, P1, &[brute, imp], P0));
        let s = block(&s, P0, id, brute);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.player(P0).life, 10);
        assert!(on_battlefield(&s, id));
    }
}

/// `card` with a Bear Cub, a token and an opponent's creature, and enough
/// Murders to kill them.
fn murders(card: &OracleId, hand: &[OracleId]) -> GameState {
    plenty(Scenario::new(), P0)
        .battlefield(P0, &[card.clone(), BEAR_CUB])
        .permanent(
            P0,
            registry::token(&mtg_engine::cards::token_ids::RABBIT).unwrap(),
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, MURDER])
        .hand(P0, hand)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build()
}

fn murder(s: &GameState, victim: ObjectId) -> GameState {
    play(s, P0, &MURDER, vec![Target::Object(victim)])
}

/// Bane, Lord of Darkness: the opponent gives you a card, or you may put in
/// a creature card with toughness at most the dead one's.
#[test]
fn bane_makes_the_opponent_choose() {
    let s = murders(&BANE_LORD_OF_DARKNESS, &[GRIZZLY_BEARS, HILL_GIANT, FOREST]);
    // Neither a token nor an opponent's creature triggers it.
    let rabbit = tokens(&s, P0, "Rabbit")[0];
    assert!(murder(&s, rabbit).stack.is_empty());
    assert!(murder(&s, bf(&s, P1, &HILL_GIANT)).stack.is_empty());
    let s = murder(&s, bf(&s, P0, &BEAR_CUB));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_prompt_readable("Bane's choice", &s);
    let held = s.player(P0).hand.len();
    let drawn = option(&s, P1, 0);
    assert_eq!(drawn.player(P0).hand.len(), held + 1);
    assert!(drawn.pending.is_none());

    let s = option(&s, P1, 1);
    let hand = |card: &OracleId| s.find_in_hand(P0, card).unwrap();
    assert!(
        try_choose(&s, P0, vec![hand(&HILL_GIANT)]).is_err(),
        "toughness 3"
    );
    assert!(try_choose(&s, P0, vec![hand(&FOREST)]).is_err());
    let put = choose(&s, P0, vec![hand(&GRIZZLY_BEARS)]);
    assert!(put.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), held);
}

/// Bhaal, Lord of Murder: a +1/+1 counter on any creature, which is goaded.
#[test]
fn bhaal_goads_with_a_counter() {
    let s = murders(&BHAAL_LORD_OF_MURDER, &[]);
    let rabbit = tokens(&s, P0, "Rabbit")[0];
    assert!(murder(&s, rabbit).stack.is_empty());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = murder(&s, bf(&s, P0, &BEAR_CUB));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, giant), (4, 4));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "it's goaded");
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Myrkul, Lord of Bones: the card is exiled, and a token copy of it is an
/// enchantment that is no longer a creature, with the card's own abilities.
#[test]
fn myrkul_keeps_the_dead_as_enchantments() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MYRKUL_LORD_OF_BONES, LLANOWAR_ELVES])
        .permanent(
            P0,
            registry::token(&mtg_engine::cards::token_ids::RABBIT).unwrap(),
        )
        .hand(P0, &[MURDER])
        .build();
    let rabbit = tokens(&s, P0, "Rabbit")[0];
    assert!(murder(&s, rabbit).stack.is_empty());
    let s = resolve_top(&murder(&s, bf(&s, P0, &LLANOWAR_ELVES)));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    let s = option(&s, P0, 1);
    exiled(&s, &LLANOWAR_ELVES);
    let copy = named(&s, P0, "Llanowar Elves");
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_type(CardType::Enchantment) && !c.has_type(CardType::Creature));
    assert!(
        !c.has_subtype("Elf"),
        "205.1b: creature types go with the type"
    );
    assert!(s.object(copy).unwrap().card.is_token);
    let i = s
        .ability_list(copy)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let made = activate_for_mana(&s, P0, copy, i, Payment::default(), ManaType::Green);
    assert!(made.is_ok(), "no summoning sickness for a noncreature");
}

/// Myrkul: with the card gone from the graveyard, nothing is exiled and no
/// copy is made.
#[test]
fn myrkul_needs_the_card_to_exile() {
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MYRKUL_LORD_OF_BONES, LLANOWAR_ELVES])
        .hand(P0, &[MURDER])
        .build();
    s = murder(&s, bf(&s, P0, &LLANOWAR_ELVES));
    let dead = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    s.player_mut(P0).graveyard.retain(|id| *id != dead);
    s.objects.remove(&dead);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield_named(P0, "Llanowar Elves").is_none());
}

/// Cadira, Caller of the Small: a Rabbit for each token you control.
#[test]
fn cadira_doubles_your_tokens() {
    let token = |id| registry::token(id).unwrap();
    use mtg_engine::cards::token_ids::{RABBIT, TREASURE};
    let s = Scenario::new()
        .battlefield(P0, &[CADIRA_CALLER_OF_THE_SMALL, BEAR_CUB])
        .permanent(P0, token(&RABBIT))
        .permanent(P0, token(&TREASURE))
        .permanent(P1, token(&RABBIT))
        .build();
    let cadira = bf(&s, P0, &CADIRA_CALLER_OF_THE_SMALL);
    let s = resolve_top(&hit_unblocked(&s, cadira));
    assert_eq!(tokens(&s, P0, "Rabbit").len(), 3);
    assert_eq!(tokens(&s, P1, "Rabbit").len(), 1);
}

/// Captain N'ghathrod: your Horrors have menace and mill what they deal;
/// at your end step a milled artifact or creature card is yours, not one
/// that was there before.
#[test]
fn captain_nghathrod_mills_and_recruits() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_NGHATHROD, BEAR_CUB])
        .library(P1, &[HILL_GIANT, FOREST, SOL_RING, BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let captain = bf(&s, P0, &CAPTAIN_NGHATHROD);
    assert!(s.has_keyword(captain, Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Menace));
    let s = resolve_top(&hit_unblocked(&s, captain));
    assert_eq!(s.player(P1).library.len(), 1);
    let s = to_end_step(&s);
    let dead = |card: &OracleId| Target::Object(s.find_in_graveyard(P1, card).unwrap());
    let target = |target: Target| {
        let targets = vec![target];
        let player = P0;
        apply(
            &s,
            GameAction::ChooseTargets { player, targets },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(dead(&GRIZZLY_BEARS)).is_err());
    assert!(target(dead(&FOREST)).is_err());
    let ring = resolve_top(&target(dead(&SOL_RING)).unwrap());
    assert!(ring.find_on_battlefield(P0, &SOL_RING).is_some());
    let giant = resolve_top(&target(dead(&HILL_GIANT)).unwrap());
    assert!(giant.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Commander Liara Portyr: attacking the player, spells from exile cost {1}
/// less and the top card may be cast (a land may not be played); attacking
/// only a planeswalker, X is 0. Liara needn't attack.
#[test]
fn commander_liara_portyr_counts_the_players_attacked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMMANDER_LIARA_PORTYR, BEAR_CUB, FOREST, FOREST])
        .battlefield(P1, &[CHANDRA_PYROMASTER])
        .library(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let hit = resolve_top(&attack(&s, P0, &[bear], P1));
    let giant = exiled(&hit, &HILL_GIANT);
    assert_eq!(hit.player(P0).library.len(), 1);
    let mut main = advance_until(&hit, |s| s.turn.step == Step::PostcombatMain);
    let lands: Vec<ObjectId> = main
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| main.object(*id).unwrap().card.name == "Forest")
        .collect();
    main.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    // {3}{R} for {2}{R}.
    let short = cast_from(&main, P0, giant, vec![], Payment::tap(&lands[..1]));
    assert!(short.is_err());
    let paid = cast_from(&main, P0, giant, vec![], Payment::tap(&lands)).unwrap();
    assert!(
        resolve_stack(&paid)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );

    let chandra = AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_PYROMASTER));
    let attacks = vec![AttackDeclaration {
        attacker: bear,
        target: chandra,
    }];
    let s = act(&s, GameAction::declare_attackers(P0, attacks).build());
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
}

/// Commander Liara Portyr: a land exiled may not be played.
#[test]
fn commander_liara_portyr_casts_spells_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMMANDER_LIARA_PORTYR])
        .library(P0, &[FOREST])
        .build();
    let liara = bf(&s, P0, &COMMANDER_LIARA_PORTYR);
    let s = resolve_top(&attack(&s, P0, &[liara], P1));
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let land = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

/// Dynaheir, Invoker Adept: other creatures' {T} abilities work the turn
/// they come in, but they can't attack.
#[test]
fn dynaheir_hurries_abilities_not_attacks() {
    let position = |cards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, cards)
            .hand(P0, &[PRODIGAL_SORCERER])
            .mana(P0, ManaType::Blue, 3)
            .build();
        play(&s, P0, &PRODIGAL_SORCERER, vec![])
    };
    let ping = |s: &GameState| {
        let target = vec![Target::Player(P1)];
        use_ability(s, P0, &PRODIGAL_SORCERER, "damage", target)
    };
    assert!(ping(&position(&[])).is_err());
    let s = position(&[DYNAHEIR_INVOKER_ADEPT]);
    assert_eq!(resolve_top(&ping(&s).unwrap()).player(P1).life, 19);
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    assert!(!s.has_keyword(tim, Keyword::Haste));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[tim], P1).is_err());
}

/// Dynaheir: the next ability activated for four or more mana is copied,
/// with new targets if you choose, once, this turn; cheaper ones pass by.
#[test]
fn dynaheir_copies_the_next_big_ability() {
    let costing = |name: &str, cost: &str| {
        creature(name, "{0}", &[], 1, 1).with_ability(
            Ability::activated(
                vec![Cost::Mana(cost.parse().unwrap())],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Zap: 1 damage to any target."),
        )
    };
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DYNAHEIR_INVOKER_ADEPT])
        .permanent(P0, costing("Small", "{3}"))
        .permanent(P0, costing("Big", "{4}"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let zap = |s: &GameState, name: &str| {
        let id = named(s, P0, name);
        let i = ability_index(s, id, "Zap");
        let target = vec![Target::Player(P1)];
        activate(s, P0, id, i, target, Payment::from_pool()).unwrap()
    };
    let before = resolve_stack(&zap(&s, "Big"));
    assert_eq!(before.player(P1).life, 19);
    let s = resolve_top(&use_ability(&s, P0, &DYNAHEIR_INVOKER_ADEPT, "copy", vec![]).unwrap());
    let s = resolve_stack(&zap(&s, "Small"));
    assert_eq!(s.player(P1).life, 19, "three mana isn't four");
    let s = zap(&s, "Big");
    assert_eq!(s.stack.len(), 2, "the ability and Dynaheir's trigger");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 18));
    let s = resolve_stack(&zap(&s, "Big"));
    assert_eq!(s.player(P1).life, 17, "only the next one");
}

/// Elminster: +2 draws, then scries 2, and the next instant or sorcery
/// spell costs {2} less, once.
#[test]
fn elminster_turns_foresight_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ELMINSTER])
        .hand(P0, &[DIVINATION, DIVINATION, BEAR_CUB])
        .unknown_library(P0, 9)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ELMINSTER, "+2", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    let s = resolve_stack(&keep_all(&s));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
    // {2}{U} for {U}.
    let s = play(&s, P0, &DIVINATION, vec![]);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let second = s.find_in_hand(P0, &DIVINATION).unwrap();
    assert!(cast_from(&s, P0, second, vec![], Payment::from_pool()).is_err());
}

/// Elminster's reduction counts the cards looked at, not the number in
/// "scry N": one card in the library, one looked at.
#[test]
fn elminster_counts_the_cards_looked_at() {
    let s = Scenario::new()
        .battlefield(P0, &[ELMINSTER])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ELMINSTER, "+2", vec![]).unwrap());
    let s = resolve_stack(&keep_all(&s));
    let mut short = s.clone();
    short.player_mut(P0).mana_pool = Default::default();
    short.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let card = s.find_in_hand(P0, &DIVINATION).unwrap();
    assert!(cast_from(&short, P0, card, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

/// Elminster −3: the exiled card's mana value in Faerie Dragons.
#[test]
fn elminster_makes_faerie_dragons() {
    for (top, dragons) in [(HILL_GIANT, 4), (FOREST, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[ELMINSTER])
            .library(P0, std::slice::from_ref(&top))
            .build();
        let s = resolve_top(&use_ability(&s, P0, &ELMINSTER, "−3", vec![]).unwrap());
        exiled(&s, &top);
        let made = tokens(&s, P0, "Faerie Dragon");
        assert_eq!(made.len(), dragons);
        assert!(made.iter().all(|t| s.has_keyword(*t, Keyword::Flying)));
    }
}

/// Faldorn, Dread Wolf Herald: exiles the top card, playable this turn: a
/// spell cast from exile or a land entering from it makes a Wolf; the same
/// from hand doesn't.
#[test]
fn faldorn_howls_for_cards_from_exile() {
    let play_top = |top: OracleId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[FALDORN_DREAD_WOLF_HERALD])
            .hand(P0, &[ISLAND, BEAR_CUB, PLAINS])
            .library(P0, std::slice::from_ref(&top))
            .unknown_library(P1, 5)
            .build();
        let faldorn = bf(&s, P0, &FALDORN_DREAD_WOLF_HERALD);
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let i = ability_index(&s, faldorn, "Exile the top card");
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(island)],
            ..Payment::from_pool()
        };
        let s = resolve_top(&activate(&s, P0, faldorn, i, vec![], payment).unwrap());
        assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
        let card = exiled(&s, &top);
        (s, card)
    };
    let (s, bears) = play_top(GRIZZLY_BEARS);
    let hand = resolve_stack(&play(&s, P0, &BEAR_CUB, vec![]));
    assert!(tokens(&hand, P0, "Wolf").is_empty());
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "on casting");
    let s = resolve_stack(&s);
    assert_eq!(tokens(&s, P0, "Wolf").len(), 1);

    let (s, forest) = play_top(FOREST);
    let hand = resolve_stack(&play_land(&s, P0, &PLAINS));
    assert!(tokens(&hand, P0, "Wolf").is_empty());
    let land = GameAction::play_land(P0, forest).build();
    let s = resolve_stack(&act(&s, land));
    assert_eq!(tokens(&s, P0, "Wolf").len(), 1);
}

/// Firkraag, Cunning Instigator: Dragons attacking goad one creature of the
/// opponent's; a creature that had to attack and hits the opponent is worth a
/// counter and a card, a free attacker isn't.
#[test]
fn firkraag_profits_from_forced_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRKRAAG_CUNNING_INSTIGATOR, JUGGERNAUT, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let (dragon, bear) = (id(&FIRKRAAG_CUNNING_INSTIGATOR), id(&BEAR_CUB));
    let jug = id(&JUGGERNAUT);
    let giant = bf(&s, P1, &HILL_GIANT);
    let run = |attackers: &[ObjectId]| {
        let mut s = attack(&s, P0, attackers, P1);
        if attackers.contains(&dragon) {
            let mine = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            };
            assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
            s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        }
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    let s = run(&[dragon, jug, bear]);
    assert_eq!(plus_one(&s, dragon), 1, "only the Juggernaut had to");
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
}

/// Firkraag: with no Dragon attacking there's nothing to goad; a goaded
/// creature hitting you is no profit.
#[test]
fn firkraag_wants_the_opponent_hit() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[FIRKRAAG_CUNNING_INSTIGATOR])
        .battlefield(P1, &[JUGGERNAUT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &JUGGERNAUT)], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 15);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Gluntch, the Bestower: you or the opponent first (they choose one of
/// their creatures), the other one draws; there's no third player.
#[test]
fn gluntch_bestows_on_two_players() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GLUNTCH_THE_BESTOWER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&to_end_step(&s));
    assert_prompt_readable("Gluntch's first player", &s);
    let (bear, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let mine = option(&s, P0, 0);
    assert!(try_choose(&mine, P0, vec![giant]).is_err());
    let mine = choose(&mine, P0, vec![bear]);
    assert_eq!(plus_one(&mine, bear), 2);
    assert_eq!(
        (mine.player(P0).hand.len(), mine.player(P1).hand.len()),
        (0, 1)
    );
    assert!(tokens(&mine, P0, "Treasure").is_empty());

    let theirs = option(&s, P0, 1);
    assert!(try_choose(&theirs, P0, vec![giant]).is_err(), "they choose");
    let theirs = choose(&theirs, P1, vec![giant]);
    assert_eq!(plus_one(&theirs, giant), 2);
    assert_eq!(
        (theirs.player(P0).hand.len(), theirs.player(P1).hand.len()),
        (1, 0)
    );
}

/// Gluntch: a first player without creatures may be chosen; the second
/// still draws.
#[test]
fn gluntch_may_choose_a_player_without_creatures() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GLUNTCH_THE_BESTOWER])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = option(&resolve_top(&to_end_step(&s)), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.pending.is_none());
}

/// Gorion, Wise Mentor: an Adventure spell may be copied, with a new
/// target; the creature of an adventurer card isn't an Adventure spell.
#[test]
fn gorion_copies_adventures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GORION_WISE_MENTOR])
        .hand(P0, &[BONECRUSHER_GIANT_STOMP])
        .build();
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let as_creature = cast_from(&s, P0, giant, vec![], Payment::from_pool()).unwrap();
    assert_eq!(as_creature.stack.len(), 1);
    let target = vec![Target::Player(P1)];
    let s = cast_adventure(&s, P0, giant, target, Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let declined = resolve_stack(&option(&s, P0, 0));
    assert_eq!(declined.player(P1).life, 18);
    let s = choose_targets(&option(&s, P0, 1), P0, vec![Target::Player(P0)]);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Jan Jansen, Chaos Crafter: an artifact creature becomes two Treasures, a
/// noncreature artifact two Constructs; neither ability takes the other's.
#[test]
fn jan_jansen_recrafts_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JAN_JANSEN_CHAOS_CRAFTER, ORNITHOPTER, SOL_RING, BEAR_CUB],
        )
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let jan = id(&JAN_JANSEN_CHAOS_CRAFTER);
    let craft = |text: &str, what: ObjectId| {
        let i = ability_index(&s, jan, text);
        activate(&s, P0, jan, i, vec![], sacrificing(what)).map(|s| resolve_top(&s))
    };
    let (treasures, constructs) = ("two Treasure", "two 1/1");
    let made = craft(treasures, id(&ORNITHOPTER)).unwrap();
    assert_eq!(tokens(&made, P0, "Treasure").len(), 2);
    let made = craft(constructs, id(&SOL_RING)).unwrap();
    assert_eq!(tokens(&made, P0, "Construct").len(), 2);
    assert!(craft(treasures, id(&SOL_RING)).is_err());
    assert!(craft(treasures, id(&BEAR_CUB)).is_err());
    assert!(craft(constructs, id(&ORNITHOPTER)).is_err());
}

/// Jon Irenicus, Shattered One: the opponent gets the creature with two
/// counters, tapped, goaded for good and never to be sacrificed; when it
/// attacks you draw.
#[test]
fn jon_irenicus_gives_an_unwanted_gift() {
    let s = plenty(Scenario::new(), P1)
        .step(Step::PostcombatMain)
        .battlefield(P0, &[JON_IRENICUS_SHATTERED_ONE, BEAR_CUB])
        .hand(P1, &[VILLAGE_RITES])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_end_step(&s);
    let targets = vec![Target::Player(P1), Target::Object(bear)];
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!(s.object(bear).unwrap().controller, P1);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(pt(&s, bear), (4, 4));
    let mut now = s.clone();
    now.player_mut(P1).mana_pool.add(ManaType::Black, 1);
    let now = act(&now, GameAction::pass(P0));
    let rites = now.find_in_hand(P1, &VILLAGE_RITES).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&now, P1, rites, vec![], payment).is_err());
    // It attacks if able on this turn of theirs, and on every later one.
    let mut s = s;
    for turn in 0..2 {
        s = advance_until(&s, |s| {
            s.turn.active_player == P1
                && s.turn.number >= 2 + 2 * turn
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        assert!(try_declare_attack(&s, P1, &[], P0).is_err());
        let drawn = s.player(P0).hand.len();
        s = resolve_top(&attack(&s, P1, &[bear], P0));
        assert_eq!(s.player(P0).hand.len(), drawn + 1);
        // Jon's trigger on your own turn: nobody else to give away.
        if turn == 0 {
            s = advance_until(&s, |s| {
                matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            });
            s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Unchosen]);
        }
    }
}

/// Jon Irenicus: no creature targeted, nothing happens; your own creature
/// attacking for you draws nothing.
#[test]
fn jon_irenicus_may_keep_everyone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JON_IRENICUS_SHATTERED_ONE, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
    let s = to_end_step(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Unchosen]);
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().controller, P0);
}

/// Kagha, Shadow Archdruid: attacking, deathtouch and mill two; one land or
/// permanent spell a turn from those cards, not from others there, nor an
/// instant, and only on your turn.
#[test]
fn kagha_plays_one_card_milled_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KAGHA_SHADOW_ARCHDRUID])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kagha = bf(&s, P0, &KAGHA_SHADOW_ARCHDRUID);
    let s = resolve_top(&attack(&s, P0, &[kagha], P1));
    assert!(s.has_keyword(kagha, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = with_mana(&s, P0);
    let dead = |s: &GameState, card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let try_it = |s: &GameState, card: &OracleId| {
        cast_from(s, P0, dead(s, card), vec![], Payment::from_pool())
    };
    let land = |s: &GameState| {
        let forest = GameAction::play_land(P0, dead(s, &FOREST)).build();
        apply(s, forest, &ApplyFlags::NONE)
    };
    assert!(try_it(&s, &HILL_GIANT).is_err(), "there before this turn");
    let died = murder(&s, bf(&s, P0, &LLANOWAR_ELVES));
    assert!(
        try_it(&died, &LLANOWAR_ELVES).is_err(),
        "not from the library"
    );
    assert!(try_it(&died, &GRIZZLY_BEARS).is_ok());
    let landed = land(&s).unwrap();
    assert!(landed.find_on_battlefield(P0, &FOREST).is_some());
    assert!(try_it(&landed, &GRIZZLY_BEARS).is_err(), "once a turn");
    let bears = resolve_stack(&try_it(&s, &GRIZZLY_BEARS).unwrap());
    assert!(bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(land(&bears).is_err());
}

/// `player`'s pool filled with ten of each kind of mana.
fn with_mana(s: &GameState, player: PlayerId) -> GameState {
    let mut s = s.clone();
    for kind in ManaType::ALL {
        s.player_mut(player).mana_pool.add(kind, 10);
    }
    s
}

/// Korlessa, Scale Singer: Dragons, and only Dragons, may be cast from the
/// top of your library, for their cost.
#[test]
fn korlessa_sings_up_dragons() {
    let top = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[KORLESSA_SCALE_SINGER])
            .library(P0, &[card, SHIVAN_DRAGON])
            .build();
        let first = s.player(P0).library[0];
        (s, first)
    };
    let (s, dragon) = top(SHIVAN_DRAGON);
    assert!(cast_from(&s, P0, dragon, vec![], Payment::default()).is_err());
    let s = with_mana(&s, P0);
    let second = s.player(P0).library[1];
    assert!(cast_from(&s, P0, second, vec![], Payment::from_pool()).is_err());
    let s = resolve_stack(&cast_from(&s, P0, dragon, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    let (s, bear) = top(BEAR_CUB);
    let s = with_mana(&s, P0);
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
}

/// Lozhan, Dragons' Legacy: an Adventure or Dragon spell deals its mana
/// value (the Adventure's own) in damage; neither another spell nor the
/// creature of an adventurer card triggers it.
#[test]
fn lozhan_breathes_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LOZHAN_DRAGONS_LEGACY])
        .hand(P0, &[SHIVAN_DRAGON, BONECRUSHER_GIANT_STOMP, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cast_it = |card: &OracleId| cast(&s, P0, card, vec![], Payment::from_pool());
    assert!(cast_it(&BEAR_CUB).pending.is_none());
    assert!(cast_it(&BONECRUSHER_GIANT_STOMP).pending.is_none());
    let dragon = choose_targets(&cast_it(&SHIVAN_DRAGON), P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&dragon).player(P1).life, 14);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let card = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let target = vec![Target::Player(P1)];
    let stomp = cast_adventure(&s, P0, card, target, Payment::from_pool()).unwrap();
    let stomp = resolve_top(&choose_targets(&stomp, P0, vec![giant]));
    let giant = bf(&stomp, P1, &HILL_GIANT);
    assert_eq!(stomp.object(giant).unwrap().damage, 2);
}

/// Lozhan can't target a commander, creature or not; players still.
#[test]
fn lozhan_spares_commanders() {
    let s = plenty(Scenario::new(), P0)
        .permanent(P0, with_commanders(&LOZHAN_DRAGONS_LEGACY))
        .hand(P0, &[SHIVAN_DRAGON])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool());
    let target = |target: Target| {
        let choice = GameAction::ChooseTargets {
            player: P0,
            targets: vec![target],
        };
        apply(&s, choice, &ApplyFlags::NONE)
    };
    assert!(target(Target::Object(bf(&s, P1, &HILL_GIANT))).is_err());
    assert!(target(Target::Player(P1)).is_ok());
}

/// Mahadi, Emporium Master: a Treasure for each creature that died this
/// turn, whoever's.
#[test]
fn mahadi_sells_the_dead() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAHADI_EMPORIUM_MASTER, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, MURDER])
        .build();
    let s = murder(&s, bf(&s, P0, &BEAR_CUB));
    let s = murder(&s, bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&to_end_step(&s));
    assert_eq!(tokens(&s, P0, "Treasure").len(), 2);
}

/// Mazzy, Truesword Paladin: an enchanted creature, yours, attacking the
/// opponent gets +2/+0 and trample; a plain one doesn't.
#[test]
fn mazzy_cheers_the_enchanted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAZZY_TRUESWORD_PALADIN])
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let mazzy = bf(&s, P0, &MAZZY_TRUESWORD_PALADIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[mazzy, bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (5, 4));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(pt(&s, mazzy), (3, 4));
}

/// Mazzy: an Aura of yours that dies is exiled and may be cast until the
/// end of your next turn, not after.
#[test]
fn mazzy_gives_auras_another_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAZZY_TRUESWORD_PALADIN])
        .attached(P0, &HOLY_STRENGTH, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = murder(&s, bf(&s, P0, &BEAR_CUB));
    let s = resolve_stack(&s);
    let aura = exiled(&s, &HOLY_STRENGTH);
    let mazzy = bf(&s, P0, &MAZZY_TRUESWORD_PALADIN);
    let cast_on = |s: &GameState| {
        let s = with_mana(s, P0);
        let target = vec![Target::Object(mazzy)];
        cast_from(&s, P0, aura, target, Payment::from_pool())
    };
    assert_eq!(pt(&resolve_stack(&cast_on(&s).unwrap()), mazzy), (4, 6));
    let turns_later = |n: u32| {
        let turn = s.turn.number + n;
        advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    assert!(cast_on(&turns_later(2)).is_ok());
    assert!(cast_on(&turns_later(4)).is_err());
}

/// Miirym, Sentinel Wyrm: another nontoken Dragon of yours is copied, the
/// copy not legendary; the token itself, or a non-Dragon, isn't.
#[test]
fn miirym_doubles_dragons() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MIIRYM_SENTINEL_WYRM])
        .hand(P0, &[KORLESSA_SCALE_SINGER, BEAR_CUB])
        .build();
    let bear = play(&s, P0, &BEAR_CUB, vec![]);
    assert!(bear.stack.is_empty());
    let s = resolve_stack(&play(&s, P0, &KORLESSA_SCALE_SINGER, vec![]));
    let both: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Korlessa, Scale Singer")
        .collect();
    assert_eq!(both.len(), 2, "one is a token, and not legendary");
    for id in both {
        let legendary = s.characteristics(id).unwrap().is_legendary();
        assert_eq!(legendary, !s.object(id).unwrap().card.is_token);
    }
}

/// Miirym's ward {2}.
#[test]
fn miirym_wards_for_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIIRYM_SENTINEL_WYRM])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 5)
        .build();
    let miirym = bf(&s, P0, &MIIRYM_SENTINEL_WYRM);
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(miirym)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(!on_battlefield(&paid, miirym));
    let refused = resolve_stack(&pay(&s, P1, None));
    assert!(on_battlefield(&refused, miirym));
}

/// Minsc & Boo: Boo comes in, or not, as they enter and at your upkeep.
#[test]
fn minsc_brings_boo() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MINSC_BOO_TIMELESS_HEROES])
        .build();
    let s = resolve_top(&play(&s, P0, &MINSC_BOO_TIMELESS_HEROES, vec![]));
    assert!(tokens(&option(&s, P0, 0), P0, "Boo").is_empty());
    let s = option(&s, P0, 1);
    let boo = tokens(&s, P0, "Boo")[0];
    assert_eq!(pt(&s, boo), (1, 1));
    assert!(s.has_keyword(boo, Keyword::Trample) && s.has_keyword(boo, Keyword::Haste));
    assert!(s.characteristics(boo).unwrap().is_legendary());

    let upkeep = Scenario::new().battlefield(P0, &[MINSC_BOO_TIMELESS_HEROES]);
    let s = option(&resolve_top(&at_upkeep_of(upkeep, P0)), P0, 1);
    assert_eq!(tokens(&s, P0, "Boo").len(), 1);
}

/// Minsc & Boo +1: three counters on a creature with trample or haste, or
/// no target at all.
#[test]
fn minsc_trains_the_eager() {
    let s = Scenario::new()
        .battlefield(P0, &[MINSC_BOO_TIMELESS_HEROES, GOBLIN_GUIDE, BEAR_CUB])
        .battlefield(P1, &[THRAKKUS_THE_BUTCHER])
        .build();
    let train = |target: Target| {
        use_ability(&s, P0, &MINSC_BOO_TIMELESS_HEROES, "+1", vec![target]).map(|s| resolve_top(&s))
    };
    let guide = bf(&s, P0, &GOBLIN_GUIDE);
    let thrakkus = bf(&s, P1, &THRAKKUS_THE_BUTCHER);
    assert!(train(Target::Object(bf(&s, P0, &BEAR_CUB))).is_err());
    assert_eq!(plus_one(&train(Target::Object(guide)).unwrap(), guide), 3);
    assert_eq!(
        plus_one(&train(Target::Object(thrakkus)).unwrap(), thrakkus),
        3
    );
    let none = train(Target::Unchosen).unwrap();
    let minsc = bf(&none, P0, &MINSC_BOO_TIMELESS_HEROES);
    assert_eq!(
        none.object(minsc).unwrap().counters[&CounterKind::Loyalty],
        4
    );
}

/// Minsc & Boo −2: the sacrificed creature's power, as it last was, in
/// damage; for a Hamster that many cards too, unless the target is gone.
#[test]
fn minsc_throws_a_creature() {
    let hamster = creature("Hamster", "{0}", &["Hamster"], 4, 4);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MINSC_BOO_TIMELESS_HEROES, HILL_GIANT])
        .permanent(P0, hamster)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 9)
        .build();
    let throw = |what: ObjectId, at: Target| {
        let s = use_ability(&s, P0, &MINSC_BOO_TIMELESS_HEROES, "−2", vec![]).unwrap();
        let s = choose(&resolve_top(&s), P0, vec![what]);
        choose_targets(&s, P0, vec![at])
    };
    let (giant, boo) = (bf(&s, P0, &HILL_GIANT), named(&s, P0, "Hamster"));
    let after = resolve_top(&throw(giant, Target::Player(P1)));
    assert_eq!(
        (after.player(P1).life, after.player(P0).hand.len()),
        (17, 1)
    );
    let after = resolve_top(&throw(boo, Target::Player(P1)));
    assert_eq!(
        (after.player(P1).life, after.player(P0).hand.len()),
        (16, 5)
    );
    let cub = bf(&s, P1, &BEAR_CUB);
    let gone = murder(&throw(boo, Target::Object(cub)), cub);
    let gone = resolve_stack(&gone);
    assert_eq!(gone.player(P0).hand.len(), 0, "no target, no cards");
    // Nothing to sacrifice: nothing thrown.
    let alone = Scenario::new()
        .battlefield(P0, &[MINSC_BOO_TIMELESS_HEROES])
        .build();
    let alone = use_ability(&alone, P0, &MINSC_BOO_TIMELESS_HEROES, "−2", vec![]).unwrap();
    let alone = resolve_top(&alone);
    assert!(alone.pending.is_none() && alone.stack.is_empty());
}

fn with_experience(s: &GameState, player: PlayerId, n: u32) -> GameState {
    let mut s = s.clone();
    let experience = CounterKind::Named("experience".into());
    s.player_mut(player).counters.insert(experience, n);
    s
}

/// Minthara, Merciless Soul: an experience counter at your end step if a
/// permanent of yours left this turn; +1/+0 each for your creatures.
#[test]
fn minthara_learns_from_losses() {
    let experience = |s: &GameState| {
        let counter = CounterKind::Named("experience".into());
        s.player(P0).counters.get(&counter).copied().unwrap_or(0)
    };
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MINTHARA_MERCILESS_SOUL, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .build();
    let quiet = murder(&s, bf(&s, P1, &HILL_GIANT));
    assert!(to_end_step(&quiet).stack.is_empty());
    let s = murder(&s, bf(&s, P0, &LLANOWAR_ELVES));
    let s = resolve_top(&to_end_step(&s));
    assert_eq!(experience(&s), 1);
    let (minthara, bear) = (bf(&s, P0, &MINTHARA_MERCILESS_SOUL), bf(&s, P0, &BEAR_CUB));
    assert_eq!((pt(&s, minthara), pt(&s, bear)), ((3, 2), (3, 2)));
    let s = with_experience(&s, P0, 3);
    assert_eq!(pt(&s, bear), (5, 2));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// Minthara's ward {X}: her controller's experience counters, not the
/// caster's; none, and there's nothing to pay.
#[test]
fn minthara_wards_with_experience() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MINTHARA_MERCILESS_SOUL])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 5)
        .build();
    let minthara = bf(&s, P0, &MINTHARA_MERCILESS_SOUL);
    let target = |s: &GameState| {
        let at = vec![Target::Object(minthara)];
        resolve_top(&cast(s, P1, &MURDER, at, Payment::from_pool()))
    };
    let two = target(&with_experience(&with_experience(&s, P0, 2), P1, 7));
    assert_prompt_readable("Minthara's ward", &two);
    let paid = pay(&two, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).mana_pool.total(), 0);
    assert!(!on_battlefield(&resolve_stack(&paid), minthara));
    assert!(on_battlefield(
        &resolve_stack(&pay(&two, P1, None)),
        minthara
    ));
    let three = target(&with_experience(&s, P0, 3));
    let short = GameAction::PayCost {
        player: P1,
        payment: Some(Payment::from_pool()),
    };
    assert!(apply(&three, short, &ApplyFlags::NONE).is_err());
    let none = target(&s);
    let none = if none.pending.is_some() {
        pay(&none, P1, Some(Payment::default()))
    } else {
        none
    };
    assert!(!on_battlefield(&resolve_stack(&none), minthara));
}

/// Nalia de'Arnise: Clerics, Rogues, Warriors and Wizards, one class is
/// enough, from the top of your library; nothing else.
#[test]
fn nalia_casts_the_party_off_the_top() {
    for (class, may) in [
        ("Cleric", true),
        ("Rogue", true),
        ("Warrior", true),
        ("Wizard", true),
        ("Knight", false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[NALIA_DEARNISE])
            .card_in_library(P0, creature("Top", "{1}", &[class], 1, 1))
            .build();
        let s = with_mana(&s, P0);
        let top = s.player(P0).library[0];
        let cast = cast_from(&s, P0, top, vec![], Payment::from_pool());
        assert_eq!(cast.is_ok(), may, "{class}");
    }
}

/// Nalia: a full party at your combat: a counter and deathtouch for each
/// creature you control, party or not; three members don't, nor four when
/// one leaves in response.
#[test]
fn nalia_leads_a_full_party() {
    let position = |classes: &[&str]| {
        let mut s = Scenario::new()
            .battlefield(P0, &[NALIA_DEARNISE, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT]);
        for class in classes {
            s = s.permanent(P0, creature(class, "{0}", &[class], 1, 1));
        }
        advance_until(&s.build(), |s| s.turn.step == Step::BeginningOfCombat)
    };
    assert!(position(&["Cleric", "Warrior"]).stack.is_empty());
    let s = position(&["Cleric", "Warrior", "Wizard"]);
    assert_eq!(s.stack.len(), 1);
    let bear = bf(&s, P0, &BEAR_CUB);
    let after = resolve_top(&s);
    assert_eq!(pt(&after, bear), (3, 3));
    assert!(after.has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(plus_one(&after, bf(&after, P1, &HILL_GIANT)), 0);
    let wizard = named(&s, P0, "Wizard");
    let s = with_mana(&s, P0);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(wizard)]);
    assert_eq!(pt(&resolve_top(&s), bear), (2, 2));
}

/// Neera, Wild Mage: the spell goes to the bottom, and the first nonland
/// card may be cast free; whatever was revealed and not cast goes to the
/// bottom too.
#[test]
fn neera_trades_a_spell_for_a_surprise() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NEERA_WILD_MAGE])
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let kept = resolve_stack(&option(&s, P0, 0));
    assert!(kept.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(kept.player(P0).library.len(), 4);
    // Once each turn, even declined.
    let again = cast(&kept, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(again.stack.len(), 1);

    let s = option(&s, P0, 1);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(find_in_library(&s, P0, &BEAR_CUB).is_some());
    let took = cast_from(&s, P0, giant, vec![], free()).unwrap();
    let took = resolve_stack(&took);
    assert!(took.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let names = |s: &GameState| -> Vec<String> {
        let library = s.player(P0).library.iter();
        library
            .map(|id| s.object(*id).unwrap().card.name.to_string())
            .collect()
    };
    let library = names(&took);
    assert_eq!(library[..2], ["Llanowar Elves", "Bear Cub"]);
    assert_eq!(library.len(), 4);
    let passed = option(&s, P0, 0);
    let library = names(&passed);
    assert_eq!(library[..2], ["Llanowar Elves", "Bear Cub"]);
    assert_eq!(library.len(), 5);
    assert!(passed.stack.is_empty());
}

/// Neera: a spell that has left the stack can't be put away, and nothing is
/// revealed.
#[test]
fn neera_needs_the_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NEERA_WILD_MAGE])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[FOREST, HILL_GIANT])
        .build();
    let mut s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    // The spell is gone (countered, say).
    s.stack.remove(0);
    s.objects.remove(&spell);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Nine-Fingers Keene: a Gate from the top nine onto the battlefield; with
/// nine Gates then, the rest to hand, else to the bottom. No Gate put, but
/// nine already: to hand too.
#[test]
fn nine_fingers_keene_collects_gates() {
    let position = |gates: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[NINE_FINGERS_KEENE])
            .battlefield(P0, &vec![HEAP_GATE; gates])
            .library(P0, &[SEA_GATE, BEAR_CUB])
            .unknown_library(P0, 8)
            .build();
        let keene = bf(&s, P0, &NINE_FINGERS_KEENE);
        resolve_top(&hit_unblocked(&s, keene))
    };
    let s = position(8);
    let (gate, bear) = (s.player(P0).library[0], s.player(P0).library[1]);
    assert!(try_choose(&s, P0, vec![bear]).is_err());
    let finish = |s: GameState| match s.pending {
        Some(Decision::EnterChoice { .. }) => option(&s, P0, 0),
        _ => s,
    };
    let nine = finish(choose(&s, P0, vec![gate]));
    assert_eq!(
        (nine.player(P0).hand.len(), nine.player(P0).library.len()),
        (8, 1)
    );
    let eight = choose(&s, P0, vec![]);
    assert_eq!(
        (eight.player(P0).hand.len(), eight.player(P0).library.len()),
        (0, 10)
    );
    assert!(!eight.player(P0).library[..1].contains(&gate));
    let s = position(9);
    let none = choose(&s, P0, vec![]);
    assert_eq!(
        (none.player(P0).hand.len(), none.player(P0).library.len()),
        (9, 1)
    );
}

/// Nine-Fingers Keene: ward—pay 9 life.
#[test]
fn nine_fingers_keene_costs_nine_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NINE_FINGERS_KEENE])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let keene = bf(&s, P0, &NINE_FINGERS_KEENE);
    let at = vec![Target::Object(keene)];
    let s = resolve_top(&cast(&s, P1, &MURDER, at, Payment::from_pool()));
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::default())));
    assert_eq!(paid.player(P1).life, 11);
    assert!(!on_battlefield(&paid, keene));
    let refused = resolve_stack(&pay(&s, P1, None));
    assert_eq!(refused.player(P1).life, 20);
    assert!(on_battlefield(&refused, keene));
}

/// Oji, the Exquisite Blade: 2 life and scry 2; the second spell of a turn
/// flickers a creature of yours, returned to its owner; or nothing.
#[test]
fn oji_flickers_on_the_second_spell() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[OJI_THE_EXQUISITE_BLADE, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &OJI_THE_EXQUISITE_BLADE, vec![]));
    assert_eq!(s.player(P0).life, 22);
    let s = keep_all(&s);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let oji = bf(&s, P0, &OJI_THE_EXQUISITE_BLADE);
    let none = resolve_stack(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(on_battlefield(&none, oji));
    let third = cast(&none, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(third.stack.len(), 1, "only the second");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(oji)]));
    assert_ne!(bf(&s, P0, &OJI_THE_EXQUISITE_BLADE), oji);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 24);
}

/// Oji: a creature you control but don't own goes back to its owner; a
/// token is gone.
#[test]
fn oji_returns_creatures_to_their_owners() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[OJI_THE_EXQUISITE_BLADE])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(
            P0,
            registry::token(&mtg_engine::cards::token_ids::RABBIT).unwrap(),
        )
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let rabbit = tokens(&s, P0, "Rabbit")[0];
    // P0 has taken control of the Giant.
    let mut s = s;
    let it = s.object_mut(giant).unwrap();
    it.controller = P0;
    it.base_controller = Some(P0);
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let flick = |id| resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
    assert!(flick(giant).find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(tokens(&flick(rabbit), P0, "Rabbit").is_empty());
}

/// Raggadragga, Goreguts Boss: creatures with a mana ability get +2/+2 and
/// untap as they attack; others don't.
#[test]
fn raggadragga_favors_mana_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGGADRAGGA_GOREGUTS_BOSS, LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let (elves, bear) = (id(&LLANOWAR_ELVES), id(&BEAR_CUB));
    assert_eq!((pt(&s, elves), pt(&s, bear)), ((3, 3), (2, 2)));
    assert_eq!(pt(&s, bf(&s, P1, &LLANOWAR_ELVES)), (1, 1));
    assert_eq!(pt(&s, id(&RAGGADRAGGA_GOREGUTS_BOSS)), (4, 4));
    let s = attack(&s, P0, &[elves, bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.object(elves).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
}

/// Raggadragga: seven mana spent on a spell: untap target creature, +7/+7
/// and trample until end of turn; six isn't enough.
#[test]
fn raggadragga_rewards_seven_mana() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RAGGADRAGGA_GOREGUTS_BOSS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .card_in_hand(P0, creature("Seven", "{7}", &[], 7, 7))
        .card_in_hand(P0, creature("Six", "{6}", &[], 6, 6))
        .build();
    let cast_it = |name: &str| {
        let hand = &s.player(P0).hand;
        let card = hand
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == name);
        cast_from(&s, P0, *card.unwrap(), vec![], Payment::from_pool()).unwrap()
    };
    assert!(cast_it("Six").pending.is_none());
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(
        &cast_it("Seven"),
        P0,
        vec![Target::Object(bear)],
    ));
    assert_eq!(pt(&s, bear), (9, 9));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.object(bear).unwrap().tapped);
}

/// Raphael, Fiendish Savior: your other Demons, Devils, Imps and Tieflings
/// get +1/+1 and lifelink.
#[test]
fn raphael_empowers_fiends() {
    let mut s = Scenario::new().battlefield(P0, &[RAPHAEL_FIENDISH_SAVIOR]);
    for kind in ["Demon", "Devil", "Imp", "Tiefling", "Angel"] {
        s = s.permanent(P0, creature(kind, "{0}", &[kind], 1, 1));
    }
    let s = s
        .permanent(P1, creature("Demon", "{0}", &["Demon"], 1, 1))
        .build();
    for kind in ["Demon", "Devil", "Imp", "Tiefling"] {
        let id = named(&s, P0, kind);
        assert_eq!(pt(&s, id), (2, 2), "{kind}");
        assert!(s.has_keyword(id, Keyword::Lifelink));
    }
    assert_eq!(pt(&s, named(&s, P0, "Angel")), (1, 1));
    assert_eq!(pt(&s, named(&s, P1, "Demon")), (1, 1));
    let raphael = bf(&s, P0, &RAPHAEL_FIENDISH_SAVIOR);
    assert_eq!(pt(&s, raphael), (4, 4));
    assert!(!s.has_keyword(raphael, Keyword::Lifelink));
}

/// Raphael: at each end step a Devil if a creature card was put into your
/// graveyard from anywhere: dying, discarded or milled; not a token, a
/// noncreature card or an opponent's card.
#[test]
fn raphael_answers_a_creature_card_in_your_graveyard() {
    use mtg_engine::cards::token_ids::RABBIT;
    let position = |active: PlayerId| {
        plenty(plenty(Scenario::new(), P0), P1)
            .active_player(active)
            .battlefield(P0, &[RAPHAEL_FIENDISH_SAVIOR, BEAR_CUB])
            .permanent(P0, registry::token(&RABBIT).unwrap())
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MURDER])
            .hand(P1, &[MURDER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let devils = |s: &GameState| {
        let s = to_end_step(s);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        tokens(&s, P0, "Devil").len()
    };
    let s = position(P0);
    assert_eq!(devils(&murder(&s, bf(&s, P0, &BEAR_CUB))), 1);
    assert_eq!(devils(&murder(&s, tokens(&s, P0, "Rabbit")[0])), 0);
    assert_eq!(devils(&murder(&s, bf(&s, P1, &HILL_GIANT))), 0);
    // On the opponent's turn too.
    let s = position(P1);
    let cub = vec![Target::Object(bf(&s, P0, &BEAR_CUB))];
    let s = play(&s, P1, &MURDER, cub);
    assert_eq!(devils(&s), 1);
    // The card from hand.
    let s = Scenario::new()
        .battlefield(P0, &[RAPHAEL_FIENDISH_SAVIOR, FALDORN_DREAD_WOLF_HERALD])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let faldorn = bf(&s, P0, &FALDORN_DREAD_WOLF_HERALD);
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(s.player(P0).hand[0])],
        ..Payment::from_pool()
    };
    let i = ability_index(&s, faldorn, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, faldorn, i, vec![], payment).unwrap());
    assert_eq!(devils(&s), 1);
}

/// Raphael counts creature cards, as they are in the graveyard: an artifact
/// that was a creature isn't one, a bestowed Aura is.
#[test]
fn raphael_reads_the_card_in_the_graveyard() {
    let position = || {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[RAPHAEL_FIENDISH_SAVIOR, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let devils = |s: &GameState| {
        let s = to_end_step(s);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        tokens(&s, P0, "Devil").len()
    };
    let s = position()
        .battlefield(P0, &[DIRE_MIMIC])
        .hand(P0, &[MURDER])
        .build();
    let mimic = bf(&s, P0, &DIRE_MIMIC);
    let s = resolve_top(&use_ability(&s, P0, &DIRE_MIMIC, "Shapeshifter", vec![]).unwrap());
    assert!(s.is_creature(mimic));
    let s = murder(&s, mimic);
    assert!(s.find_in_graveyard(P0, &DIRE_MIMIC).is_some());
    assert_eq!(devils(&s), 0);

    let s = position().hand(P0, &[HOPEFUL_EIDOLON, NATURALIZE]).build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast_bestowed(&s, P0, &HOPEFUL_EIDOLON, giant);
    let aura = bf(&s, P0, &HOPEFUL_EIDOLON);
    assert!(!s.is_creature(aura));
    let s = play(&s, P0, &NATURALIZE, vec![Target::Object(aura)]);
    assert!(s.find_in_graveyard(P0, &HOPEFUL_EIDOLON).is_some());
    assert_eq!(devils(&s), 1);
}

/// Rilsa Rael, Kingpin: the initiative as she enters; an attacker gains
/// deathtouch, and with a dungeon completed +5/+0, first strike and menace.
#[test]
fn rilsa_rael_arms_an_attacker() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RILSA_RAEL_KINGPIN])
        .build();
    let s = resolve_top(&play(&s, P0, &RILSA_RAEL_KINGPIN, vec![]));
    assert_eq!(s.initiative, Some(P0));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RILSA_RAEL_KINGPIN, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let mut done = s.clone();
    done.player_mut(P0).completed_dungeons.push(UNDERCITY);
    for (s, power, more) in [(s, 2, false), (done, 7, true)] {
        let s = attack(&s, P0, &[bear], P1);
        let rilsa = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bf(&s, P0, &RILSA_RAEL_KINGPIN))],
        };
        if s.pending.is_some() {
            assert!(
                apply(&s, rilsa, &ApplyFlags::NONE).is_err(),
                "not attacking"
            );
        }
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(bear)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(pt(&s, bear), (power, 2));
        assert!(s.has_keyword(bear, Keyword::Deathtouch));
        assert_eq!(s.has_keyword(bear, Keyword::FirstStrike), more);
        assert_eq!(s.has_keyword(bear, Keyword::Menace), more);
    }
}

/// Tasha, the Witch Queen: +1 draws and takes an instant or sorcery card
/// from the opponent's graveyard; −3 casts it free, and a spell you don't
/// own makes a Demon.
#[test]
fn tasha_steals_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TASHA_THE_WITCH_QUEEN])
        .graveyard(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plus = |target: Target| {
        use_ability(&s, P0, &TASHA_THE_WITCH_QUEEN, "+1", vec![target]).map(|s| resolve_top(&s))
    };
    let dead = |p, card: &OracleId| Target::Object(s.find_in_graveyard(p, card).unwrap());
    assert!(plus(dead(P1, &BEAR_CUB)).is_err());
    assert!(plus(dead(P0, &LIGHTNING_BOLT)).is_err());
    let none = plus(Target::Unchosen).unwrap();
    assert_eq!((none.player(P0).hand.len(), none.exile.len()), (1, 0));
    let s = plus(dead(P1, &LIGHTNING_BOLT)).unwrap();
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let page = CounterKind::Named("page".into());
    assert_eq!(s.object(bolt).unwrap().counters[&page], 1);
    let s = advance_until(&s, |s| {
        s.turn.number > 2 && s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = use_ability(&s, P0, &TASHA_THE_WITCH_QUEEN, "−3", vec![]).unwrap();
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(tokens(&s, P0, "Demon").len(), 1);
}

/// Tasha: your own spells make no Demon; −3 only as it resolves.
#[test]
fn tasha_ignores_your_own_spells() {
    let page = CounterKind::Named("page".into());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TASHA_THE_WITCH_QUEEN])
        .hand(P0, &[BEAR_CUB])
        .exile(P1, &[DIVINATION, OPT])
        .counters(P1, &DIVINATION, page, 1)
        .build();
    assert_eq!(
        cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool())
            .stack
            .len(),
        1
    );
    let (paged, plain) = (exiled(&s, &DIVINATION), exiled(&s, &OPT));
    assert!(cast_from(&s, P0, paged, vec![], Payment::from_pool()).is_err());
    let s = use_ability(&s, P0, &TASHA_THE_WITCH_QUEEN, "−3", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(cast_from(&s, P0, plain, vec![], free()).is_err());
    assert!(cast_from(&s, P0, paged, vec![], free()).is_ok());
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(cast_from(&declined, P0, paged, vec![], free()).is_err());
}

/// The Council of Four: each player's second card and second spell in their
/// own turn; not in another player's turn.
#[test]
fn the_council_of_four_watches_each_turn() {
    let position = |active: PlayerId| {
        plenty(plenty(Scenario::new(), P0), P1)
            .active_player(active)
            .battlefield(P0, &[THE_COUNCIL_OF_FOUR])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .hand(P1, &[DIVINATION, BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build()
    };
    let s = position(P1);
    let s = resolve_stack(&play(&s, P1, &DIVINATION, vec![]));
    assert_eq!(s.player(P0).hand.len(), 3, "their second card, yours");
    assert!(tokens(&s, P0, "Knight").is_empty());
    let s = resolve_stack(&play(&s, P1, &BEAR_CUB, vec![]));
    assert_eq!(tokens(&s, P0, "Knight").len(), 1);
    let s = resolve_stack(&play(&s, P1, &GRIZZLY_BEARS, vec![]));
    assert_eq!(tokens(&s, P0, "Knight").len(), 1, "a third isn't a second");

    for (active, knights) in [(P0, 1), (P1, 0)] {
        let mut s = position(active);
        for _ in 0..2 {
            if active == P1 {
                s = act(&s, GameAction::pass(P1));
            }
            s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
        }
        assert_eq!(tokens(&s, P0, "Knight").len(), knights);
    }
}

/// Thrakkus the Butcher: each Dragon you control doubles its power as the
/// ability resolves, for the turn.
#[test]
fn thrakkus_doubles_dragons() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRAKKUS_THE_BUTCHER, SHIVAN_DRAGON, BEAR_CUB])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 5)
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let (thrakkus, shivan, bear) = (id(&THRAKKUS_THE_BUTCHER), id(&SHIVAN_DRAGON), id(&BEAR_CUB));
    let theirs = bf(&s, P1, &SHIVAN_DRAGON);
    let s = attack(&s, P0, &[thrakkus], P1);
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(thrakkus)]);
    let s = resolve_top(&s);
    assert_eq!((pt(&s, thrakkus), pt(&s, shivan)), ((12, 7), (10, 5)));
    assert_eq!((pt(&s, bear), pt(&s, theirs)), ((2, 2), (5, 5)));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, thrakkus), (3, 4));
}

/// Zevlor, Elturel Exile: with one opponent there's no "other opponent":
/// the ability can be used and the spell is never copied.
#[test]
fn zevlor_has_no_other_opponent_to_aim_at() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZEVLOR_ELTUREL_EXILE])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &ZEVLOR_ELTUREL_EXILE, "copy", vec![]).unwrap());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn duke_ulder_ravengard_gives_another_creature_haste_and_myriad() {
    let mut s = Scenario::new()
        .battlefield(P0, &[DUKE_ULDER_RAVENGARD, BEAR_CUB])
        .build();
    let duke = s.find_on_battlefield(P0, &DUKE_ULDER_RAVENGARD).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    s.object_mut(cub).unwrap().summoning_sick = true;
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if s.pending.is_some() {
        assert!(try_choose_target(&s, duke).is_err(), "another");
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[cub], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    assert_eq!(resolve_top(&s).battlefield.len(), 2);
}

fn try_choose_target(s: &GameState, target: ObjectId) -> Result<GameState, InvalidAction> {
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(target)],
    };
    apply(s, action, &ApplyFlags::default())
}

/// Rule 605.1b (and the card's ruling): a triggered mana ability is a mana
/// ability.
#[test]
fn raggadragga_counts_triggered_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGGADRAGGA_GOREGUTS_BOSS, CRYPT_GHAST, MANABARBS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &CRYPT_GHAST)), (4, 4));
}

/// Rule 608.2h: the sacrificed creature's power as it last existed on the
/// battlefield, though its card has left the graveyard since.
#[test]
fn minsc_remembers_a_creature_whose_card_is_gone() {
    let mut s = Scenario::new()
        .battlefield(P0, &[MINSC_BOO_TIMELESS_HEROES, BEAR_CUB])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-cage"), "Cage", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            ),
        )
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let counters = &mut s.object_mut(cub).unwrap().counters;
    counters.insert(CounterKind::PlusOnePlusOne, 3);
    let s = resolve_top(&use_ability(&s, P0, &MINSC_BOO_TIMELESS_HEROES, "−2", vec![]).unwrap());
    let s = if s.pending.is_some() && s.object(cub).is_some() {
        choose(&s, P0, vec![cub])
    } else {
        s
    };
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let cage = s.find_in_hand_named(P0, "Cage").unwrap();
    let at = vec![Target::Object(card)];
    let s = resolve_top(&cast_from(&s, P0, cage, at, Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert_eq!(resolve_top(&s).player(P1).life, 15);
}

/// Rules 118.11 / 118.12: having chosen to put the spell away is what
/// counts, though a spell cast with flashback is exiled instead (702.34a).
#[test]
fn neera_takes_a_flashback_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NEERA_WILD_MAGE])
        .graveyard(P0, &[FAITHLESS_LOOTING])
        .library(P0, &[FOREST, HILL_GIANT])
        .build();
    let card = s.find_in_graveyard(P0, &FAITHLESS_LOOTING).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let s = option(&s, P0, 1);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Faithless Looting")
    );
}
