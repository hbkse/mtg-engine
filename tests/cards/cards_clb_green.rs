//! Behaviour tests for the green Commander Legends: Battle for Baldur's
//! Gate (CLB) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

const GREEN: ManaType = ManaType::Green;

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// P0's permanents with this name.
fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    let mut names: Vec<String> = ids
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    names.sort();
    names
}

/// A free sorcery with this effect.
fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

/// Casts the free sorcery from P0's hand and resolves it.
fn play_test(s: &GameState, name: &str) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &OracleId::new(format!("test-{name}")),
        vec![],
        Payment::from_pool(),
    ))
}

fn treasure() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-treasure"), "Treasure Token", "")
        .with_subtypes(&["Treasure"])
}

/// Attacks P1 with these creatures of P0's.
fn attacks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

/// The next turn has begun: "until end of turn" is over.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| n.turn.number > s.turn.number)
}

fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

fn candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Backgrounds

/// Acolyte of Bahamut: each commander creature's ability takes {2} off the
/// first Dragon spell of the turn, whatever was cast before it.
#[test]
fn acolyte_of_bahamut_discounts_the_first_dragon() {
    let build = |acolyte: CardDefinition, creatures: &[OracleId]| {
        Scenario::new()
            .permanent(P0, acolyte)
            .battlefield(P0, creatures)
            .hand(P0, &[SHIVAN_DRAGON, SHIVAN_DRAGON, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 9)
            .mana(P0, GREEN, 1)
            .build()
    };
    let spent = |s: &GameState, card: &OracleId| {
        let before = s.player(P0).mana_pool.total();
        let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
        (before - s.player(P0).mana_pool.total(), s)
    };
    let s = build(with_commanders(&ACOLYTE_OF_BAHAMUT), &[LLANOWAR_ELVES]);
    let (n, _) = spent(&s, &SHIVAN_DRAGON);
    assert_eq!(n, 4);
    // A Bears first (a second creature to have the ability) doesn't use it
    // up; then both creatures have it.
    let (n, s) = spent(&s, &GRIZZLY_BEARS);
    assert_eq!(n, 2);
    let (n, s) = spent(&s, &SHIVAN_DRAGON);
    assert_eq!(n, 2);
    assert!(
        try_cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()).is_ok(),
        "six mana left"
    );
    let (n, _) = spent(&s, &SHIVAN_DRAGON);
    assert_eq!(n, 6, "the second Dragon costs full price");
    // The card itself: no creature is a commander.
    let real = build(
        mtg_engine::registry::card(&ACOLYTE_OF_BAHAMUT).unwrap(),
        &[LLANOWAR_ELVES],
    );
    assert_eq!(spent(&real, &SHIVAN_DRAGON).0, 6);
}

/// Cloakwood Hermit: two tapped Squirrels if a creature card went to your
/// graveyard this turn; a land card or an opponent's creature doesn't count,
/// and it needn't have been there with the creature.
#[test]
fn cloakwood_hermit_makes_squirrels() {
    let squirrels = |hermit: CardDefinition, mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, hermit)
            .battlefield(P0, &[LLANOWAR_ELVES])
            .graveyard_this_turn(P0, mine)
            .graveyard_this_turn(P1, theirs)
            .build();
        let s = resolve_stack(&to_end_step(&s));
        let made = named(&s, "Squirrel Token");
        assert!(made.iter().all(|id| s.object(*id).unwrap().tapped));
        assert!(made.iter().all(|id| pt(&s, *id) == (1, 1)));
        made.len()
    };
    let hermit = || with_commanders(&CLOAKWOOD_HERMIT);
    assert_eq!(squirrels(hermit(), &[GRIZZLY_BEARS], &[]), 2);
    assert_eq!(squirrels(hermit(), &[FOREST], &[GRIZZLY_BEARS]), 0);
    let real = mtg_engine::registry::card(&CLOAKWOOD_HERMIT).unwrap();
    assert_eq!(squirrels(real, &[GRIZZLY_BEARS], &[]), 0);

    // A land that was a creature as it died isn't a creature card.
    let s = Scenario::new()
        .permanent(P0, hermit())
        .battlefield(P0, &[SILVANUSS_INVOKER, FOREST])
        .hand(P0, &[STONE_RAIN])
        .mana(P0, GREEN, 8)
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = use_ability(&s, P0, &SILVANUSS_INVOKER, "Conjure", obj(forest)).unwrap();
    let s = play(&resolve_top(&s), P0, &STONE_RAIN, obj(forest));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_stack(&to_end_step(&s));
    assert!(named(&s, "Squirrel Token").is_empty());

    // The creature card needn't still be in the graveyard.
    let back = Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_graveyard()));
    let s = Scenario::new()
        .permanent(P0, hermit())
        .battlefield(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, sorcery("back", vec![], back))
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, obj(bf(&s, P0, &GRIZZLY_BEARS)));
    let s = play_test(&s, "back");
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_stack(&to_end_step(&s));
    assert_eq!(named(&s, "Squirrel Token").len(), 2);
}

/// Hardy Outlander: another creature gets the attacker's power, counted as
/// the ability resolves (as it last existed if it's gone, 0 if negative);
/// not for a planeswalker attacked.
#[test]
fn hardy_outlander_shares_the_attackers_power() {
    let shrink = |name: &str, n: i32| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, n, 0))
    };
    let build = |outlander: CardDefinition| {
        Scenario::new()
            .permanent(P0, outlander)
            .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
            .battlefield(P1, &[SORIN_SOLEMN_VISITOR])
            .card_in_hand(P0, shrink("grow", 2))
            .card_in_hand(P0, shrink("shrink", -5))
            .hand(P0, &[SHOCK, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = build(with_commanders(&HARDY_OUTLANDER));
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &GRIZZLY_BEARS));
    let asked = attack(&s, P0, &[giant], P1);
    assert!(
        apply(
            &asked,
            GameAction::ChooseTargets {
                player: P0,
                targets: obj(giant)
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let on = choose_targets(&asked, P0, obj(bears));
    assert_eq!(pt(&resolve_top(&on), bears), (5, 5));
    let respond = |card: OracleId| {
        let s = cast(&on, P0, &card, obj(giant), Payment::from_pool());
        resolve_top(&resolve_top(&s))
    };
    assert_eq!(pt(&respond(OracleId::new("test-grow")), bears), (7, 7));
    assert_eq!(pt(&respond(OracleId::new("test-shrink")), bears), (2, 2));
    let gone = respond(LIGHTNING_BOLT);
    assert!(gone.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(pt(&gone, bears), (5, 5));

    let sorin = bf(&s, P1, &SORIN_SOLEMN_VISITOR);
    let at_sorin = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Planeswalker(sorin),
            }],
        )
        .build(),
    );
    assert!(at_sorin.pending.is_none() && at_sorin.stack.is_empty());

    let real = build(mtg_engine::registry::card(&HARDY_OUTLANDER).unwrap());
    let giant = bf(&real, P0, &HILL_GIANT);
    let real = attack(&real, P0, &[giant], P1);
    assert!(real.pending.is_none() && real.stack.is_empty());
}

/// Master Chef: a commander creature enters with a counter from its own
/// ability, and one more for each other commander creature you control.
#[test]
fn master_chef_adds_counters() {
    let enters_with = |chef: CardDefinition, others: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, chef)
            .battlefield(P0, others)
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, GREEN, 2)
            .build();
        let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
        for card in others {
            assert_eq!(counters(&s, bf(&s, P0, card)), 0);
        }
        counters(&s, bf(&s, P0, &GRIZZLY_BEARS))
    };
    let chef = || with_commanders(&MASTER_CHEF);
    assert_eq!(enters_with(chef(), &[]), 1);
    assert_eq!(enters_with(chef(), &[LLANOWAR_ELVES]), 2);
    let real = mtg_engine::registry::card(&MASTER_CHEF).unwrap();
    assert_eq!(enters_with(real, &[LLANOWAR_ELVES]), 0);

    // Entering together, each has only its own (rule 614.12).
    let everyone = Effect::put_onto_battlefield(Objects::Matching(
        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
    ));
    let s = Scenario::new()
        .permanent(P0, chef())
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, sorcery("feast", vec![], everyone))
        .build();
    let s = play_test(&s, "feast");
    for card in [GRIZZLY_BEARS, HILL_GIANT] {
        assert_eq!(counters(&s, bf(&s, P0, &card)), 1);
    }
}

/// Raised by Giants: base 10/10 and Giant besides its other types; only the
/// creatures you own.
#[test]
fn raised_by_giants_makes_a_giant() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&RAISED_BY_GIANTS))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (11, 11));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Giant") && c.has_subtype("Bear"));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let given = give_away(&s, P0, bears);
    assert_eq!(pt(&given, bears), (11, 11), "whoever controls it");

    let s = Scenario::new()
        .battlefield(P0, &[RAISED_BY_GIANTS, GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Majestic Genesis: X is the greatest mana value of a commander on the
/// battlefield or in the command zone; any number of permanent cards, the
/// rest on the bottom.
#[test]
fn majestic_genesis_reveals_by_the_commanders_mana_value() {
    let genesis = with_commanders(&MAJESTIC_GENESIS);
    let build = |genesis: CardDefinition| {
        Scenario::new()
            .card_in_hand(P0, genesis)
            // Not on the battlefield: a Craw Wurm in hand and graveyard, the
            // opponent's.
            .hand(P0, &[CRAW_WURM])
            .graveyard(P0, &[CRAW_WURM])
            .battlefield(P0, &[HILL_GIANT, LLANOWAR_ELVES])
            .battlefield(P1, &[SHIVAN_DRAGON])
            .library(
                P0,
                &[SHOCK, GRIZZLY_BEARS, FOREST, ROD_OF_RUIN, SERRA_ANGEL],
            )
            .mana(P0, GREEN, 8)
            .build()
    };
    let s = play(&build(genesis), P0, &MAJESTIC_GENESIS, vec![]);
    let found = candidates(&s);
    assert_eq!(
        names(&s, &found),
        ["Forest", "Grizzly Bears", "Rod of Ruin"]
    );
    let done = choose(&s, P0, found[..2].to_vec());
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(!done.object(bf(&done, P0, &FOREST)).unwrap().tapped);
    let library = done.player(P0).library.clone();
    assert_eq!(library.len(), 3);
    assert_eq!(names(&done, &library[..1]), ["Serra Angel"]);
    assert!(choose(&s, P0, vec![]).player(P0).library.len() == 5);

    let real = build(mtg_engine::registry::card(&MAJESTIC_GENESIS).unwrap());
    let s = play(&real, P0, &MAJESTIC_GENESIS, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library, real.player(P0).library);
}

// ---------------------------------------------------------------------------
// Mana spent on Dragons

/// Jade Orb of Dragonkind: the Dragon enters with a counter for each mana
/// spent, with hexproof until your next turn; other spells get nothing.
#[test]
fn jade_orb_of_dragonkind_toughens_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_ORB_OF_DRAGONKIND, JADE_ORB_OF_DRAGONKIND])
        .hand(P0, &[LURKING_GREEN_DRAGON, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, GREEN, 2)
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let orbs = named(&s, "Jade Orb of Dragonkind");
    let mana = |s: &GameState, orbs: &[ObjectId]| {
        orbs.iter().fold(s.clone(), |s, orb| {
            activate(&s, P0, *orb, 0, vec![], Payment::default()).unwrap()
        })
    };
    let dragon = cast(
        &mana(&s, &orbs),
        P0,
        &LURKING_GREEN_DRAGON,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(dragon.stack.len(), 3, "one trigger for each mana");
    let s2 = resolve_stack(&dragon);
    let id = bf(&s2, P0, &LURKING_GREEN_DRAGON);
    assert_eq!(counters(&s2, id), 2);
    let shocks = |s: &GameState| {
        let s = advance_until(s, |s| s.priority == Some(P1));
        let mountain = bf(&s, P1, &MOUNTAIN);
        try_cast(&s, P1, &SHOCK, obj(id), Payment::tap(&[mountain])).is_ok()
    };
    assert!(!shocks(&s2));
    let theirs = advance_until(&s2, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!shocks(&theirs), "until your next turn");
    let mine = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(shocks(&mine));
    assert_eq!(counters(&mine, id), 2);

    let bears = cast(
        &mana(&s, &orbs[..1]),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(bears.stack.len(), 1);
}

/// Scaled Nurturer: 2 life when its mana is spent on a Dragon creature
/// spell.
#[test]
fn scaled_nurturer_gains_life_for_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALED_NURTURER])
        .hand(P0, &[SILVANUSS_INVOKER, GRIZZLY_BEARS])
        .mana(P0, GREEN, 2)
        .build();
    let nurturer = bf(&s, P0, &SCALED_NURTURER);
    let s = activate(&s, P0, nurturer, 0, vec![], Payment::default()).unwrap();
    let dragon = cast(&s, P0, &SILVANUSS_INVOKER, vec![], Payment::from_pool());
    assert_eq!(resolve_stack(&dragon).player(P0).life, 22);
    let mut only = s.clone();
    only.player_mut(P0).mana_pool.units.remove(0);
    let bears = cast(&only, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(resolve_stack(&bears).player(P0).life, 20);
}

// ---------------------------------------------------------------------------
// Dice

/// Ancient Bronze Dragon: the result in counters on each of up to two
/// targets, chosen after the roll.
#[test]
fn ancient_bronze_dragon_puts_the_result_in_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_BRONZE_DRAGON, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let (dragon, bears) = (
        bf(&s, P0, &ANCIENT_BRONZE_DRAGON),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = attack(&rigged(&s, &[13]), P0, &[dragon], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let both = vec![Target::Object(dragon), Target::Object(bears)];
    let two = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!((counters(&two, dragon), counters(&two, bears)), (13, 13));
    let one = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert_eq!((counters(&one, dragon), counters(&one, bears)), (0, 13));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!((counters(&none, dragon), counters(&none, bears)), (0, 0));
}

/// Druid of the Emerald Grove: both lands to hand, one onto the
/// battlefield, or both; a single land found goes onto the battlefield on a
/// middling roll.
#[test]
fn druid_of_the_emerald_grove_follows_its_table() {
    let s = Scenario::new()
        .hand(P0, &[DRUID_OF_THE_EMERALD_GROVE])
        .library(P0, &[FOREST, SHOCK, ISLAND, BOROS_GUILDGATE, PLAINS])
        .mana(P0, GREEN, 4)
        .build();
    let search = |roll: u64, n: usize| {
        let s = rigged(&s, &[roll]);
        let s = resolve_top(&play(&s, P0, &DRUID_OF_THE_EMERALD_GROVE, vec![]));
        let found = candidates(&s);
        assert_eq!(names(&s, &found), ["Forest", "Island", "Plains"]);
        choose(&s, P0, found[..n].to_vec())
    };
    let lands = |s: &GameState| {
        let ids: Vec<_> = s
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.characteristics(*id).unwrap().is_land())
            .collect();
        assert!(ids.iter().all(|id| s.object(*id).unwrap().tapped));
        (
            names(s, &ids),
            names(s, &s.player(P0).hand),
            s.player(P0).library.len(),
        )
    };
    let v = |n: &[&str]| n.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    for roll in [1, 9] {
        assert_eq!(
            lands(&search(roll, 2)),
            (v(&[]), v(&["Forest", "Island"]), 3)
        );
    }
    let mid = search(10, 2);
    assert_eq!(mid.player(P0).library.len(), 5, "a choice first");
    let forest = find_in_library(&mid, P0, &FOREST).unwrap();
    assert_eq!(
        lands(&choose(&mid, P0, vec![forest])),
        (v(&["Forest"]), v(&["Island"]), 3)
    );
    assert_eq!(lands(&search(19, 1)), (v(&["Forest"]), v(&[]), 4));
    assert_eq!(lands(&search(20, 2)), (v(&["Forest", "Island"]), v(&[]), 3));
    assert_eq!(lands(&search(20, 0)), (v(&[]), v(&[]), 5));
}

/// Journey to the Lost City: a land, a Wolf grown by the creature cards, or
/// every permanent card it ever exiled, and then it's sacrificed.
#[test]
fn journey_to_the_lost_city_follows_its_table() {
    let s = Scenario::new()
        .battlefield(P0, &[JOURNEY_TO_THE_LOST_CITY])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                SHOCK,
                HILL_GIANT,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let upkeep = |s: &GameState, roll: u64| {
        let s = advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        resolve_top(&rigged(&s, &[roll]))
    };
    let low = upkeep(&s, 9);
    let land = candidates(&low);
    assert_eq!(names(&low, &land), ["Forest"]);
    assert_eq!(exiled_owned_by(&choose(&low, P0, vec![]), P0).len(), 4);
    let low = choose(&low, P0, land);
    assert!(low.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(exiled_owned_by(&low, P0).len(), 3);

    let mid = upkeep(&s, 10);
    let wolf = named(&mid, "Wolf Token")[0];
    assert_eq!(pt(&mid, wolf), (4, 4), "two creature cards");
    assert_eq!(exiled_owned_by(&mid, P0).len(), 4);

    // The next upkeep's 20 brings back the first upkeep's cards too.
    let next = upkeep(&low, 20);
    assert!(next.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(next.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(named(&next, "Plains").len(), 4);
    assert_eq!(names(&next, &exiled_owned_by(&next, P0)), ["Shock"]);
    assert!(
        next.find_in_graveyard(P0, &JOURNEY_TO_THE_LOST_CITY)
            .is_some()
    );
}

/// Overwhelming Encounter: vigilance and trample whatever is rolled, then
/// +2/+2 until end of turn, two counters or four.
#[test]
fn overwhelming_encounter_follows_its_table() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMING_ENCOUNTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, GREEN, 5)
        .build();
    for (roll, size, n) in [(9, 4, 0), (10, 4, 2), (19, 4, 2), (20, 6, 4)] {
        let s = play(&rigged(&s, &[roll]), P0, &OVERWHELMING_ENCOUNTER, vec![]);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!((pt(&s, bears), counters(&s, bears)), ((size, size), n));
        assert!(s.has_keyword(bears, Keyword::Vigilance));
        assert!(s.has_keyword(bears, Keyword::Trample));
        assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    }
}

// ---------------------------------------------------------------------------
// Entering

/// Ambitious Dragonborn: the greatest power among your creatures and the
/// creature cards in your graveyard, itself not among them.
#[test]
fn ambitious_dragonborn_counts_both_places() {
    let enters = |field: &[OracleId], graveyard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[AMBITIOUS_DRAGONBORN])
            .battlefield(P0, field)
            .graveyard(P0, graveyard)
            .battlefield(P1, &[CRAW_WURM])
            .graveyard(P1, &[CRAW_WURM])
            .mana(P0, GREEN, 4)
            .build();
        let s = play(&s, P0, &AMBITIOUS_DRAGONBORN, vec![]);
        s.find_on_battlefield(P0, &AMBITIOUS_DRAGONBORN)
            .map(|id| counters(&s, id))
    };
    assert_eq!(enters(&[HILL_GIANT], &[GRIZZLY_BEARS]), Some(3));
    assert_eq!(enters(&[GRIZZLY_BEARS], &[SERRA_ANGEL, SHOCK]), Some(4));
    assert_eq!(enters(&[], &[SHOCK]), None, "a 0/0");
}

/// Avenging Hunter and Explore the Underdark take the initiative; the
/// sorcery finds basic lands and Gates.
#[test]
fn taking_the_initiative() {
    let s = Scenario::new()
        .hand(P0, &[AVENGING_HUNTER, EXPLORE_THE_UNDERDARK])
        .library(P0, &[FOREST, BOROS_GUILDGATE, SHOCK, STEAM_VENTS])
        .mana(P0, GREEN, 5)
        .build();
    let hunter = play(&s, P0, &AVENGING_HUNTER, vec![]);
    assert_eq!(hunter.initiative, None);
    assert_eq!(resolve_top(&hunter).initiative, Some(P0));

    let explore = play(&s, P0, &EXPLORE_THE_UNDERDARK, vec![]);
    assert_eq!(explore.initiative, None);
    let found = candidates(&explore);
    assert_eq!(names(&explore, &found), ["Boros Guildgate", "Forest"]);
    let s = choose(&explore, P0, found);
    assert_eq!(s.initiative, Some(P0));
    assert_eq!(s.stack.len(), 1, "venturing into Undercity");
    for land in [&FOREST, &BOROS_GUILDGATE] {
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);
    }
}

/// Undermountain Adventurer: {G}{G}, or six {G} once you've completed a
/// dungeon.
#[test]
fn undermountain_adventurer_taps_for_more_after_a_dungeon() {
    let mut s = Scenario::new()
        .battlefield(P0, &[UNDERMOUNTAIN_ADVENTURER])
        .build();
    let id = bf(&s, P0, &UNDERMOUNTAIN_ADVENTURER);
    let mana = |s: &GameState| {
        let i = s
            .characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let s = activate(s, P0, id, i, vec![], Payment::default()).unwrap();
        s.player(P0).mana_pool.get(GREEN)
    };
    assert_eq!(mana(&s), 2);
    s.player_mut(P1)
        .completed_dungeons
        .push(mtg_engine::mechanics::dungeon::UNDERCITY);
    assert_eq!(mana(&s), 2, "the opponent did");
    s.player_mut(P0)
        .completed_dungeons
        .push(mtg_engine::mechanics::dungeon::UNDERCITY);
    assert_eq!(mana(&s), 6);
}

/// Circle of the Land Druid: may mill four; a land card back when it dies.
#[test]
fn circle_of_the_land_druid_mills_and_returns_a_land() {
    let s = Scenario::new()
        .hand(P0, &[CIRCLE_OF_THE_LAND_DRUID, SHOCK])
        .library(P0, &[FOREST, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, GREEN, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let asked = resolve_top(&play(&s, P0, &CIRCLE_OF_THE_LAND_DRUID, vec![]));
    assert_eq!(option(&asked, P0, 0).player(P0).graveyard.len(), 0);
    let s = option(&asked, P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let druid = bf(&s, P0, &CIRCLE_OF_THE_LAND_DRUID);
    let s = play(&s, P0, &SHOCK, obj(druid));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, obj(forest)));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Cloakwood Swarmkeeper: one counter for tokens that enter together.
#[test]
fn cloakwood_swarmkeeper_gets_one_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOAKWOOD_SWARMKEEPER])
        .hand(P0, &[RAISE_THE_ALARM, LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 2)
        .mana(P0, GREEN, 1)
        .build();
    let keeper = bf(&s, P0, &CLOAKWOOD_SWARMKEEPER);
    let elves = resolve_stack(&play(&s, P0, &LLANOWAR_ELVES, vec![]));
    assert_eq!(counters(&elves, keeper), 0, "not a token");
    let s = resolve_stack(&play(&elves, P0, &RAISE_THE_ALARM, vec![]));
    assert_eq!(counters(&s, keeper), 1);
}

/// Undercellar Myconid: a Saproling as it enters and as it dies. Myconid
/// Spore Tender destroys up to one artifact or enchantment.
#[test]
fn the_myconids() {
    let s = Scenario::new()
        .hand(P0, &[UNDERCELLAR_MYCONID, SHOCK, MYCONID_SPORE_TENDER])
        .battlefield(P1, &[ROD_OF_RUIN, GRIZZLY_BEARS])
        .mana(P0, GREEN, 7)
        .mana(P0, ManaType::Red, 1)
        .build();
    let one = resolve_stack(&play(&s, P0, &UNDERCELLAR_MYCONID, vec![]));
    assert_eq!(named(&one, "Saproling Token").len(), 1);
    let id = bf(&one, P0, &UNDERCELLAR_MYCONID);
    let two = resolve_stack(&play(&one, P0, &SHOCK, obj(id)));
    assert_eq!(named(&two, "Saproling Token").len(), 2);

    let tender = play(&s, P0, &MYCONID_SPORE_TENDER, vec![]);
    let rod = bf(&s, P1, &ROD_OF_RUIN);
    let none = resolve_top(&choose_targets(&tender, P0, vec![]));
    assert!(none.object(rod).is_some());
    let gone = resolve_top(&choose_targets(&tender, P0, obj(rod)));
    assert!(gone.find_in_graveyard(P1, &ROD_OF_RUIN).is_some());
}

/// Sharpshooter Elf: its power counts your creatures, itself included, as
/// the ability resolves, or as it last existed.
#[test]
fn sharpshooter_elf_shoots_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[SHARPSHOOTER_ELF, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, GREEN, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &SHARPSHOOTER_ELF, vec![]);
    let elf = bf(&s, P0, &SHARPSHOOTER_ELF);
    assert_eq!(pt(&s, elf), (3, 2));
    let s = choose_targets(&s, P0, obj(angel));
    assert_eq!(resolve_top(&s).object(angel).unwrap().damage, 3);
    let killed = cast(&s, P0, &SHOCK, obj(elf), Payment::from_pool());
    let killed = resolve_top(&resolve_top(&killed));
    assert!(killed.object(elf).is_none());
    assert_eq!(killed.object(angel).unwrap().damage, 3);
}

/// Green Slime: counters an ability of an artifact and destroys it; an
/// ability of a creature isn't a target; an ability whose source is gone is
/// countered all the same.
#[test]
fn green_slime_eats_an_artifact_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[ROD_OF_RUIN, PRODIGAL_SORCERER])
        .hand(P0, &[GREEN_SLIME, SHATTER])
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, GREEN, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let (rod, tim) = (bf(&s, P1, &ROD_OF_RUIN), bf(&s, P1, &PRODIGAL_SORCERER));
    let pings = |s: &GameState, id| {
        let s = activate(s, P1, id, 0, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
        act(&s, GameAction::pass(P1))
    };
    let from = |s: &GameState| cast(s, P0, &GREEN_SLIME, vec![], Payment::from_pool());
    let by_rod = pings(&s, rod);
    let ability = by_rod.stack[0].ability_id.unwrap();
    let slimed = resolve_top(&from(&by_rod));
    let countered = resolve_top(&choose_targets(&slimed, P0, obj(ability)));
    assert!(countered.stack.is_empty());
    assert_eq!(countered.player(P0).life, 20);
    assert!(countered.find_in_graveyard(P1, &ROD_OF_RUIN).is_some());

    let shattered = cast(&by_rod, P0, &SHATTER, obj(rod), Payment::from_pool());
    let shattered = resolve_top(&shattered);
    let shattered = act(&shattered, GameAction::pass(P1));
    let slimed = resolve_top(&from(&shattered));
    let countered = resolve_top(&choose_targets(&slimed, P0, obj(ability)));
    assert_eq!(countered.player(P0).life, 20);

    let by_tim = resolve_stack(&from(&pings(&s, tim)));
    assert!(by_tim.pending.is_none());
    assert_eq!(by_tim.player(P0).life, 19);
}

// ---------------------------------------------------------------------------
// Attacking

/// Carefree Swinemaster: {1}{G} once for a tapped, attacking Boar.
#[test]
fn carefree_swinemaster_calls_a_boar() {
    let s = Scenario::new()
        .battlefield(P0, &[CAREFREE_SWINEMASTER, FOREST, FOREST, FOREST, FOREST])
        .build();
    let master = bf(&s, P0, &CAREFREE_SWINEMASTER);
    let forests = named(&s, "Forest");
    let asked = resolve_top(&attacks(&s, &[master]));
    let paid = pay(&asked, P0, Some(Payment::tap(&forests[..2])));
    let boar = named(&paid, "Boar Token");
    assert_eq!(boar.len(), 1);
    let boar = paid.object(boar[0]).unwrap();
    assert!(boar.tapped);
    assert_eq!(boar.attacking, Some(AttackTarget::Player(P1)));
    assert!(paid.pending.is_none() && paid.stack.is_empty());
    assert!(named(&pay(&asked, P0, None), "Boar Token").is_empty());
}

/// Durnan: a creature card from the top four, castable for as long as it's
/// exiled for {1} less, only at a creature's timing.
#[test]
fn durnan_finds_a_creature_with_undaunted() {
    let s = Scenario::new()
        .battlefield(P0, &[DURNAN_OF_THE_YAWNING_PORTAL, FOREST, FOREST, FOREST])
        .library(P0, &[FOREST, HILL_GIANT, CRAW_WURM, SHOCK, PLAINS])
        .unknown_library(P1, 3)
        .build();
    let durnan = bf(&s, P0, &DURNAN_OF_THE_YAWNING_PORTAL);
    let s = resolve_top(&attacks(&s, &[durnan]));
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Craw Wurm", "Hill Giant"]);
    let declined = keep_all_in_order(&choose(&s, P0, vec![]));
    assert!(exiled_owned_by(&declined, P0).is_empty());
    let wurm = found
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Craw Wurm")
        .unwrap();
    let s = keep_all_in_order(&choose(&s, P0, vec![wurm]));
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(names(&s, &s.player(P0).library[..1]), ["Plains"]);
    let wurm = exiled(&s, &CRAW_WURM);
    let with = |s: &GameState, n: u32| {
        let mut s = s.clone();
        s.player_mut(P0).mana_pool.units.clear();
        s.player_mut(P0).mana_pool.add(GREEN, n);
        cast_from(&s, P0, wurm, vec![], Payment::from_pool())
    };
    assert!(with(&s, 6).is_err(), "during combat");
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(with(&main, 4).is_err());
    let cast = with(&main, 5).unwrap();
    assert!(
        resolve_top(&cast)
            .find_on_battlefield(P0, &CRAW_WURM)
            .is_some()
    );
    // Still there two turns later.
    let later = advance_until(&main, |s| {
        s.turn.number > main.turn.number + 1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(later.turn.active_player, P0);
    assert!(with(&later, 5).is_ok());
}

/// Puts the cards left on the bottom in the order offered.
fn keep_all_in_order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        other => panic!("expected cards to order, got {other:?}"),
    }
}

/// Erinis: a land card from the graveyard, untapped.
#[test]
fn erinis_returns_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ERINIS_GLOOM_STALKER])
        .graveyard(P0, &[FOREST, SHOCK])
        .graveyard(P1, &[PLAINS])
        .build();
    let erinis = bf(&s, P0, &ERINIS_GLOOM_STALKER);
    let s = attacks(&s, &[erinis]);
    let theirs = s.find_in_graveyard(P1, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: obj(theirs)
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, obj(forest)));
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// Lurking Green Dragon attacks only while the defending player has a
/// creature with flying.
#[test]
fn lurking_green_dragon_wants_a_flyer() {
    let can = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LURKING_GREEN_DRAGON, AIR_ELEMENTAL])
            .battlefield(P1, theirs)
            .build();
        let dragon = bf(&s, P0, &LURKING_GREEN_DRAGON);
        try_declare_attack(&to_declare_attackers(&s), P0, &[dragon], P1).is_ok()
    };
    assert!(can(&[SERRA_ANGEL]));
    assert!(!can(&[GRIZZLY_BEARS]));
}

/// Owlbear Cub: only against a player with eight lands, counted as it
/// attacks; the creature enters tapped and attacking, even if the Cub is
/// gone.
#[test]
fn owlbear_cub_calls_its_mother() {
    let build = |lands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[OWLBEAR_CUB])
            .battlefield(P1, &vec![FOREST; lands])
            .battlefield(P1, &[SORIN_SOLEMN_VISITOR])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(
                P0,
                &[
                    SHOCK,
                    SHOCK,
                    CRAW_WURM,
                    SHOCK,
                    SHOCK,
                    SHOCK,
                    SHOCK,
                    HILL_GIANT,
                    SERRA_ANGEL,
                ],
            )
            .step(Step::DeclareAttackers)
            .build();
        let cub = bf(&s, P0, &OWLBEAR_CUB);
        (s, cub)
    };
    let (s, cub) = build(7);
    assert!(attack(&s, P0, &[cub], P1).stack.is_empty());
    let (s, cub) = build(8);
    let sorin = bf(&s, P1, &SORIN_SOLEMN_VISITOR);
    let at_sorin = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: cub,
            target: AttackTarget::Planeswalker(sorin),
        }],
    )
    .build();
    assert!(act(&s, at_sorin).stack.is_empty());
    let mut s = attack(&s, P0, &[cub], P1);
    assert_eq!(s.stack.len(), 1);
    let gone = cast(&s, P0, &LIGHTNING_BOLT, obj(cub), Payment::from_pool());
    let gone = resolve_top(&resolve_top(&gone));
    assert!(gone.find_on_battlefield(P0, &OWLBEAR_CUB).is_none());
    let gone = choose(&gone, P0, candidates(&gone)[..1].to_vec());
    let wurm = gone.object(bf(&gone, P0, &CRAW_WURM)).unwrap();
    assert_eq!(wurm.attacking, Some(AttackTarget::Player(P1)));
    // A land gone before it resolves changes nothing.
    let forest = bf(&s, P1, &FOREST);
    s.battlefield.retain(|id| *id != forest);
    let s = resolve_top(&s);
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Craw Wurm", "Hill Giant"]);
    assert_eq!(choose(&s, P0, vec![]).player(P0).library.len(), 9);
    let s = choose(&s, P0, found[..1].to_vec());
    let wurm = s.object(bf(&s, P0, &CRAW_WURM)).unwrap();
    assert!(wurm.tapped);
    assert_eq!(wurm.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(names(&s, &s.player(P0).library[..1]), ["Serra Angel"]);
}

/// Skanos: the greatest power among your other Dragons and the Dragon cards
/// in your graveyard; 0 without any.
#[test]
fn skanos_borrows_a_dragons_power() {
    let attacks_as = |field: &[OracleId], graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SKANOS_DRAGONHEART, CRAW_WURM])
            .battlefield(P0, field)
            .graveyard(P0, graveyard)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .build();
        let skanos = bf(&s, P0, &SKANOS_DRAGONHEART);
        pt(&resolve_top(&attacks(&s, &[skanos])), skanos)
    };
    assert_eq!(attacks_as(&[], &[CRAW_WURM]), (4, 4));
    assert_eq!(attacks_as(&[DRAGON_WHELP], &[]), (6, 5 + 1));
    assert_eq!(attacks_as(&[DRAGON_WHELP], &[SHIVAN_DRAGON]), (9, 9));
}

/// Dread Linnorm and Saddle of the Cavalier: blockers need power 4. Scale
/// Deflection: counters, an untap and hexproof.
#[test]
fn power_three_or_less_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_LINNORM_SCALE_DEFLECTION])
        .battlefield(P0, &[GRIZZLY_BEARS, SADDLE_OF_THE_CAVALIER])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (linnorm, bears) = (
        bf(&s, P0, &DREAD_LINNORM_SCALE_DEFLECTION),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let s =
        resolve_top(&use_ability(&s, P0, &SADDLE_OF_THE_CAVALIER, "Equip", obj(bears)).unwrap());
    assert_eq!(pt(&s, bears), (5, 5));
    let s = to_declare_blockers(&attacks(&s, &[linnorm, bears]));
    for attacker in [linnorm, bears] {
        assert!(try_declare_blocks(&s, P1, &[(giant, attacker)]).is_err());
        assert!(try_declare_blocks(&s, P1, &[(angel, attacker)]).is_ok());
    }

    let s = Scenario::new()
        .hand(P0, &[DREAD_LINNORM_SCALE_DEFLECTION])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, GREEN, 4)
        .build();
    let card = s.find_in_hand(P0, &DREAD_LINNORM_SCALE_DEFLECTION).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_adventure(&s, P0, card, obj(bears), Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bears), 2);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(!s.has_keyword(
        exiled(&s, &DREAD_LINNORM_SCALE_DEFLECTION),
        Keyword::Hexproof
    ));
}

// ---------------------------------------------------------------------------
// Other spells and permanents

/// Barroom Brawl: the opponent may copy it, choosing new targets from their
/// side; their copy offers the caster the same.
#[test]
fn barroom_brawl_goes_around() {
    let s = Scenario::new()
        .hand(P0, &[BARROOM_BRAWL])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, GREEN, 2)
        .build();
    let (angel, bears) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P0, &GRIZZLY_BEARS));
    let (giant, wurm) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &CRAW_WURM));
    let both = |a, b| vec![Target::Object(a), Target::Object(b)];
    assert!(
        try_cast(
            &s,
            P0,
            &BARROOM_BRAWL,
            both(giant, angel),
            Payment::from_pool()
        )
        .is_err()
    );
    let asked = play(&s, P0, &BARROOM_BRAWL, both(angel, giant));
    assert_eq!(asked.object(angel).unwrap().damage, 3);
    let declined = option(&asked, P1, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert!(declined.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // The copy: the Wurm fights the Bears.
    let copied = option(&asked, P1, 1);
    let copied = choose_targets(&copied, P1, both(wurm, bears));
    let again = resolve_top(&copied);
    assert_eq!(again.object(wurm).unwrap().damage, 2);
    let done = option(&again, P0, 0);
    assert!(done.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(done.stack.is_empty() && done.pending.is_none());
}

/// Barroom Brawl with one target gone: nobody fights, and the opponent may
/// still copy it.
#[test]
fn barroom_brawl_with_one_target_gone() {
    let s = Scenario::new()
        .hand(P0, &[BARROOM_BRAWL, SHOCK])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, GREEN, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = cast(
        &s,
        P0,
        &BARROOM_BRAWL,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::tap(&[]),
    );
    let s = play(&s, P0, &SHOCK, obj(bears));
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
}

/// Colossal Badger's Dig Deep: a counter for each creature card milled, then
/// the Badger is cast from exile.
#[test]
fn colossal_badger_digs_deep() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSAL_BADGER_DIG_DEEP])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, SHOCK, SERRA_ANGEL])
        .mana(P0, GREEN, 8)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let card = s.find_in_hand(P0, &COLOSSAL_BADGER_DIG_DEEP).unwrap();
    let s = cast_adventure(&s, P0, card, obj(elves), Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, elves), 2);
    let badger = exiled(&s, &COLOSSAL_BADGER_DIG_DEEP);
    let s = cast_from(&s, P0, badger, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_stack(&s).player(P0).life, 23);
}

/// Draconic Muralists: may search for a Dragon card as it dies.
#[test]
fn draconic_muralists_find_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACONIC_MURALISTS])
        .hand(P0, &[MURDER])
        .library(P0, &[GRIZZLY_BEARS, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 3)
        .build();
    let id = bf(&s, P0, &DRACONIC_MURALISTS);
    let s = resolve_top(&play(&s, P0, &MURDER, obj(id)));
    assert!(option(&s, P0, 0).player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Shivan Dragon"]);
    let s = choose(&s, P0, found);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
}

/// Druidic Ritual: may mill three, all or nothing; then up to one creature
/// card and up to one land card.
#[test]
fn druidic_ritual_returns_a_creature_and_a_land() {
    let build = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[DRUIDIC_RITUAL])
            .graveyard(P0, &[HILL_GIANT])
            .library(P0, library)
            .mana(P0, GREEN, 3)
            .build();
        play(&s, P0, &DRUIDIC_RITUAL, vec![])
    };
    let asked = build(&[FOREST, GRIZZLY_BEARS, SHOCK]);
    let s = option(&asked, P0, 1);
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Forest", "Grizzly Bears", "Hill Giant"]);
    let of = |n: &[&str]| -> Vec<ObjectId> {
        found
            .iter()
            .copied()
            .filter(|id| n.contains(&s.object(*id).unwrap().card.name.as_str()))
            .collect()
    };
    let tries = |n: &[&str]| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: of(n),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(tries(&["Grizzly Bears", "Hill Giant"]).is_err());
    let got = tries(&["Forest", "Hill Giant"]).unwrap();
    assert_eq!(names(&got, &got.player(P0).hand), ["Forest", "Hill Giant"]);
    assert!(tries(&[]).unwrap().player(P0).hand.is_empty());
    assert_eq!(
        names(&option(&asked, P0, 0), &candidates(&option(&asked, P0, 0))),
        ["Hill Giant"]
    );
    // Two cards in the library: they can't be milled.
    let short = build(&[FOREST, GRIZZLY_BEARS]);
    assert_eq!(names(&short, &candidates(&short)), ["Hill Giant"]);
}

/// Earthquake Dragon: cheaper by the mana value of your Dragons, never less
/// than {G}; back from the graveyard for {2}{G} and a land.
#[test]
fn earthquake_dragon_costs_less_and_returns() {
    let spends = |dragons: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, dragons)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .hand(P0, &[EARTHQUAKE_DRAGON])
            .mana(P0, GREEN, 15)
            .build();
        let s = cast(&s, P0, &EARTHQUAKE_DRAGON, vec![], Payment::from_pool());
        15 - s.player(P0).mana_pool.total()
    };
    assert_eq!(spends(&[CRAW_WURM]), 15);
    assert_eq!(spends(&[SHIVAN_DRAGON, DRAGON_WHELP]), 15 - 10);
    assert_eq!(spends(&[SHIVAN_DRAGON, SHIVAN_DRAGON, SHIVAN_DRAGON]), 1);

    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .graveyard(P0, &[EARTHQUAKE_DRAGON])
        .mana(P0, GREEN, 3)
        .build();
    let id = s.find_in_graveyard(P0, &EARTHQUAKE_DRAGON).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let pays = |card: &OracleId| activate(&s, P0, id, i, vec![], sacrificing(bf(&s, P0, card)));
    assert!(pays(&GRIZZLY_BEARS).is_err());
    let s = resolve_top(&pays(&FOREST).unwrap());
    assert!(s.find_in_hand(P0, &EARTHQUAKE_DRAGON).is_some());
}

/// Emerald Dragon's Dissonant Wave: abilities of noncreature sources only;
/// the source stays.
#[test]
fn dissonant_wave_counters_a_noncreature_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[ROD_OF_RUIN, PRODIGAL_SORCERER])
        .hand(P0, &[EMERALD_DRAGON_DISSONANT_WAVE])
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, GREEN, 3)
        .build();
    let card = s.find_in_hand(P0, &EMERALD_DRAGON_DISSONANT_WAVE).unwrap();
    let answers = |source| {
        let s = activate(
            &s,
            P1,
            source,
            0,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = act(&s, GameAction::pass(P1));
        let ability = s.stack[0].ability_id.unwrap();
        cast_adventure(&s, P0, card, obj(ability), Payment::from_pool())
    };
    assert!(answers(bf(&s, P1, &PRODIGAL_SORCERER)).is_err());
    let done = resolve_stack(&answers(bf(&s, P1, &ROD_OF_RUIN)).unwrap());
    assert_eq!(done.player(P0).life, 20);
    assert!(done.find_on_battlefield(P1, &ROD_OF_RUIN).is_some());
    exiled(&done, &EMERALD_DRAGON_DISSONANT_WAVE);
}

/// Giant Ankheg: your other creatures have trample and ward {2}.
#[test]
fn giant_ankheg_wards_the_team() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIANT_ANKHEG, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Trample));
    let s = cast(&s, P1, &SHOCK, obj(bears), Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "one ward ability");
    let s = resolve_top(&s);
    let saved = pay(&s, P1, None);
    assert!(resolve_stack(&saved).object(bears).is_some());
    let killed = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(killed.object(bears).is_none());
}

/// Halsin: a Treasure becomes a green 4/4 Bear creature besides being an
/// artifact Treasure, until end of turn. Jaheira: it taps for {G}, and a
/// creature token just made doesn't.
#[test]
fn halsin_and_jaheira_use_tokens() {
    let make = |mut card: CardDefinition, name: &str| {
        card.is_token = true;
        sorcery(name, vec![], Effect::create_tokens(card, 1))
    };
    let soldier = CardDefinition::creature(
        OracleId::new("test-soldier"),
        "Soldier Token",
        "",
        &["Soldier"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HALSIN_EMERALD_ARCHDRUID, JAHEIRA_FRIEND_OF_THE_FOREST],
        )
        .battlefield(P0, &[ROD_OF_RUIN])
        .card_in_hand(P0, make(treasure(), "treasure"))
        .card_in_hand(P0, make(soldier, "soldier"))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = play_test(&play_test(&s, "treasure"), "soldier");
    let (gem, soldier) = (
        named(&s, "Treasure Token")[0],
        named(&s, "Soldier Token")[0],
    );
    let taps = |id| {
        let granted = s.abilities_of(id).len() - 1;
        activate(&s, P0, id, granted, vec![], Payment::default())
    };
    assert_eq!(taps(gem).unwrap().player(P0).mana_pool.get(GREEN), 1);
    assert!(taps(soldier).is_err(), "summoning sick");
    let rod = bf(&s, P0, &ROD_OF_RUIN);
    let bear = |id| use_ability(&s, P0, &HALSIN_EMERALD_ARCHDRUID, "Bear", obj(id));
    assert!(bear(rod).is_err(), "not a token");
    let s = resolve_top(&bear(gem).unwrap());
    let c = s.characteristics(gem).unwrap();
    assert_eq!(pt(&s, gem), (4, 4));
    assert!(c.has_subtype("Bear") && c.has_subtype("Treasure"));
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
    assert_eq!(c.colors, vec![Color::Green]);
    let s = next_turn(&s);
    assert!(!s.is_creature(gem));
}

/// Jaheira's Respite: a land for each creature attacking you, and no combat
/// damage this turn.
#[test]
fn jaheiras_respite_answers_an_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM])
        .battlefield(P0, &[SORIN_SOLEMN_VISITOR])
        .battlefield(P0, &vec![FOREST; 5])
        .hand(P0, &[JAHEIRAS_RESPITE])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .step(Step::DeclareAttackers)
        .build();
    let sorin = bf(&s, P0, &SORIN_SOLEMN_VISITOR);
    let lands = named(&s, "Forest");
    let at = |card, target| AttackDeclaration {
        attacker: bf(&s, P1, card),
        target,
    };
    let you = AttackTarget::Player(P0);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![
                at(&GRIZZLY_BEARS, you),
                at(&HILL_GIANT, you),
                at(&CRAW_WURM, AttackTarget::Planeswalker(sorin)),
            ],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &JAHEIRAS_RESPITE, vec![], Payment::tap(&lands));
    let s = resolve_top(&s);
    let found = candidates(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: found[..3].to_vec()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, found[..2].to_vec());
    assert_eq!(named(&s, "Plains").len(), 2);
    let loyalty = |s: &GameState| s.object(sorin).unwrap().counter(&CounterKind::Loyalty);
    let before = loyalty(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(loyalty(&s), before);
}

/// Monster Manual: a creature card from hand; Zoological Study returns one
/// milled this way, not another.
#[test]
fn monster_manual_and_its_study() {
    let s = Scenario::new()
        .battlefield(P0, &[MONSTER_MANUAL_ZOOLOGICAL_STUDY])
        .hand(P0, &[CRAW_WURM, SHOCK])
        .mana(P0, GREEN, 2)
        .build();
    let s = resolve_top(
        &use_ability(&s, P0, &MONSTER_MANUAL_ZOOLOGICAL_STUDY, "{1}{G}", vec![]).unwrap(),
    );
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Craw Wurm"]);
    assert_eq!(choose(&s, P0, vec![]).player(P0).hand.len(), 2);
    let s = choose(&s, P0, found);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());

    let s = Scenario::new()
        .hand(P0, &[MONSTER_MANUAL_ZOOLOGICAL_STUDY])
        .graveyard(P0, &[SERRA_ANGEL])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK, SHOCK, SHOCK])
        .mana(P0, GREEN, 3)
        .build();
    let card = s
        .find_in_hand(P0, &MONSTER_MANUAL_ZOOLOGICAL_STUDY)
        .unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let found = candidates(&s);
    assert_eq!(names(&s, &found), ["Grizzly Bears", "Hill Giant"]);
    let s = choose(&s, P0, found[..1].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Owlbear Shepherd: total power 8, both as the end step begins and as the
/// ability resolves.
#[test]
fn owlbear_shepherd_counts_total_power() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[OWLBEAR_SHEPHERD, MOUNTAIN])
            .battlefield(P0, others)
            .battlefield(P1, &[CRAW_WURM])
            .hand(P0, &[SHOCK])
            .library(P0, &[FOREST])
            .build();
        to_end_step(&s)
    };
    // 1 + 6 = 7, 1 + 6 + 1 = 8.
    assert!(build(&[CRAW_WURM]).stack.is_empty());
    let s = build(&[CRAW_WURM, LLANOWAR_ELVES]);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 2);
    let (elves, mountain) = (bf(&s, P0, &LLANOWAR_ELVES), bf(&s, P0, &MOUNTAIN));
    let s = cast(&s, P0, &SHOCK, obj(elves), Payment::tap(&[mountain]));
    assert!(resolve_stack(&s).player(P0).hand.is_empty());
}

/// Silvanus's Invoker: the land untaps and is an 8/8 with trample and haste
/// until end of turn, still a land.
#[test]
fn silvanuss_invoker_wakes_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVANUSS_INVOKER])
        .battlefield_tapped(P0, &[FOREST])
        .mana(P0, GREEN, 8)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = use_ability(&s, P0, &SILVANUSS_INVOKER, "Conjure", obj(forest)).unwrap();
    let s = resolve_top(&s);
    let land = s.object(forest).unwrap();
    assert!(!land.tapped && s.characteristics(forest).unwrap().is_land() && s.is_creature(forest));
    assert_eq!(pt(&s, forest), (8, 8));
    assert!(s.has_keyword(forest, Keyword::Trample) && s.has_keyword(forest, Keyword::Haste));
    assert!(!next_turn(&s).is_creature(forest));
}

/// Split the Spoils: you separate, the opponent chooses, a pile may be
/// empty; only permanent cards.
#[test]
fn split_the_spoils_makes_two_piles() {
    let s = Scenario::new()
        .hand(P0, &[SPLIT_THE_SPOILS])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, GREEN, 3)
        .build();
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &SPLIT_THE_SPOILS,
            vec![card(&SHOCK)],
            Payment::from_pool()
        )
        .is_err()
    );
    let targets = vec![card(&FOREST), card(&GRIZZLY_BEARS), card(&HILL_GIANT)];
    let s = play(&s, P0, &SPLIT_THE_SPOILS, targets);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::SeparatePiles { cards, .. },
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    let split = choose(&s, P0, cards[..1].to_vec());
    let hands: Vec<_> = (0..2)
        .map(|pile| {
            let s = option(&split, P1, pile);
            assert!(exiled_owned_by(&s, P0).is_empty());
            (s.player(P0).hand.len(), s.player(P0).graveyard.len())
        })
        .collect();
    // Shock and the spell are in the graveyard too.
    assert!(
        hands.contains(&(1, 4)) && hands.contains(&(2, 3)),
        "{hands:?}"
    );
    let uneven = choose(&s, P0, vec![]);
    let hands: Vec<_> = (0..2)
        .map(|pile| option(&uneven, P1, pile).player(P0).hand.len())
        .collect();
    assert!(hands.contains(&0) && hands.contains(&3));
}

/// Retrieve Prey: the card may be cast until the end of your next turn.
/// Tlincalli Hunter: {0} for one creature spell from exile each turn, not
/// for an Adventure's instant or sorcery.
#[test]
fn tlincalli_hunter_casts_from_exile_for_nothing() {
    let zero = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    };
    let s = Scenario::new()
        .battlefield(P0, &[TLINCALLI_HUNTER_RETRIEVE_PREY])
        .hand(
            P0,
            &[
                TLINCALLI_HUNTER_RETRIEVE_PREY,
                TLINCALLI_HUNTER_RETRIEVE_PREY,
                GRIZZLY_BEARS,
            ],
        )
        .graveyard(P0, &[CRAW_WURM, COLOSSAL_BADGER_DIG_DEEP])
        .library(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS],
        )
        .mana(P0, GREEN, 4)
        .unknown_library(P1, 3)
        .build();
    let hunter = bf(&s, P0, &TLINCALLI_HUNTER_RETRIEVE_PREY);
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], zero()).is_err(),
        "from hand"
    );
    let retrieve = |s: &GameState, card: &OracleId| {
        let hunter = s.find_in_hand(P0, &TLINCALLI_HUNTER_RETRIEVE_PREY).unwrap();
        let prey = s.find_in_graveyard(P0, card).unwrap();
        let s = cast_adventure(s, P0, hunter, obj(prey), Payment::from_pool()).unwrap();
        resolve_top(&s)
    };
    let s = retrieve(&retrieve(&s, &CRAW_WURM), &COLOSSAL_BADGER_DIG_DEEP);
    let (wurm, badger) = (
        exiled(&s, &CRAW_WURM),
        exiled(&s, &COLOSSAL_BADGER_DIG_DEEP),
    );
    // Dig Deep is a sorcery spell: {1}{G}, not {0}.
    let dig = |payment| cast_adventure(&s, P0, badger, obj(hunter), payment);
    assert!(dig(zero()).is_err());
    let mut rich = s.clone();
    rich.player_mut(P0).mana_pool.add(GREEN, 2);
    assert!(cast_adventure(&rich, P0, badger, obj(hunter), Payment::from_pool()).is_ok());

    let one = cast_from(&s, P0, badger, vec![], zero()).unwrap();
    let one = resolve_stack(&one);
    assert!(
        cast_from(&one, P0, wurm, vec![], zero()).is_err(),
        "once each turn"
    );
    let next = advance_until(&one, |s| {
        s.turn.active_player == P0
            && s.turn.number > one.turn.number
            && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&next, P0, wurm, vec![], zero()).is_ok());
    let later = advance_until(&next, |s| {
        s.turn.active_player == P0
            && s.turn.number > next.turn.number
            && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&later, P0, wurm, vec![], zero()).is_err());
}

/// Venture Forth: the first land card onto the battlefield, the rest on the
/// bottom, and it's suspended again.
#[test]
fn venture_forth_finds_a_land_and_suspends_itself() {
    let s = Scenario::new()
        .hand(P0, &[VENTURE_FORTH])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, FOREST, SERRA_ANGEL])
        .mana(P0, GREEN, 4)
        .build();
    let done = play(&s, P0, &VENTURE_FORTH, vec![]);
    assert!(!done.object(bf(&done, P0, &FOREST)).unwrap().tapped);
    let library = done.player(P0).library.clone();
    assert_eq!(names(&done, &library[..1]), ["Serra Angel"]);
    assert_eq!(names(&done, &library[1..]), ["Grizzly Bears", "Shock"]);
    let card = exiled(&done, &VENTURE_FORTH);
    assert_eq!(exiled_owned_by(&done, P0), [card]);
    let time = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::time());
    assert_eq!(time(&done, card), 3);

    let card = s.find_in_hand(P0, &VENTURE_FORTH).unwrap();
    let s = act(&s, GameAction::suspend(P0, card).build());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(time(&s, exiled(&s, &VENTURE_FORTH)), 3);
}

/// Wilson can't be countered, and has ward.
#[test]
fn wilson_resolves() {
    let s = Scenario::new()
        .hand(P0, &[WILSON_REFINED_GRIZZLY])
        .hand(P1, &[CANCEL])
        .mana(P0, GREEN, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &WILSON_REFINED_GRIZZLY,
        vec![],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let spell = s.stack[0].source_object();
    let s = cast(&s, P1, &CANCEL, obj(spell), Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &WILSON_REFINED_GRIZZLY).is_some());
}

/// You Look Upon the Tarrasque, Run and Hide: no combat damage to you and
/// your creatures, but the opponent's creatures and planeswalkers are hurt.
#[test]
fn tarrasque_run_and_hide() {
    let s = Scenario::new()
        .hand(P0, &[YOU_LOOK_UPON_THE_TARRASQUE, SHOCK])
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(
            P0,
            &[LLANOWAR_ELVES, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .step(Step::DeclareAttackers)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let forests = named(&s, "Forest");
    let card = s.find_in_hand(P0, &YOU_LOOK_UPON_THE_TARRASQUE).unwrap();
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .mode(Some(0))
            .payment(Payment::tap(&forests))
            .build(),
    );
    let s = to_declare_blockers(&resolve_top(&s));
    let s = block(&s, P0, elves, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.object(elves).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// You Look Upon the Tarrasque, Gather Your Courage: every creature the
/// opponents control that can block it must, one that enters later too; on
/// an opponent's creature it asks nothing of yours.
#[test]
fn tarrasque_gather_your_courage() {
    let s = Scenario::new()
        .hand(P0, &[YOU_LOOK_UPON_THE_TARRASQUE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES, CRAW_WURM])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, GREEN, 5)
        .build();
    let gather = |s: &GameState, player, on, payment| {
        let card = s
            .find_in_hand(player, &YOU_LOOK_UPON_THE_TARRASQUE)
            .unwrap();
        resolve_top(&act(
            s,
            GameAction::cast(player, card)
                .mode(Some(1))
                .targets(obj(on))
                .payment(payment)
                .build(),
        ))
    };
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let (elves, wurm) = (bf(&s, P1, &LLANOWAR_ELVES), bf(&s, P1, &CRAW_WURM));
    let s = gather(&s, P0, bears, Payment::from_pool());
    assert_eq!(pt(&s, bears), (7, 7));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = to_declare_blockers(&attacks(&s, &[bears, giant]));
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears), (elves, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears), (elves, bears)]).is_ok());

    // P0 casts it on P1's attacker: P0's creatures needn't block.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[YOU_LOOK_UPON_THE_TARRASQUE])
        .battlefield(P0, &[HILL_GIANT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let forests = named(&s, "Forest");
    let s = attack(&s, P1, &[theirs], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = gather(&s, P0, theirs, Payment::tap(&forests));
    assert_eq!(pt(&s, theirs), (7, 7));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[]).is_ok());
}

/// Ettercap's Web Shot: a creature with flying only.
#[test]
fn web_shot_needs_a_flyer() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[ETTERCAP_WEB_SHOT])
        .mana(P0, GREEN, 3)
        .build();
    let ettercap = s.find_in_hand(P0, &ETTERCAP_WEB_SHOT).unwrap();
    let shoot = |card: &OracleId| {
        let target = obj(bf(&s, P1, card));
        cast_adventure(&s, P0, ettercap, target, Payment::from_pool())
    };
    assert!(shoot(&HILL_GIANT).is_err());
    let s = resolve_top(&shoot(&SERRA_ANGEL).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    exiled(&s, &ETTERCAP_WEB_SHOT);
}
