//! Behaviour tests for the multicolored Secrets of Strixhaven Commander
//! (SOC) cards: each test casts, activates, triggers or attacks with the
//! card and checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    // Rule 111.4: a token given no name is called its subtypes and "Token".
    let token = format!("{name} Token");
    s.permanents()
        .filter(|o| {
            o.controller == p && o.card.is_token && (o.card.name == name || o.card.name == token)
        })
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn blaze(s: &GameState, x: u32) -> GameState {
    cast_x(
        s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        x,
        Payment::from_pool(),
    )
}

fn try_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(name),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

fn creature_token(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition {
        is_token: true,
        ..creature(name, power, toughness)
    }
}

/// `attackers` (P0's) attack P1 unblocked, to the combat damage step's
/// priority, its triggers on the stack.
fn hit(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&at_declare_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

#[test]
fn defacing_duskmage() {
    let card = &DEFACING_DUSKMAGE_VANDALS_EDIT;
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[DEFACING_DUSKMAGE_VANDALS_EDIT])
        .hand(P0, &[SIGN_IN_BLOOD, SIGN_IN_BLOOD])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Black, 4)
        .build();
    let dog = bf(&s, P0, card);
    let sign = |s: &GameState, p| {
        resolve_stack(&cast(
            s,
            P0,
            &SIGN_IN_BLOOD,
            vec![Target::Player(p)],
            Payment::from_pool(),
        ))
    };
    // Your own cards don't count.
    let s = sign(&s, P0);
    assert!(!is_prepared(&s, dog));
    let s = sign(&s, P1);
    assert!(is_prepared(&s, dog));

    // Vandal's Edit: you draw two, each player loses 2.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .add_to(&s);
    let before = s.clone();
    let s = resolve_stack(&cast_prepared(&s, P0, dog, vec![], Payment::from_pool()).unwrap());
    assert!(!is_prepared(&s, dog));
    for p in [P0, P1] {
        assert_eq!(s.player(p).life, before.player(p).life - 2);
    }
    assert_eq!(s.player(P0).hand.len(), before.player(P0).hand.len() + 2);
    assert_eq!(s.player(P1).hand.len(), before.player(P1).hand.len());
}

#[test]
fn defacing_duskmage_after_the_first_card() {
    // It wasn't there when the first card was drawn.
    let s = Scenario::new()
        .turn(2)
        .hand(P0, &[DEFACING_DUSKMAGE_VANDALS_EDIT])
        .hand(P1, &[OPT, OPT])
        .unknown_library(P1, 9)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let opt = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
        keep_all(&resolve_top(&s))
    };
    let s = opt(&s);
    let s = play(&s, P0, &DEFACING_DUSKMAGE_VANDALS_EDIT, vec![]);
    let s = opt(&s);
    let s = resolve_stack(&s);
    let dog = bf(&s, P0, &DEFACING_DUSKMAGE_VANDALS_EDIT);
    assert!(is_prepared(&s, dog));
}

#[test]
fn dina_essence_brewer() {
    let s = Scenario::new()
        .battlefield(P0, &[DINA_ESSENCE_BREWER, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 9)
        .hand(P0, &[VILLAGE_RITES])
        .build();
    let dina = bf(&s, P0, &DINA_ESSENCE_BREWER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let i = ability_index(&s, dina, "Sacrifice another creature");
    let brew = |target: ObjectId, victim: ObjectId| {
        activate(
            &s,
            P0,
            dina,
            i,
            vec![Target::Object(target)],
            sacrificing(victim),
        )
    };
    assert!(brew(lions, dina).is_err(), "another creature");
    // The Bear's power, 3, as it last existed.
    let s1 = brew(lions, bear).unwrap();
    assert_eq!(s1.stack.len(), 2);
    let s1 = resolve_top(&s1);
    assert_eq!(s1.player(P0).hand.len(), 2, "Village Rites and a card");
    let s1 = resolve_top(&s1);
    assert_eq!(s1.player(P0).life, 23);
    assert_eq!(plus_counters(&s1, lions), 3);
    // The draw only once each turn.
    let s1 = cast(&s1, P0, &VILLAGE_RITES, vec![], sacrificing(lions));
    assert_eq!(s1.stack.len(), 1);

    // The target sacrificed for the cost: nothing happens.
    let s2 = resolve_stack(&brew(bear, bear).unwrap());
    assert_eq!(s2.player(P0).life, 20);
    // Dina may sacrifice for the target Dina.
    let s3 = resolve_stack(&brew(dina, lions).unwrap());
    assert_eq!(plus_counters(&s3, dina), 2);

    // A negative power counts as 0.
    let s = Scenario::new()
        .battlefield(P0, &[DINA_ESSENCE_BREWER])
        .permanent(P0, creature("Minus", -2, 3))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let dina = bf(&s, P0, &DINA_ESSENCE_BREWER);
    let minus = s.find_on_battlefield_named(P0, "Minus").unwrap();
    let s = activate(
        &s,
        P0,
        dina,
        i,
        vec![Target::Object(dina)],
        sacrificing(minus),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(pt(&s, dina), (2, 3));
}

#[test]
fn eccentric_pestfinder() {
    let card = &ECCENTRIC_PESTFINDER_TURN_STONES;
    let build = |active, gain: bool| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[ECCENTRIC_PESTFINDER_TURN_STONES])
            .hand(P0, &[SWORDS_TO_PLOWSHARES])
            .battlefield(P0, &[PLAINS, SAVANNAH_LIONS])
            .build();
        let s = if gain {
            let s = if active == P1 {
                act(&s, GameAction::pass(P1))
            } else {
                s
            };
            let lions = Target::Object(bf(&s, P0, &SAVANNAH_LIONS));
            let plains = bf(&s, P0, &PLAINS);
            resolve_top(&cast(
                &s,
                P0,
                &SWORDS_TO_PLOWSHARES,
                vec![lions],
                Payment::tap(&[plains]),
            ))
        } else {
            s
        };
        let s = through_end_step(&s);
        is_prepared(&s, bf(&s, P0, card))
    };
    assert!(build(P0, true));
    assert!(build(P1, true), "each end step");
    assert!(!build(P0, false));

    // Turn Stones: one Pest for the one opponent.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .prepared(P0, card)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let troll = bf(&s, P0, card);
    let s = resolve_top(&cast_prepared(&s, P0, troll, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Pest").len(), 1);
}

#[test]
fn excava_the_risen_past() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVA_THE_RISEN_PAST])
        .graveyard(
            P0,
            &[
                SMUGGLERS_COPTER,
                GLORIOUS_ANTHEM,
                BEAR_CUB,
                PACIFISM,
                ROD_OF_RUIN,
                SHOCK,
                FOREST,
            ],
        )
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let excava = bf(&s, P0, &EXCAVA_THE_RISEN_PAST);
    let s = attack(&s, P0, &[excava], P1);
    let card = |p, c: &OracleId| Target::Object(s.find_in_graveyard(p, c).unwrap());
    // Not an Aura, nor mana value 4, an instant, a land, or an opponent's.
    for c in [PACIFISM, ROD_OF_RUIN, SHOCK, FOREST] {
        assert!(try_targets(&s, vec![card(P0, &c)]).is_err(), "{c}");
    }
    assert!(try_targets(&s, vec![card(P1, &SAVANNAH_LIONS)]).is_err());
    // "Up to one".
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.pending.is_none());

    // A creature card: base 1/1, its other types kept.
    let bear = resolve_top(&choose_targets(&s, P0, vec![card(P0, &BEAR_CUB)]));
    let id = bf(&bear, P0, &BEAR_CUB);
    let c = bear.characteristics(id).unwrap();
    assert_eq!(pt(&bear, id), (1, 1));
    assert!(c.has_subtype("Bear") && c.has_subtype("Spirit"));
    assert!(bear.has_keyword(id, Keyword::Flying));
    assert_eq!(
        bear.object(id).unwrap().counter(&CounterKind::finality()),
        1
    );
    assert_eq!(bear.object(id).unwrap().attacking, None);

    // An enchantment: still an enchantment, with its own ability.
    let anthem = resolve_top(&choose_targets(&s, P0, vec![card(P0, &GLORIOUS_ANTHEM)]));
    let id = bf(&anthem, P0, &GLORIOUS_ANTHEM);
    let c = anthem.characteristics(id).unwrap();
    assert!(c.has_type(CardType::Enchantment) && c.has_type(CardType::Creature));
    assert_eq!(pt(&anthem, id), (2, 2), "its own +1/+1");
    // Finality: exiled when it would die.
    let s1 = act(&anthem, GameAction::pass(P0));
    let swamps: Vec<ObjectId> = s1
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let s1 = resolve_stack(&cast(
        &s1,
        P1,
        &MURDER,
        vec![Target::Object(id)],
        Payment::tap(&swamps),
    ));
    exiled(&s1, &GLORIOUS_ANTHEM);

    // A Vehicle: a 1/1 creature uncrewed, and still 1/1 once crewed.
    let copter = resolve_top(&choose_targets(&s, P0, vec![card(P0, &SMUGGLERS_COPTER)]));
    let id = bf(&copter, P0, &SMUGGLERS_COPTER);
    assert!(copter.characteristics(id).unwrap().is_creature());
    assert_eq!(pt(&copter, id), (1, 1));
}

#[test]
fn gorma_the_gullet() {
    let s = Scenario::new()
        .battlefield(P0, &[GORMA_THE_GULLET, SAVANNAH_LIONS, SUNTAIL_HAWK])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, BEAR_CUB, DRAGON_FODDER])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let gorma = bf(&s, P0, &GORMA_THE_GULLET);
    let kill = |s: &GameState, p, c: &OracleId| {
        let target = Target::Object(bf(s, p, c));
        resolve_stack(&cast(s, P0, &SHOCK, vec![target], Payment::from_pool()))
    };
    let s = kill(&s, P0, &SAVANNAH_LIONS);
    let s = kill(&s, P0, &SUNTAIL_HAWK);
    assert_eq!(plus_counters(&s, gorma), 2);
    // An opponent's creature: neither a counter nor counted.
    let s = kill(&s, P1, &LLANOWAR_ELVES);
    assert_eq!(plus_counters(&s, gorma), 2);
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 2);
    // Not tokens.
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    for g in tokens_named(&s, P0, "Goblin") {
        assert_eq!(plus_counters(&s, g), 0);
    }
}

#[test]
fn gorma_the_gullet_not_itself_nor_what_enters_with_it() {
    // Rule 614.12: Gorma isn't there yet as it enters.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SHOCK, GORMA_THE_GULLET])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let lions = Target::Object(bf(&s, P0, &SAVANNAH_LIONS));
    let s = play(&s, P0, &SHOCK, vec![lions]);
    let s = play(&s, P0, &GORMA_THE_GULLET, vec![]);
    assert_eq!(plus_counters(&s, bf(&s, P0, &GORMA_THE_GULLET)), 0);

    // Returned together from the graveyard.
    let rise = CardDefinition::sorcery(OracleId::new("rise"), "Rise", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P0, &[BEAR_CUB, GORMA_THE_GULLET])
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, rise)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = Target::Object(bf(&s, P0, &SAVANNAH_LIONS));
    let s = play(&s, P0, &SHOCK, vec![lions]);
    let s = play(&s, P0, &OracleId::new("rise"), vec![]);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &GORMA_THE_GULLET)), 0);
}

#[test]
fn immoral_bargain() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[GLORIOUS_ANTHEM, SERRA_ANGEL, FOREST])
        .hand(P0, &[IMMORAL_BARGAIN])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &IMMORAL_BARGAIN).unwrap();
    let mine = [bf(&s, P0, &SAVANNAH_LIONS), bf(&s, P0, &BEAR_CUB)];
    let theirs = [bf(&s, P1, &GLORIOUS_ANTHEM), bf(&s, P1, &SERRA_ANGEL)];
    let try_it = |x: u32, sacrificed: &[ObjectId], targets: &[ObjectId]| {
        let payment = Payment {
            additional: sacrificed
                .iter()
                .map(|o| AdditionalCost::Sacrifice(*o))
                .collect(),
            ..Payment::from_pool()
        };
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.iter().map(|o| Target::Object(*o)).collect())
                .x(x)
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_it(2, &mine, &theirs[..1]).is_err(), "exactly X targets");
    assert!(try_it(2, &mine[..1], &theirs).is_err(), "X creatures");
    assert!(try_it(1, &mine[..1], &[bf(&s, P1, &FOREST)]).is_err());
    let done = resolve_stack(&try_it(2, &mine, &theirs).unwrap());
    assert_eq!(done.player(P0).graveyard.len(), 3);
    assert_eq!(done.player(P1).graveyard.len(), 2);
    // X = 0: castable, for nothing.
    let zero = resolve_stack(&try_it(0, &[], &[]).unwrap());
    assert_eq!(zero.player(P1).graveyard.len(), 0);
}

#[test]
fn inspired_skypainter() {
    let card = &INSPIRED_SKYPAINTER_MAESTROS_GIFT;
    // Prepared as it enters.
    let s = Scenario::new()
        .hand(P0, &[INSPIRED_SKYPAINTER_MAESTROS_GIFT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, card, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(is_prepared(&s, bf(&s, P0, card)));

    // Two tokens dealing damage together: once.
    let build = || {
        Scenario::new()
            .battlefield(P0, &[INSPIRED_SKYPAINTER_MAESTROS_GIFT, SAVANNAH_LIONS])
            .permanent(P0, creature_token("One", 1, 1))
            .permanent(P0, creature_token("Two", 1, 1))
            .build()
    };
    let s = build();
    let tokens = [
        tokens_named(&s, P0, "One")[0],
        tokens_named(&s, P0, "Two")[0],
    ];
    let hits = hit(&s, &tokens);
    assert_eq!(hits.stack.len(), 1);
    let hits = resolve_top(&hits);
    assert!(is_prepared(&hits, bf(&hits, P0, card)));
    // A nontoken creature, or Skypainter itself: no.
    let others = [bf(&s, P0, &SAVANNAH_LIONS), bf(&s, P0, card)];
    assert!(hit(&s, &others).stack.is_empty());
}

#[test]
fn inspired_skypainter_maestros_gift() {
    let card = &INSPIRED_SKYPAINTER_MAESTROS_GIFT;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .prepared(P0, card)
        .battlefield(P0, &[SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 4)
        .build();
    let painter = bf(&s, P0, card);
    let gift = |target| {
        cast_prepared(
            &s,
            P0,
            painter,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(gift(bf(&s, P1, &BEAR_CUB)).is_err(), "you control");
    let copy = resolve_top(&gift(bf(&s, P0, &SERRA_ANGEL)).unwrap());
    let token = tokens_named(&copy, P0, "Serra Angel")[0];
    assert_eq!(pt(&copy, token), (4, 4), "not the counters");
    assert!(copy.has_keyword(token, Keyword::Haste));
    assert!(
        !copy.has_keyword(bf(&copy, P0, &SERRA_ANGEL), Keyword::Haste) || {
            // `bf` finds whichever comes first; the original has no haste.
            copy.object(bf(&copy, P0, &SERRA_ANGEL))
                .unwrap()
                .card
                .is_token
        }
    );

    // A copy of itself isn't prepared by copying, but its own enters
    // ability prepares it.
    let twin = resolve_top(&gift(painter).unwrap());
    let token = tokens_named(&twin, P0, "Inspired Skypainter")[0];
    assert!(!is_prepared(&twin, token));
    assert!(is_prepared(&resolve_top(&twin), token));
}

#[test]
fn lorehold_archivist() {
    let card = &LOREHOLD_ARCHIVIST_RESTORE_RELIC;
    let upkeep = |cards: &[OracleId]| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[LOREHOLD_ARCHIVIST_RESTORE_RELIC])
                .graveyard(P0, cards)
                .graveyard(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB]),
            P0,
        )
    };
    // An artifact creature card is one card.
    assert!(upkeep(&[ORNITHOPTER, SOL_RING, SHOCK]).stack.is_empty());
    let s = resolve_top(&upkeep(&[ORNITHOPTER, SOL_RING, BEAR_CUB]));
    assert!(is_prepared(&s, bf(&s, P0, card)));

    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .prepared(P0, card)
        .graveyard(P0, &[SOL_RING, HILL_GIANT, SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let dwarf = bf(&s, P0, card);
    let restore = |p, c: &OracleId| {
        let target = Target::Object(s.find_in_graveyard(p, c).unwrap());
        cast_prepared(&s, P0, dwarf, vec![target], Payment::from_pool())
    };
    assert!(restore(P0, &SHOCK).is_err());
    assert!(restore(P1, &BEAR_CUB).is_err());
    for (c, name) in [(&SOL_RING, "Sol Ring"), (&HILL_GIANT, "Hill Giant")] {
        let s = resolve_top(&restore(P0, c).unwrap());
        exiled(&s, c);
        assert_eq!(tokens_named(&s, P0, name).len(), 1);
    }
}

#[test]
fn primo_the_unbounded_enters() {
    let s = Scenario::new()
        .hand(P0, &[PRIMO_THE_UNBOUNDED])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PRIMO_THE_UNBOUNDED,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let primo = bf(&s, P0, &PRIMO_THE_UNBOUNDED);
    assert_eq!(pt(&s, primo), (6, 6));
    assert!(s.has_keyword(primo, Keyword::Trample));
}

#[test]
fn primo_the_unbounded_counts_the_damage_of_base_power_zero() {
    let star = CardDefinition::creature(OracleId::new("star"), "Star", "{0}", &["Test"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ));
    let s = Scenario::new()
        .battlefield(P0, &[PRIMO_THE_UNBOUNDED, ORNITHOPTER, SAVANNAH_LIONS])
        .counters(P0, &PRIMO_THE_UNBOUNDED, CounterKind::PlusOnePlusOne, 4)
        .counters(P0, &ORNITHOPTER, CounterKind::PlusOnePlusOne, 1)
        .permanent(P0, star)
        .build();
    let primo = bf(&s, P0, &PRIMO_THE_UNBOUNDED);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let star = s.find_on_battlefield_named(P0, "Star").unwrap();
    // Primo's 4 and the Ornithopter's 1, not the Lions' 2 nor the */* whose
    // own ability makes its base power 3.
    let after = hit(&s, &[lions, primo, star, thopter]);
    assert_eq!(after.player(P1).life, 10);
    assert_eq!(after.stack.len(), 1);
    let after = resolve_top(&after);
    let fractals = tokens_named(&after, P0, "Fractal");
    assert_eq!(fractals.len(), 1);
    assert_eq!(pt(&after, fractals[0]), (5, 5));
    assert!(hit(&s, &[lions, star]).stack.is_empty());
}

#[test]
fn quintorius_history_chaser() {
    let card = &QUINTORIUS_HISTORY_CHASER;
    let s = Scenario::new()
        .battlefield(P0, &[QUINTORIUS_HISTORY_CHASER])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    // Two cards at once: one Spirit.
    let targets = s
        .player(P0)
        .graveyard
        .iter()
        .map(|c| Target::Object(*c))
        .collect();
    let cast_it = cast(&s, P0, &PULL_FROM_THE_GRAVE, targets, Payment::from_pool());
    let after = resolve_stack(&cast_it);
    let spirits = tokens_named(&after, P0, "Spirit");
    assert_eq!(spirits.len(), 1);
    assert_eq!(pt(&after, spirits[0]), (3, 2));

    // +1: decline, or discard for two cards and a mill.
    let plus = resolve_top(&use_ability(&s, P0, card, "+1", vec![]).unwrap());
    let walker = bf(&plus, P0, card);
    assert_eq!(
        plus.object(walker).unwrap().counter(&CounterKind::Loyalty),
        6
    );
    let grave = plus.find_in_hand(P0, &PULL_FROM_THE_GRAVE).unwrap();
    let no = choose(&plus, P0, vec![]);
    assert_eq!(no.player(P0).hand.len(), 1);
    assert_eq!(no.player(P0).graveyard.len(), 2);
    let yes = choose(&plus, P0, vec![grave]);
    assert_eq!(yes.player(P0).hand.len(), 2);
    assert_eq!(yes.player(P0).graveyard.len(), 4);
    assert_eq!(yes.player(P0).library.len(), 2);

    // −4: Spirits you control, whatever else they are.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[QUINTORIUS_HISTORY_CHASER, EXCAVA_THE_RISEN_PAST, BEAR_CUB],
        )
        .build();
    let s = resolve_top(&use_ability(&s, P0, card, "−4", vec![]).unwrap());
    for (c, has) in [(&EXCAVA_THE_RISEN_PAST, true), (&BEAR_CUB, false)] {
        let id = bf(&s, P0, c);
        assert_eq!(s.has_keyword(id, Keyword::DoubleStrike), has);
        assert_eq!(s.has_keyword(id, Keyword::Vigilance), has);
    }
}

#[test]
fn rootha_mastering_the_moment() {
    let at_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        })
    };
    let s = Scenario::new()
        .battlefield(P0, &[ROOTHA_MASTERING_THE_MOMENT])
        .hand(P0, &[BLAZE, SHOCK, LAVA_AXE, HILL_GIANT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 20)
        .mana(P1, ManaType::Blue, 2)
        .build();
    // No instant or sorcery spell: no trigger, whatever else was cast.
    let giant = play(&s, P0, &HILL_GIANT, vec![]);
    assert!(at_combat(&giant).stack.is_empty());

    let elemental = |s: &GameState| {
        let s = at_combat(s);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        let tokens = tokens_named(&s, P0, "Elemental");
        assert_eq!(tokens.len(), 1);
        assert!(s.has_keyword(tokens[0], Keyword::Flying));
        assert!(s.has_keyword(tokens[0], Keyword::Haste));
        pt(&s, tokens[0])
    };
    let to_face = vec![Target::Player(P1)];
    // The greatest, not the last or the total.
    let two = play(&s, P0, &LAVA_AXE, to_face.clone());
    let two = play(&two, P0, &SHOCK, to_face.clone());
    assert_eq!(elemental(&two), (5, 5));
    // {X}{R} with X = 6, even countered, is 7.
    let big = blaze(&two, 6);
    let spell = Target::Object(spell_at(&big, 0));
    let big = act(&big, GameAction::pass(P0));
    let big = cast(&big, P1, &COUNTERSPELL, vec![spell], Payment::from_pool());
    let big = resolve_stack(&big);
    assert_eq!(elemental(&big), (7, 7));
}

#[test]
fn scriv_the_obligator() {
    let s = Scenario::new()
        .hand(P0, &[SCRIV_THE_OBLIGATOR])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &SCRIV_THE_OBLIGATOR, vec![]);
    let mine = Target::Object(bf(&s, P0, &SAVANNAH_LIONS));
    assert!(try_targets(&s, vec![mine]).is_err(), "an opponent's");
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let contract = tokens_named(&s, P0, "Contract")[0];
    assert_eq!(s.object(contract).unwrap().attached_to, Some(bear));
    let c = s.characteristics(contract).unwrap();
    assert!(c.has_type(CardType::Enchantment) && c.has_subtype("Aura"));
    assert_eq!(c.colors, vec![Color::White]);

    // It attacks you: its controller loses 2 life, and no +2/+0.
    let their_turn = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = resolve_top(&attack(&their_turn, P1, &[bear], P0));
    assert_eq!(a.player(P1).life, 18);
    assert_eq!(a.power(bear), Some(2));

    // Under your control, it attacks your opponent: +2/+0.
    let s = Scenario::new()
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .add_to(&s);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(bear)]);
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    // Killed in response, it was attacking your opponent (rule 608.2h):
    // nobody loses life.
    let killed = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let killed = play(&killed, P0, &LIGHTNING_BOLT, vec![Target::Object(bear)]);
    assert!(killed.object(bear).is_none());
    let killed = resolve_stack(&killed);
    assert_eq!((killed.player(P0).life, killed.player(P1).life), (20, 20));
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

#[test]
fn scriv_the_obligator_attacks_or_cant_enchant() {
    // Whenever it attacks, too.
    let s = Scenario::new()
        .battlefield(P0, &[SCRIV_THE_OBLIGATOR])
        .battlefield(P1, &[AZORIUS_FIRST_WING, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &SCRIV_THE_OBLIGATOR)], P1);
    let on = |c: &OracleId| {
        let s = choose_targets(&s, P0, vec![Target::Object(bf(&s, P1, c))]);
        tokens_named(&resolve_top(&s), P0, "Contract").len()
    };
    assert_eq!(on(&BEAR_CUB), 1);
    // Protection from enchantments: a legal target, but no Aura can enchant
    // it, so the token isn't created.
    assert_eq!(on(&AZORIUS_FIRST_WING), 0);
}

#[test]
fn striding_shotcaller() {
    let card = &STRIDING_SHOTCALLER_RUN_THE_PLAY;
    let s = Scenario::new()
        .battlefield(
            P0,
            &[STRIDING_SHOTCALLER_RUN_THE_PLAY, BEAR_CUB, SAVANNAH_LIONS],
        )
        .build();
    let two = [bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SAVANNAH_LIONS)];
    let s = hit(&s, &two);
    assert_eq!(s.stack.len(), 1, "once");
    let s = resolve_top(&s);
    assert!(is_prepared(&s, bf(&s, P0, card)));

    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .prepared(P0, card)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let troll = bf(&s, P0, card);
    let ids = [bf(&s, P0, &BEAR_CUB), bf(&s, P1, &SAVANNAH_LIONS), troll];
    let run = |x: u32, targets: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, prepared_copy(&s, troll))
                .targets(targets.iter().map(|o| Target::Object(*o)).collect())
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(run(2, &ids).is_err(), "at most X");
    let done = resolve_top(&run(2, &ids[..2]).unwrap());
    for id in &ids[..2] {
        assert_eq!(plus_counters(&done, *id), 1);
        assert!(done.has_keyword(*id, Keyword::Flying));
    }
    assert_eq!(done.player(P0).hand.len(), 1);
    // "Up to": none, and still a card.
    let none = resolve_top(&run(0, &[]).unwrap());
    assert_eq!(none.player(P0).hand.len(), 1);
}

#[test]
fn zimone_infinite_analyst() {
    // Three counters: {3} less for the first spell with {X}.
    let build = |mana| {
        Scenario::new()
            .battlefield(P0, &[ZIMONE_INFINITE_ANALYST])
            .counters(P0, &ZIMONE_INFINITE_ANALYST, CounterKind::PlusOnePlusOne, 3)
            .hand(P0, &[BLAZE, BLAZE, LAVA_AXE])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let s = build(3);
    let zimone = bf(&s, P0, &ZIMONE_INFINITE_ANALYST);
    let to_face = || vec![Target::Player(P1)];
    // No {X}: no reduction.
    assert!(try_cast(&s, P0, &LAVA_AXE, to_face(), Payment::from_pool()).is_err());
    // X = 5 for {5}{R}: 6 - 3. The new counters don't count for it.
    let s = blaze(&s, 5);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, zimone), 5);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);

    // The second one costs its full price and doesn't trigger.
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let card = s.find_in_hand(P0, &BLAZE).unwrap();
    let second = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(to_face())
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(second(2).is_err());
    assert_eq!(second(1).unwrap().stack.len(), 1);

    // The first cast before Zimone: neither the reduction nor the trigger.
    let s = Scenario::new()
        .hand(P0, &[BLAZE, BLAZE, ZIMONE_INFINITE_ANALYST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_stack(&blaze(&s, 0));
    let s = play(&s, P0, &ZIMONE_INFINITE_ANALYST, vec![]);
    assert_eq!(blaze(&s, 0).stack.len(), 1);
}

/// Killian: an enchantment you control taps and goads up to one creature,
/// its own Aura included.
#[test]
fn killian_taps_and_goads() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HOLY_STRENGTH])
        .battlefield(P0, &[KILLIAN_DECISIVE_MENTOR])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let killian = bf(&s, P0, &KILLIAN_DECISIVE_MENTOR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &HOLY_STRENGTH, vec![Target::Object(killian)]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!none.object(giant).unwrap().tapped);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
}

/// Killian: one card however many creatures your Auras are on attack,
/// whoever controls them; none for another player's Aura.
#[test]
fn killian_draws_when_your_enchanted_creatures_attack() {
    let two = |aura_owner: PlayerId, attacker: PlayerId| {
        let mut s = Scenario::new()
            .active_player(attacker)
            .turn(2)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KILLIAN_DECISIVE_MENTOR])
            .battlefield(attacker, &[HILL_GIANT, SERRA_ANGEL])
            .unknown_library(P0, 5);
        for host in [HILL_GIANT, SERRA_ANGEL] {
            s = s.attached(aura_owner, &HOLY_STRENGTH, attacker, &host);
        }
        let s = s.build();
        let defender = if attacker == P0 { P1 } else { P0 };
        let both = [
            bf(&s, attacker, &HILL_GIANT),
            bf(&s, attacker, &SERRA_ANGEL),
        ];
        let s = resolve_stack(&attack(&s, attacker, &both, defender));
        s.player(P0).hand.len()
    };
    assert_eq!(two(P0, P0), 1);
    assert_eq!(two(P0, P1), 1);
    assert_eq!(two(P1, P0), 0);
}

/// Muddle becomes a copy of a nonlegendary creature you control until end
/// of turn, with myriad and without its own ability, before the spell
/// resolves.
#[test]
fn muddle_copies_a_creature_with_myriad() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHOCK, DIVINATION])
        .battlefield(P0, &[MUDDLE_THE_EVER_CHANGING, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .build();
    let muddle = bf(&s, P0, &MUDDLE_THE_EVER_CHANGING);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let targets = |t: Vec<Target>| GameAction::ChooseTargets {
        player: P0,
        targets: t,
    };
    for wrong in [muddle, bf(&s, P1, &HILL_GIANT)] {
        let action = targets(vec![Target::Object(wrong)]);
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let none = resolve_top(&act(&s, targets(vec![])));
    assert_eq!(face_name(&none, muddle), "Muddle, the Ever-Changing");
    let s = resolve_top(&act(&s, targets(vec![Target::Object(angel)])));
    assert_eq!(s.stack.len(), 1, "the spell is still there");
    assert_eq!(face_name(&s, muddle), "Serra Angel");
    assert_eq!(pt(&s, muddle), (4, 4));
    ability_index(&s, muddle, "Myriad");
    let s = resolve_stack(&s);
    // It lost the ability that copied.
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    let there = s.battlefield.len();
    let s = attack(&to_declare_attackers(&s), P0, &[muddle], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.battlefield.len(), there);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(face_name(&s, muddle), "Muddle, the Ever-Changing");
}

/// Muddle: with its target gone, nothing happens.
#[test]
fn muddle_stays_itself_without_its_target() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SHOCK])
        .hand(P1, &[MURDER])
        .battlefield(P0, &[MUDDLE_THE_EVER_CHANGING, SERRA_ANGEL])
        .build();
    let muddle = bf(&s, P0, &MUDDLE_THE_EVER_CHANGING);
    let angel = Target::Object(bf(&s, P0, &SERRA_ANGEL));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![angel]);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&play(&s, P1, &MURDER, vec![angel]));
    assert_eq!(face_name(&s, muddle), "Muddle, the Ever-Changing");
    assert_eq!(s.abilities_of(muddle).len(), 1, "no myriad");
}
