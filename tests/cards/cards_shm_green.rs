//! Behaviour tests for the green Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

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

/// Crabapple Cohort: +1/+1 as long as you control another green creature.
#[test]
fn crabapple_cohort_grows_with_another_green_creature() {
    let stats = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[CRABAPPLE_COHORT])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let c = bf(&s, P0, &CRABAPPLE_COHORT);
        (s.power(c), s.toughness(c))
    };
    assert_eq!(stats(&[], &[]), (Some(4), Some(4)));
    assert_eq!(stats(&[HILL_GIANT], &[]), (Some(4), Some(4)), "not green");
    assert_eq!(
        stats(&[], &[GRIZZLY_BEARS]),
        (Some(4), Some(4)),
        "not yours"
    );
    assert_eq!(stats(&[GRIZZLY_BEARS], &[]), (Some(5), Some(5)));
    assert_eq!(stats(&[CRABAPPLE_COHORT], &[]), (Some(5), Some(5)));
}

/// Devoted Druid: {T}: add {G}; put a -1/-1 counter on it: untap it.
#[test]
fn devoted_druid_taps_for_mana_and_untaps_for_a_counter() {
    let s = Scenario::new().battlefield(P0, &[DEVOTED_DRUID]).build();
    let d = bf(&s, P0, &DEVOTED_DRUID);
    let s = activate(&s, P0, d, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(s.object(d).unwrap().tapped);
    let i = ability_index(&s, d, "Untap this creature");
    let s = activate(&s, P0, d, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.power(d), Some(-1), "the counter is a cost");
    let s = settle(&s);
    assert!(!s.object(d).unwrap().tapped);
    let s = activate(&s, P0, d, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Devoted Druid, ruling: if the counter leaves it with 0 toughness it dies
/// before the untap.
#[test]
fn devoted_druid_dies_to_its_own_cost() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DEVOTED_DRUID])
        .counters(P0, &DEVOTED_DRUID, CounterKind::MinusOneMinusOne, 1)
        .build();
    let d = bf(&s, P0, &DEVOTED_DRUID);
    let i = ability_index(&s, d, "Untap this creature");
    let s = settle(&activate(&s, P0, d, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &DEVOTED_DRUID).is_some());
}

/// Dramatic Entrance: you may put a green creature card from your hand onto
/// the battlefield.
#[test]
fn dramatic_entrance_puts_a_green_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_ENTRANCE, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATIC_ENTRANCE,
        vec![],
        Payment::from_pool(),
    ));
    // Only the green creature card is a candidate (Hill Giant is red).
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice, got {other:?}"),
    };
    assert_eq!(candidates, vec![bears]);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Dramatic Entrance: it's optional.
#[test]
fn dramatic_entrance_may_put_nothing_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_ENTRANCE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATIC_ENTRANCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Drove of Elves: hexproof; power and toughness equal the number of green
/// permanents you control.
#[test]
fn drove_of_elves_counts_green_permanents_and_has_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DROVE_OF_ELVES, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let drove = bf(&s, P0, &DROVE_OF_ELVES);
    assert_eq!((s.power(drove), s.toughness(drove)), (Some(2), Some(2)));
    assert!(s.has_keyword(drove, Keyword::Hexproof));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(drove)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Farhaven Elf: when it enters, you may search for a basic land card and
/// put it onto the battlefield tapped.
#[test]
fn farhaven_elf_fetches_a_basic_land_tapped() {
    let s = Scenario::new()
        .hand(P0, &[FARHAVEN_ELF])
        .library(P0, &[STRIP_MINE, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FARHAVEN_ELF, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Only basic lands can be found.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let forest = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = bf(&s, P0, &FOREST);
    assert!(s.object(land).unwrap().tapped);
}

/// Farhaven Elf: the search is optional.
#[test]
fn farhaven_elf_may_decline_to_search() {
    let s = Scenario::new()
        .hand(P0, &[FARHAVEN_ELF])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FARHAVEN_ELF, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Flourishing Defenses: whenever a -1/-1 counter is put on a creature, you
/// may create a 1/1 green Elf Warrior token.
#[test]
fn flourishing_defenses_makes_an_elf_for_each_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOURISHING_DEFENSES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PUNCTURE_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Elf Warrior Token")
            .count(),
        1
    );
}

/// Flourishing Defenses: the token is optional.
#[test]
fn flourishing_defenses_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOURISHING_DEFENSES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PUNCTURE_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Elf Warrior Token")
            .count(),
        0
    );
}

/// Flourishing Defenses, ruling: it also triggers when a creature enters
/// with a -1/-1 counter, such as returning by persist.
#[test]
fn flourishing_defenses_triggers_for_a_persist_return() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLOURISHING_DEFENSES, KITCHEN_FINKS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let finks = bf(&s, P0, &KITCHEN_FINKS);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(finks)],
        Payment::from_pool(),
    );
    let mut s = act(&s, GameAction::pass(P1));
    let mut accepted = false;
    for _ in 0..12 {
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        }) = &s.pending
        {
            s = option(&s, P0, 1);
            accepted = true;
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert!(accepted, "the trigger was offered");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Elf Warrior Token")
            .count(),
        1
    );
}

/// Foxfire Oak: {R/G}{R/G}{R/G}: +3/+0 until end of turn, payable with any
/// mix of red and green.
#[test]
fn foxfire_oak_pumps_with_red_or_green() {
    let s = Scenario::new()
        .battlefield(P0, &[FOXFIRE_OAK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let oak = bf(&s, P0, &FOXFIRE_OAK);
    let i = ability_index(&s, oak, "+3/+0");
    let s = settle(&activate(&s, P0, oak, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(oak), s.toughness(oak)), (Some(6), Some(6)));
}

/// Foxfire Oak: other colors can't pay for it.
#[test]
fn foxfire_oak_refuses_other_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[FOXFIRE_OAK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let oak = bf(&s, P0, &FOXFIRE_OAK);
    let i = ability_index(&s, oak, "+3/+0");
    assert!(activate(&s, P0, oak, i, vec![], Payment::from_pool()).is_err());
}

/// Gleeful Sabotage: destroy target artifact or enchantment.
#[test]
fn gleeful_sabotage_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[RAGE_REFLECTION, GRIZZLY_BEARS])
        .hand(P0, &[GLEEFUL_SABOTAGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let rage = bf(&s, P1, &RAGE_REFLECTION);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &GLEEFUL_SABOTAGE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't a legal target"
    );
    let s = settle(&cast(
        &s,
        P0,
        &GLEEFUL_SABOTAGE,
        vec![Target::Object(rage)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &RAGE_REFLECTION).is_some());
}

/// Gleeful Sabotage: conspire copies it, and the copy may have a new target.
#[test]
fn gleeful_sabotage_conspire_copy_destroys_a_second_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[RAGE_REFLECTION, THOUGHT_REFLECTION])
        .hand(P0, &[GLEEFUL_SABOTAGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let rage = bf(&s, P1, &RAGE_REFLECTION);
    let thought = bf(&s, P1, &THOUGHT_REFLECTION);
    let two = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GLEEFUL_SABOTAGE,
        vec![Target::Object(rage)],
        Payment {
            additional: vec![AdditionalCost::Conspire(two)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.stack.len(), 2);
    let mut s = s;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(thought)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_in_graveyard(P1, &RAGE_REFLECTION).is_some());
    assert!(s.find_in_graveyard(P1, &THOUGHT_REFLECTION).is_some());
}

/// Gloomwidow's Feast: destroy target creature with flying; if it was blue
/// or black, create a 1/2 green Spider token with reach.
#[test]
fn gloomwidows_feast_makes_a_spider_for_a_blue_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[FAERIE_SWARM])
        .hand(P0, &[GLOOMWIDOWS_FEAST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let faerie = bf(&s, P1, &FAERIE_SWARM);
    let s = settle(&cast(
        &s,
        P0,
        &GLOOMWIDOWS_FEAST,
        vec![Target::Object(faerie)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FAERIE_SWARM).is_some());
    let spider = s
        .permanents()
        .find(|o| o.card.name == "Spider Token" && o.controller == P0)
        .expect("a Spider token");
    assert!(s.has_keyword(spider.id, Keyword::Reach));
}

/// Gloomwidow's Feast: no Spider for a white flier; non-fliers are refused.
#[test]
fn gloomwidows_feast_makes_no_spider_for_a_white_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[GLOOMWIDOWS_FEAST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &GLOOMWIDOWS_FEAST,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &GLOOMWIDOWS_FEAST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.permanents().all(|o| o.card.name != "Spider Token"));
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Hungry Spriggan: "Trample. Whenever this creature attacks, it gets +3/+3
/// until end of turn."
#[test]
fn hungry_spriggan_grows_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HUNGRY_SPRIGGAN])
        .build();
    let spriggan = s.find_on_battlefield(P0, &HUNGRY_SPRIGGAN).unwrap();
    assert!(s.has_keyword(spriggan, Keyword::Trample));
    assert_eq!(s.power(spriggan), Some(1));
    let s = attack(&s, P0, &[spriggan], P1);
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(spriggan), s.toughness(spriggan)),
        (Some(4), Some(4))
    );
}

/// Juvenile Gloomwidow: reach and wither.
#[test]
fn juvenile_gloomwidow_has_reach_and_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[JUVENILE_GLOOMWIDOW])
        .build();
    let w = s.find_on_battlefield(P0, &JUVENILE_GLOOMWIDOW).unwrap();
    assert!(s.has_keyword(w, Keyword::Reach) && s.has_keyword(w, Keyword::Wither));
}

/// Nurturer Initiate: "Whenever a player casts a green spell, you may pay
/// {1}. If you do, target creature gets +1/+1 until end of turn."
#[test]
fn nurturer_initiate_pays_one_for_a_pump() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[NURTURER_INITIATE, HILL_GIANT])
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 3)
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
        let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        assert_eq!(s.power(giant), Some(if pay_it { 4 } else { 3 }));
    }
}

#[test]
fn nurturer_initiate_ignores_non_green_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[NURTURER_INITIATE, HILL_GIANT])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Presence of Gond: "Enchanted creature has '{T}: Create a 1/1 green Elf
/// Warrior creature token.'" The creature's controller makes the token.
#[test]
fn presence_of_gond_lets_the_creatures_controller_make_tokens() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PRESENCE_OF_GOND, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "Create a 1/1 green Elf Warrior");
    let s = resolve_top(&activate(&s, P1, bears, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P1, "Elf Warrior Token").len(), 1);
    assert!(tokens_named(&s, P0, "Elf Warrior Token").is_empty());
}

/// Prismatic Omen: "Lands you control are every basic land type in addition
/// to their other types." They gain the mana abilities.
#[test]
fn prismatic_omen_gives_lands_every_basic_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMATIC_OMEN, MOUNTAIN])
        .battlefield(P1, &[SWAMP])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let c = s.characteristics(mountain).unwrap();
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(c.has_subtype(t), "{t}");
    }
    assert!(!s.characteristics(theirs).unwrap().has_subtype("Forest"));
    // It taps for green too.
    let n = s.abilities_of(mountain).len();
    let made_green = (0..n).any(|i| {
        activate_for_mana(&s, P0, mountain, i, Payment::default(), ManaType::Green)
            .is_ok_and(|s| s.player(P0).mana_pool.get(ManaType::Green) == 1)
    });
    assert!(made_green, "a Mountain with Omen taps for {{G}}");
}

/// Raking Canopy: "Whenever a creature with flying attacks you, this
/// enchantment deals 4 damage to it."
#[test]
fn raking_canopy_hits_flying_attackers() {
    let run = |attacker: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RAKING_CANOPY])
            .battlefield(P1, std::slice::from_ref(&attacker))
            .build();
        let a = s.find_on_battlefield(P1, &attacker).unwrap();
        let s = attack(&s, P1, &[a], P0);
        if s.stack.is_empty() {
            return s;
        }
        resolve_top(&s)
    };
    let s = run(AIR_ELEMENTAL);
    assert!(
        s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some(),
        "4 damage to a 4/4"
    );
    let s = run(HILL_GIANT);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "no flying, no damage"
    );
}

/// Roughshod Mentor: "Green creatures you control have trample."
#[test]
fn roughshod_mentor_gives_green_creatures_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[ROUGHSHOD_MENTOR, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mentor = s.find_on_battlefield(P0, &ROUGHSHOD_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(mentor, Keyword::Trample) && s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

/// Spawnwrithe: "Trample. Whenever this creature deals combat damage to a
/// player, create a token that's a copy of this creature."
#[test]
fn spawnwrithe_copies_itself_on_combat_damage() {
    let s = Scenario::new().battlefield(P0, &[SPAWNWRITHE]).build();
    let spawn = s.find_on_battlefield(P0, &SPAWNWRITHE).unwrap();
    let s = hit_unblocked(&s, spawn);
    let s = resolve_top(&s);
    let copies = tokens_named(&s, P0, "Spawnwrithe");
    assert_eq!(copies.len(), 1);
    assert!(s.has_keyword(copies[0], Keyword::Trample));
    assert_eq!(s.player(P1).life, 18);
}

/// Toil to Renown: "You gain 1 life for each tapped artifact, creature, and
/// land you control." A tapped artifact creature counts once.
#[test]
fn toil_to_renown_counts_each_tapped_permanent_once() {
    let golem = CardDefinition::creature(
        OracleId::new("test-golem"),
        "Test Golem",
        "{3}",
        &["Golem"],
        1,
        1,
    )
    .also_type(CardType::Artifact);
    let s = Scenario::new()
        .hand(P0, &[TOIL_TO_RENOWN])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P0, &[HILL_GIANT, FOREST])
        .permanent_tapped(P0, golem)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOIL_TO_RENOWN, vec![], Payment::from_pool()));
    // Tapped: Bears, Forest, Golem.
    assert_eq!(s.player(P0).life, 23);
}

/// Tower Above: "+4/+4 and gains trample, wither, and 'When this creature
/// attacks, target creature blocks it this turn if able.'"
#[test]
fn tower_above_pumps_and_grants_abilities() {
    let s = Scenario::new()
        .hand(P0, &[TOWER_ABOVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_in_hand(P0, &TOWER_ABOVE).unwrap();
    assert_eq!(s.characteristics(c).unwrap().mana_value(), 6);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOWER_ABOVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(bears, Keyword::Wither));
}

#[test]
fn tower_above_forces_a_block_when_attacking() {
    let s = Scenario::new()
        .hand(P0, &[TOWER_ABOVE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOWER_ABOVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[]).is_err(),
        "the Giant must block"
    );
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

/// Viridescent Wisps: "Target creature becomes green and gets +1/+0 until
/// end of turn. Draw a card."
#[test]
fn viridescent_wisps_greens_pumps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[VIRIDESCENT_WISPS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIRIDESCENT_WISPS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(giant).unwrap().colors, vec![Color::Green]);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(3)));
    assert_eq!(s.player(P0).hand.len(), hand_before);
}

/// Wildslayer Elves: wither.
#[test]
fn wildslayer_elves_has_wither() {
    let s = Scenario::new().battlefield(P0, &[WILDSLAYER_ELVES]).build();
    let e = s.find_on_battlefield(P0, &WILDSLAYER_ELVES).unwrap();
    assert!(s.has_keyword(e, Keyword::Wither));
}

/// Witherscale Wurm: "Whenever this creature blocks or becomes blocked by a
/// creature, that creature gains wither until end of turn." It doesn't give
/// the Wurm wither.
#[test]
fn witherscale_wurm_gives_a_blocker_wither() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WITHERSCALE_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let wurm = s.find_on_battlefield(P0, &WITHERSCALE_WURM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[wurm], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, wurm);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Wither));
    assert!(!s.has_keyword(wurm, Keyword::Wither));
}

#[test]
fn witherscale_wurm_gives_a_creature_it_blocks_wither() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WITHERSCALE_WURM])
        .build();
    let wurm = s.find_on_battlefield(P1, &WITHERSCALE_WURM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wurm, bears);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Wither));
}

/// Witherscale Wurm: "Whenever this creature deals damage to an opponent,
/// remove all -1/-1 counters from it."
#[test]
fn witherscale_wurm_sheds_its_counters_when_it_hits_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[WITHERSCALE_WURM])
        .counters(P0, &WITHERSCALE_WURM, CounterKind::MinusOneMinusOne, 3)
        .build();
    let wurm = s.find_on_battlefield(P0, &WITHERSCALE_WURM).unwrap();
    assert_eq!(counters(&s, wurm), 3);
    let s = hit_unblocked(&s, wurm);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, wurm), 0);
    assert_eq!(s.player(P1).life, 14, "6 damage with the counters");
}

/// Woodfall Primus: "Trample. When this creature enters, destroy target
/// noncreature permanent. Persist."
#[test]
fn woodfall_primus_destroys_a_noncreature_permanent() {
    let s = Scenario::new()
        .hand(P0, &[WOODFALL_PRIMUS])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOODFALL_PRIMUS,
        vec![],
        Payment::from_pool(),
    ));
    let primus = s.find_on_battlefield(P0, &WOODFALL_PRIMUS).unwrap();
    assert!(s.has_keyword(primus, Keyword::Trample));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Mossbridge Troll: "If this creature would be destroyed, regenerate it."
/// Ruling: it always has a regeneration shield, and keeps it once used:
/// lethal damage twice in a turn, it regenerates both times.
#[test]
fn mossbridge_troll_regenerates_every_time() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSBRIDGE_TROLL])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .counters(P0, &MOSSBRIDGE_TROLL, CounterKind::MinusOneMinusOne, 2)
        .build();
    let troll = s.find_on_battlefield(P0, &MOSSBRIDGE_TROLL).unwrap();
    // A 3/3: a Bolt is lethal damage.
    let bolts = s.player(P1).hand.clone();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolts[0],
            vec![Target::Object(troll)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let o = s.object(troll).expect("regenerated");
    assert!(o.tapped);
    assert_eq!(o.damage, 0);
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolts[1],
            vec![Target::Object(troll)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(troll).is_some_and(|o| o.is_on_battlefield()));
}

/// "Tap any number of untapped creatures you control other than this
/// creature with total power 10 or greater: This creature gets +20/+20
/// until end of turn." Rulings: the total power is checked only as the
/// cost is paid; one Mossbridge Troll may be tapped for another's ability.
#[test]
fn mossbridge_troll_taps_another_troll_and_more() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSBRIDGE_TROLL, MOSSBRIDGE_TROLL])
        .build();
    let trolls = s.find_all_on_battlefield(P0, &MOSSBRIDGE_TROLL);
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    // One other 5/5 isn't 10.
    assert!(activate(&s, P0, trolls[0], 1, vec![], tap(vec![trolls[1]])).is_err());
    let s = Scenario::new().battlefield(P0, &[SIEGE_WURM]).add_to(&s);
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let s = activate(&s, P0, trolls[0], 1, vec![], tap(vec![trolls[1], wurm])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(trolls[0]), Some(25));
    assert_eq!(s.toughness(trolls[0]), Some(25));
}
