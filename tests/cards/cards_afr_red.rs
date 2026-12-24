//! Adventures in the Forgotten Realms (AFR): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn pay_with_treasure(treasure: ObjectId, colour: ManaType, lands: &[ObjectId]) -> Payment {
    let mut sources = vec![ManaSource::new(treasure, 0, Some(colour))];
    sources.extend(lands.iter().map(|l| ManaSource::new(*l, 0, None)));
    Payment {
        mana_sources: sources,
        ..Payment::default()
    }
}

fn block(
    s: &GameState,
    p: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(p, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

// ----- Armory Veteran, Boots of Speed, Dueling Rapier ------------------------------------

#[test]
fn armory_veteran_has_menace_only_while_equipped() {
    let s = Scenario::new().battlefield(P0, &[ARMORY_VETERAN]).build();
    let v = s.find_on_battlefield(P0, &ARMORY_VETERAN).unwrap();
    assert!(!s.has_keyword(v, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[ARMORY_VETERAN])
        .attached(P0, &BOOTS_OF_SPEED, P0, &ARMORY_VETERAN)
        .build();
    let v = s.find_on_battlefield(P0, &ARMORY_VETERAN).unwrap();
    assert!(s.has_keyword(v, Keyword::Menace));
}

#[test]
fn boots_of_speed_give_plus_one_power_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BOOTS_OF_SPEED, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(b), Some(3));
    assert!(s.has_keyword(b, Keyword::Haste));
}

#[test]
fn dueling_rapier_flashes_in_attached_for_plus_two() {
    let s = Scenario::new()
        .hand(P0, &[DUELING_RAPIER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &DUELING_RAPIER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "your own creature"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
}

// ----- Burning Hands ---------------------------------------------------------------------

#[test]
fn burning_hands_deals_six_to_green_permanents() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_HANDS, BURNING_HANDS, BURNING_HANDS])
        .battlefield(P1, &[GARENBRIG_PALADIN, HILL_GIANT])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Red, 6)
        .build();
    let paladin = s.find_on_battlefield(P1, &GARENBRIG_PALADIN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BURNING_HANDS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, giant), 2, "not green");
    let s = settle(&cast(
        &s,
        P0,
        &BURNING_HANDS,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(jace).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&1)
    );
    let s = settle(&cast(
        &s,
        P0,
        &BURNING_HANDS,
        vec![Target::Object(paladin)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GARENBRIG_PALADIN).is_some(),
        "green: 6"
    );
}

// ----- Dragon's Fire ---------------------------------------------------------------------

#[test]
fn dragons_fire_uses_a_beheld_dragons_power() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DRAGONS_FIRE])
            .battlefield(P0, &[BLACK_DRAGON])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let dragon = s.find_on_battlefield(P0, &BLACK_DRAGON).unwrap();
    let plain = settle(&cast(
        &s,
        P0,
        &DRAGONS_FIRE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&plain, angel), 3);
    let card = s.find_in_hand(P0, &DRAGONS_FIRE).unwrap();
    let beheld = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(dragon)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        beheld.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "4 damage"
    );
}

// ----- Goblin Javelineer -----------------------------------------------------------------

#[test]
fn goblin_javelineer_pings_the_creature_that_blocks_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_JAVELINEER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let j = s.find_on_battlefield(P0, &GOBLIN_JAVELINEER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[j], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, j).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(damage_on(&s, giant), 1);
}

// ----- Hobgoblin Bandit Lord -------------------------------------------------------------

#[test]
fn hobgoblin_bandit_lord_pumps_goblins_and_counts_entered_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[HOBGOBLIN_BANDIT_LORD, HULKING_BUGBEAR, GRIZZLY_BEARS])
        .hand(P0, &[HULKING_BUGBEAR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let lord = s.find_on_battlefield(P0, &HOBGOBLIN_BANDIT_LORD).unwrap();
    let old = s.find_on_battlefield(P0, &HULKING_BUGBEAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(old), Some(4), "other Goblins +1/+1");
    assert_eq!(s.power(lord), Some(2), "not itself");
    assert_eq!(s.power(bears), Some(2));
    let s = settle(&cast(
        &s,
        P0,
        &HULKING_BUGBEAR,
        vec![],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, lord, "Goblins that entered");
    let s = settle(
        &activate(
            &s,
            P0,
            lord,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19, "one Goblin entered this turn");
}

// ----- Hulking Bugbear -------------------------------------------------------------------

#[test]
fn hulking_bugbear_has_haste() {
    let s = Scenario::new().battlefield(P0, &[HULKING_BUGBEAR]).build();
    let b = s.find_on_battlefield(P0, &HULKING_BUGBEAR).unwrap();
    assert!(s.has_keyword(b, Keyword::Haste));
}

// ----- Improvised Weaponry ---------------------------------------------------------------

#[test]
fn improvised_weaponry_deals_two_and_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[IMPROVISED_WEAPONRY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IMPROVISED_WEAPONRY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

// ----- Inferno of the Star Mounts --------------------------------------------------------

#[test]
fn inferno_of_the_star_mounts_deals_twenty_when_its_power_becomes_twenty() {
    for (counters, fires) in [(13, true), (14, false)] {
        let mut s = Scenario::new()
            .battlefield(P0, &[INFERNO_OF_THE_STAR_MOUNTS])
            .mana(P0, ManaType::Red, 1)
            .build();
        let inf = s
            .find_on_battlefield(P0, &INFERNO_OF_THE_STAR_MOUNTS)
            .unwrap();
        s.object_mut(inf)
            .unwrap()
            .counters
            .insert(CounterKind::PlusOnePlusOne, counters);
        let i = ability_index(&s, inf, "gets +1/+0");
        let s = resolve_top(&activate(&s, P0, inf, i, vec![], Payment::from_pool()).unwrap());
        if fires {
            let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
            assert_eq!(s.player(P1).life, 0);
        } else {
            assert!(s.pending.is_none());
            assert_eq!(s.player(P1).life, 20);
        }
    }
}

#[test]
fn inferno_of_the_star_mounts_can_t_be_countered() {
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Test Counter", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        );
    let s = Scenario::new()
        .hand(P0, &[INFERNO_OF_THE_STAR_MOUNTS])
        .card_in_hand(P1, counter)
        .mana(P0, ManaType::Red, 6)
        .build();
    let spell_cast = cast(
        &s,
        P0,
        &INFERNO_OF_THE_STAR_MOUNTS,
        vec![],
        Payment::from_pool(),
    );
    let inferno_spell = spell_at(&spell_cast, 0);
    let passed = act(&spell_cast, GameAction::pass(P0));
    let s = cast(
        &passed,
        P1,
        &OracleId::new("test-counter"),
        vec![Target::Object(inferno_spell)],
        Payment::default(),
    );
    let s = settle(&s);
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &INFERNO_OF_THE_STAR_MOUNTS)
            .is_some()
    );
}

// ----- Jaded Sell-Sword ------------------------------------------------------------------

#[test]
fn jaded_sell_sword_gets_first_strike_and_haste_only_with_treasure_mana() {
    let build = || {
        Scenario::new()
            .hand(P0, &[JADED_SELL_SWORD])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .permanent(P0, treasure())
            .build()
    };
    let s = build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let with = settle(&cast(
        &s,
        P0,
        &JADED_SELL_SWORD,
        vec![],
        pay_with_treasure(treasure, ManaType::Red, &lands[..3]),
    ));
    let j = with.find_on_battlefield(P0, &JADED_SELL_SWORD).unwrap();
    assert!(with.has_keyword(j, Keyword::FirstStrike) && with.has_keyword(j, Keyword::Haste));
    let without = settle(&cast(
        &s,
        P0,
        &JADED_SELL_SWORD,
        vec![],
        Payment::tap(&lands),
    ));
    let j = without.find_on_battlefield(P0, &JADED_SELL_SWORD).unwrap();
    assert!(!without.has_keyword(j, Keyword::Haste));
}

// ----- Magic Missile ---------------------------------------------------------------------

#[test]
fn magic_missile_divides_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[MAGIC_MISSILE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MAGIC_MISSILE,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P1),
        ],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
    assert_eq!(s.player(P1).life, 19);
}

// ----- Orb of Dragonkind -----------------------------------------------------------------

#[test]
fn orb_of_dragonkind_digs_for_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[ORB_OF_DRAGONKIND])
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                BLACK_DRAGON,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let orb = s.find_on_battlefield(P0, &ORB_OF_DRAGONKIND).unwrap();
    let i = ability_index(&s, orb, "Look at the top seven");
    let s = resolve_top(&activate(&s, P0, orb, i, vec![], Payment::from_pool()).unwrap());
    let dragon = s.player(P0).library[2];
    let s = settle(&choose(&s, P0, vec![dragon]));
    assert!(s.find_in_hand(P0, &BLACK_DRAGON).is_some());
    assert_eq!(s.player(P0).library.len(), 7);
    assert!(s.find_in_graveyard(P0, &ORB_OF_DRAGONKIND).is_some());
}

/// "Add two mana in any combination of colors": two different colors at once.
#[test]
fn orb_of_dragonkind_adds_two_mana_in_any_combination_of_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[ORB_OF_DRAGONKIND])
        .hand(P0, &[ETERNAL_DRAGON])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let orb = s.find_on_battlefield(P0, &ORB_OF_DRAGONKIND).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::ManaCombination {
        source: orb,
        ability: 0,
        mana: vec![ManaType::Black, ManaType::Green],
    }];
    let s = activate(&s, P0, orb, 0, vec![], payment).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    // A Dragon card in hand isn't a Dragon (109.2).
    let dragon = s.find_in_hand(P0, &ETERNAL_DRAGON).unwrap();
    let cycling = ability_index(&s, dragon, "ycling");
    assert!(activate(&s, P0, dragon, cycling, vec![], Payment::from_pool()).is_err());
}

// ----- Plundering Barbarian --------------------------------------------------------------

#[test]
fn plundering_barbarian_smashes_an_artifact_or_makes_a_treasure() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PLUNDERING_BARBARIAN])
            .battlefield(P1, &[ORNITHOPTER])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &PLUNDERING_BARBARIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s1 = option(&s1, P0, 0);
    let s1 = settle(&choose_targets(&s1, P0, vec![Target::Object(thopter)]));
    assert!(s1.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let s2 = resolve_top(&cast(
        &build(),
        P0,
        &PLUNDERING_BARBARIAN,
        vec![],
        Payment::from_pool(),
    ));
    let s2 = settle(&option(&s2, P0, 1));
    assert_eq!(count_named(&s2, P0, "Treasure Token"), 1);
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

// ----- Price of Loyalty ------------------------------------------------------------------

#[test]
fn price_of_loyalty_steals_and_pumps_with_treasure_mana() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PRICE_OF_LOYALTY])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .permanent(P0, treasure())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let with = settle(&cast(
        &s,
        P0,
        &PRICE_OF_LOYALTY,
        vec![Target::Object(bears)],
        pay_with_treasure(treasure, ManaType::Red, &lands[..2]),
    ));
    assert_eq!(with.object(bears).unwrap().controller, P0);
    assert!(with.has_keyword(bears, Keyword::Haste));
    assert_eq!(with.power(bears), Some(4));
    let without = settle(&cast(
        &s,
        P0,
        &PRICE_OF_LOYALTY,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    assert_eq!(without.power(bears), Some(2));
}

// ----- Red Dragon ------------------------------------------------------------------------

#[test]
fn red_dragon_burns_each_opponent_for_four() {
    let s = Scenario::new()
        .hand(P0, &[RED_DRAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = settle(&cast(&s, P0, &RED_DRAGON, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 16);
    let d = s.find_on_battlefield(P0, &RED_DRAGON).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying));
}

// ----- Rust Monster ----------------------------------------------------------------------

#[test]
fn rust_monster_sacrifices_artifacts_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[RUST_MONSTER, ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let m = s.find_on_battlefield(P0, &RUST_MONSTER).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(m, Keyword::FirstStrike));
    let i = ability_index(&s, m, "Sacrifice an artifact");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, m, i, vec![], sac(bears)).is_err(),
        "an artifact"
    );
    let s = settle(&activate(&s, P0, m, i, vec![], sac(thopter)).unwrap());
    assert_eq!(s.power(m), Some(4));
}

// ----- Unexpected Windfall ---------------------------------------------------------------

#[test]
fn unexpected_windfall_discards_draws_two_and_makes_two_treasures() {
    let s = Scenario::new()
        .hand(P0, &[UNEXPECTED_WINDFALL, ISLAND])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 4)
        .build();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let card = s.find_in_hand(P0, &UNEXPECTED_WINDFALL).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

// ----- Valor Singer ----------------------------------------------------------------------

#[test]
fn valor_singer_pumps_a_creature_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[VALOR_SINGER, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::TriggerTargets { .. }))
            || n.turn.step == Step::BeginningOfCombat && !n.stack.is_empty()
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(3));
}

// ----- Xorn ------------------------------------------------------------------------------

#[test]
fn xorn_adds_a_treasure_to_every_treasure_creation() {
    let s = Scenario::new()
        .battlefield(P0, &[XORN])
        .hand(P0, &[IMPROVISED_WEAPONRY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IMPROVISED_WEAPONRY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

// ----- You Come to the Gnoll Camp --------------------------------------------------------

#[test]
fn you_come_to_the_gnoll_camp_stops_blockers_or_pumps() {
    let build = || {
        Scenario::new()
            .hand(P0, &[YOU_COME_TO_THE_GNOLL_CAMP])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &YOU_COME_TO_THE_GNOLL_CAMP).unwrap();
    let cast_mode = |s: &GameState, mode: usize, t: Vec<Target>| {
        settle(&act(
            s,
            GameAction::cast(P0, card)
                .mode(Some(mode))
                .targets(t)
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    let pumped = cast_mode(&s, 1, vec![Target::Object(bears)]);
    assert_eq!(
        (pumped.power(bears), pumped.toughness(bears)),
        (Some(5), Some(3))
    );
    let blocked = cast_mode(&s, 0, vec![Target::Object(giant)]);
    let blocked = advance_until(&blocked, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let blocked = attack(&blocked, P0, &[bears], P1);
    let blocked = advance_until(&blocked, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block(&blocked, P1, giant, bears).is_err());
}

// ----- You Find Some Prisoners -----------------------------------------------------------

#[test]
fn you_find_some_prisoners_destroys_an_artifact_or_steals_a_card() {
    let build = || {
        Scenario::new()
            .hand(P0, &[YOU_FIND_SOME_PRISONERS])
            .battlefield(P1, &[ORNITHOPTER])
            .library(P1, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &YOU_FIND_SOME_PRISONERS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let cast_mode = |s: &GameState, mode: usize, t: Vec<Target>| {
        act(
            s,
            GameAction::cast(P0, card)
                .mode(Some(mode))
                .targets(t)
                .payment(Payment::from_pool())
                .build(),
        )
    };
    let destroyed = settle(&cast_mode(&s, 0, vec![Target::Object(thopter)]));
    assert!(destroyed.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let s = resolve_top(&cast_mode(&s, 1, vec![Target::Player(P1)]));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    let island = exiled(&s, &ISLAND);
    let s = settle(&choose(&s, P0, vec![island]));
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

// ----- You See a Pair of Goblins ---------------------------------------------------------

#[test]
fn you_see_a_pair_of_goblins_pumps_or_makes_two_goblins() {
    let build = || {
        Scenario::new()
            .hand(P0, &[YOU_SEE_A_PAIR_OF_GOBLINS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &YOU_SEE_A_PAIR_OF_GOBLINS).unwrap();
    let cast_mode = |s: &GameState, mode: usize| {
        settle(&act(
            s,
            GameAction::cast(P0, card)
                .mode(Some(mode))
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    assert_eq!(cast_mode(&s, 0).power(bears), Some(4));
    assert_eq!(count_named(&cast_mode(&s, 1), P0, "Goblin Token"), 2);
}

// ----- Zariel, Archduke of Avernus -------------------------------------------------------

#[test]
fn zariel_pumps_makes_devils_and_gets_an_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[ZARIEL_ARCHDUKE_OF_AVERNUS, GRIZZLY_BEARS])
        .build();
    let z = s
        .find_on_battlefield(P0, &ZARIEL_ARCHDUKE_OF_AVERNUS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plus = ability_index(&s, z, "gain haste");
    let pumped = settle(&activate(&s, P0, z, plus, vec![], Payment::default()).unwrap());
    assert_eq!(pumped.power(bears), Some(3));
    assert!(pumped.has_keyword(bears, Keyword::Haste));
    let zero = ability_index(&s, z, "Devil");
    let devil = settle(&activate(&s, P0, z, zero, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&devil, P0, "Devil Token"), 1);
}

#[test]
fn zariel_emblem_adds_a_combat_phase_and_untaps_a_creature() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ZARIEL_ARCHDUKE_OF_AVERNUS, GRIZZLY_BEARS])
        .build();
    let z = s
        .find_on_battlefield(P0, &ZARIEL_ARCHDUKE_OF_AVERNUS)
        .unwrap();
    s.object_mut(z)
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 6);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, z, "emblem");
    let s = settle(&activate(&s, P0, z, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::EndOfCombat && !n.stack.is_empty()
            || matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(!s.object(bears).unwrap().tapped, "untapped");
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1, "an additional combat phase this turn");
}

// ----- Critical Hit ----------------------------------------------------------------------

/// Critical Hit: double strike; a natural 20 returns it from the graveyard.
#[test]
fn critical_hit_returns_on_a_natural_twenty() {
    let roller = CardDefinition::sorcery(OracleId::new("test-roll"), "Test Roll", "{0}")
        .spell(vec![], Effect::roll_die(20, vec![]));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CRITICAL_HIT])
        .card_in_hand(P0, roller)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRITICAL_HIT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s.find_in_graveyard(P0, &CRITICAL_HIT).is_some());
    let seed = (0..100_000u64)
        .find(|seed| mtg_engine::rng::Rng::new(*seed).below(20) == 19)
        .unwrap();
    let mut s = s;
    s.rng = mtg_engine::rng::Rng::new(seed);
    let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CRITICAL_HIT).is_some());
}

// ----- Dice and pack tactics (red) -------------------------------------------------------

use mtg_engine::rng::Rng;

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

fn roller() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-roll"), "Test Roll", "{0}")
        .spell(vec![], Effect::roll_die(20, vec![]))
}

/// Casts the test roller after rigging the dice, resolving everything.
fn roll_d20(s: &GameState, naturals: &[u64]) -> GameState {
    let s = rigged(s, naturals);
    let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
    let mut s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Battle Cry Goblin: {1}{R} gives the Goblins you control +1/+0 and haste
/// (not other creatures, not the opponent's).
#[test]
fn battle_cry_goblin_pumps_goblins() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BATTLE_CRY_GOBLIN, HOBGOBLIN_BANDIT_LORD, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HOBGOBLIN_BANDIT_LORD])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bcg = s.find_on_battlefield(P0, &BATTLE_CRY_GOBLIN).unwrap();
    let lord = s.find_on_battlefield(P0, &HOBGOBLIN_BANDIT_LORD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HOBGOBLIN_BANDIT_LORD).unwrap();
    let before = (s.power(bcg), s.power(lord), s.power(bears), s.power(theirs));
    let i = ability_index(&s, bcg, "Goblins you control get");
    let s = resolve_top(&activate(&s, P0, bcg, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bcg), Some(before.0.unwrap() + 1));
    assert_eq!(s.power(lord), Some(before.1.unwrap() + 1));
    assert!(s.has_keyword(lord, Keyword::Haste));
    assert_eq!(s.power(bears), before.2);
    assert_eq!(s.power(theirs), before.3);
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

/// Battle Cry Goblin: pack tactics makes a tapped and attacking Goblin only
/// with total attacking power 6 or more.
#[test]
fn battle_cry_goblin_pack_tactics() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BATTLE_CRY_GOBLIN])
            .battlefield(P0, others)
            .build()
    };
    let go = |s: &GameState| {
        let mut ids = vec![s.find_on_battlefield(P0, &BATTLE_CRY_GOBLIN).unwrap()];
        for c in [HILL_GIANT, GRIZZLY_BEARS] {
            ids.extend(s.find_on_battlefield(P0, &c));
        }
        let s = attack(s, P0, &ids, P1);
        let mut s = s;
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
        s
    };
    let big = go(&build(&[HILL_GIANT, GRIZZLY_BEARS]));
    let tokens: Vec<_> =
        big.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::GOBLIN_1_1_RED);
    assert_eq!(tokens.len(), 1, "2 + 3 + 2 = 7");
    assert!(big.object(tokens[0]).unwrap().tapped);
    assert!(big.object(tokens[0]).unwrap().is_attacking());
    let small = go(&build(&[GRIZZLY_BEARS]));
    assert!(
        small
            .find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::GOBLIN_1_1_RED)
            .is_empty()
    );
}

/// Brazen Dwarf: damages each opponent when you roll, not when they do.
#[test]
fn brazen_dwarf_pings_when_you_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAZEN_DWARF])
        .card_in_hand(P0, roller())
        .build();
    let after = roll_d20(&s, &[7]);
    assert_eq!(after.player(P1).life, 19);
    assert_eq!(after.player(P0).life, 20);
    let theirs = Scenario::new()
        .battlefield(P0, &[BRAZEN_DWARF])
        .card_in_hand(P1, roller())
        .active_player(P1)
        .build();
    let rigged = rigged(&theirs, &[7]);
    let card = rigged.find_in_hand_named(P1, "Test Roll").unwrap();
    let after = resolve_top(&cast_from(&rigged, P1, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(after.player(P1).life, 20);
    assert_eq!(after.player(P0).life, 20);
}

/// Barbarian Class: level 1 rolls an extra die and keeps the higher; level 2
/// pumps a creature with menace on each roll; level 3 gives haste.
#[test]
fn barbarian_class_levels() {
    let s = Scenario::new()
        .battlefield(P0, &[BARBARIAN_CLASS, GRIZZLY_BEARS])
        .card_in_hand(P0, roller())
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let class = s.find_on_battlefield(P0, &BARBARIAN_CLASS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Level 1: two dice, the higher counts.
    let rolled = roll_d20(&s, &[3, 17]);
    let naturals: Vec<u32> = rolled
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled { natural, .. } => Some(*natural),
            _ => None,
        })
        .collect();
    assert_eq!(naturals, vec![17]);
    assert!(!s.has_keyword(bears, Keyword::Haste));
    let l2 = ability_index(&s, class, "Level 2");
    let l3 = ability_index(&s, class, "Level 3");
    assert!(
        activate(&s, P0, class, l3, vec![], Payment::from_pool()).is_err(),
        "level 2 first"
    );
    let s = resolve_top(&activate(&s, P0, class, l2, vec![], Payment::from_pool()).unwrap());
    // Level 2: a roll pumps the target creature.
    let rigged = rigged(&s, &[3, 17]);
    let card = rigged.find_in_hand_named(P0, "Test Roll").unwrap();
    let cast = cast_from(&rigged, P0, card, vec![], Payment::from_pool()).unwrap();
    let cast = resolve_top(&cast);
    assert!(matches!(
        cast.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let cast = choose_targets(&cast, P0, vec![Target::Object(bears)]);
    let cast = resolve_top(&cast);
    assert_eq!(cast.power(bears), Some(4));
    assert!(cast.has_keyword(bears, Keyword::Menace));
    // Level 3: haste.
    let s = resolve_top(&activate(&s, P0, class, l3, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste));
}

// ===========================================================================================
// Cards with dice, pack tactics and dungeons (collector numbers 136-171)

/// A seed whose first d20 rolls are `naturals`, in order.
fn seed(naturals: &[u64]) -> u64 {
    (0..100_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed")
}

/// The game's dice will roll `naturals`.
fn rig(s: &GameState, naturals: &[u64]) -> GameState {
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed(naturals));
    s
}

fn rolls(s: &GameState) -> Vec<u32> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DieRolled { natural, .. } => Some(*natural),
            _ => None,
        })
        .collect()
}

fn exiled_cards(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
        .collect()
}

/// Chooses Lost Mine of Phandelver if a dungeon is asked for.
fn lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(s, P0, targets)
}

fn is_attacking(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().is_attacking()
}

// ----- Chaos Channeler -------------------------------------------------------------------

/// Chaos Channeler: attacking rolls a d20 and exiles that table's number of
/// cards from the top; they can be played this turn.
#[test]
fn chaos_channeler_exiles_one_two_or_three_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHAOS_CHANNELER])
        .library(P0, &[LIGHTNING_BOLT, SHOCK, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let channeler = s.find_on_battlefield(P0, &CHAOS_CHANNELER).unwrap();
    let attacked = attack(&s, P0, &[channeler], P1);
    for (natural, exiled) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 3)] {
        let after = resolve_top(&rig(&attacked, &[natural]));
        assert_eq!(exiled_cards(&after, P0).len(), exiled, "natural {natural}");
        assert_eq!(after.players[0].library.len(), 4 - exiled);
    }
    // The exiled Lightning Bolt may be cast this turn.
    let after = resolve_top(&rig(&attacked, &[5]));
    let bolt = after.exile.iter().copied().next().unwrap();
    let cast = cast_from(
        &after,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(cast.is_ok(), "may play the exiled card");
}

// ----- Delina, Wild Mage -----------------------------------------------------------------

fn delina_attack() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DELINA_WILD_MAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let delina = s.find_on_battlefield(P0, &DELINA_WILD_MAGE).unwrap();
    attack(&s, P0, &[delina], P1)
}

/// Delina: a roll of 1-14 makes one tapped and attacking token copy of the
/// target, which is exiled at end of combat; the target must be a creature
/// you control.
#[test]
fn delina_copies_the_target_attacking() {
    let s = delina_attack();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    let s = resolve_top(&rig(&s, &[14]));
    assert!(s.pending.is_none(), "no roll again on 14");
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 2);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears" && o.card.is_token)
        .map(|o| o.id)
        .expect("a token");
    assert!(is_attacking(&s, token));
    assert!(s.object(token).unwrap().tapped);
    // At end of combat the token is exiled.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 1);
}

/// Delina: a roll of 15-20 makes a token and may roll again (706.3c), each
/// roll that lands in the table making another.
#[test]
fn delina_may_roll_again_on_fifteen_or_more() {
    let s = delina_attack();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    let rolled = resolve_top(&rig(&s, &[15, 3]));
    assert_eq!(
        count_named(&rolled, P0, "Grizzly Bears"),
        2,
        "one token so far"
    );
    let again = option(&rolled, P0, 1);
    assert_eq!(rolls(&again), vec![15, 3]);
    assert_eq!(
        count_named(&again, P0, "Grizzly Bears"),
        3,
        "a 3 makes another"
    );
    assert!(again.pending.is_none());
    let stop = option(&rolled, P0, 0);
    assert_eq!(count_named(&stop, P0, "Grizzly Bears"), 2);
    // Rolling a second 15+ offers the roll again once more.
    let rolled = resolve_top(&rig(&s, &[20, 18]));
    let again = option(&rolled, P0, 1);
    assert!(again.pending.is_some(), "may roll again after a second 15+");
}

/// Delina copying herself: the token isn't legendary (no legend rule).
#[test]
fn delina_s_copy_of_herself_is_not_legendary() {
    let s = delina_attack();
    let delina = s.find_on_battlefield(P0, &DELINA_WILD_MAGE).unwrap();
    let s = answer_targets(&s, vec![Target::Object(delina)]);
    let s = resolve_top(&rig(&s, &[1]));
    assert_eq!(count_named(&s, P0, "Delina, Wild Mage"), 2);
    assert!(s.pending.is_none(), "no legend rule choice");
    let token = s
        .permanents()
        .find(|o| o.card.name == "Delina, Wild Mage" && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert!(
        !s.characteristics(token)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
}

// ----- Earth-Cult Elemental --------------------------------------------------------------

fn earth_cult(naturals: &[u64]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[EARTH_CULT_ELEMENTAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTH_CULT_ELEMENTAL,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&rig(&s, naturals))
}

/// Earth-Cult Elemental: 1-9 each player sacrifices a permanent of their choice.
#[test]
fn earth_cult_elemental_low_roll_makes_everyone_sacrifice() {
    let s = earth_cult(&[4]);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let forest = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert!(s.find_on_battlefield(P0, &EARTH_CULT_ELEMENTAL).is_some());
}

/// 10-19: only each opponent sacrifices.
#[test]
fn earth_cult_elemental_mid_roll_makes_opponents_sacrifice_one() {
    let s = earth_cult(&[15]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
}

/// 20: each opponent sacrifices two.
#[test]
fn earth_cult_elemental_natural_twenty_makes_opponents_sacrifice_two() {
    let s = earth_cult(&[20]);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P1, vec![giant, forest]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Farideh's Fireball ----------------------------------------------------------------

fn fireball_scenario() -> GameState {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-pw"), "Test Walker", "{0}", "Test", 3);
    Scenario::new()
        .hand(P0, &[FARIDEHS_FIREBALL])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, walker)
        .mana(P0, ManaType::Red, 5)
        .build()
}

/// Farideh's Fireball: 5 damage to the creature, then a roll: 1-9 two damage
/// to each player, 10-20 two damage to each opponent.
#[test]
fn faridehs_fireball_damages_the_target_and_rolls() {
    let s = fireball_scenario();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cast_it = |naturals: &[u64]| {
        let c = cast(
            &s,
            P0,
            &FARIDEHS_FIREBALL,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        );
        resolve_top(&rig(&c, naturals))
    };
    let low = cast_it(&[9]);
    assert!(low.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!((low.players[0].life, low.players[1].life), (18, 18));
    let high = cast_it(&[10]);
    assert!(high.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!((high.players[0].life, high.players[1].life), (20, 18));
}

/// It can target a planeswalker, but not a player.
#[test]
fn faridehs_fireball_targets_planeswalkers_not_players() {
    let s = fireball_scenario();
    let walker = s
        .permanents()
        .find(|o| o.card.name == "Test Walker")
        .unwrap()
        .id;
    assert!(
        try_cast(
            &s,
            P0,
            &FARIDEHS_FIREBALL,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = cast(
        &s,
        P0,
        &FARIDEHS_FIREBALL,
        vec![Target::Object(walker)],
        Payment::from_pool(),
    );
    let after = resolve_top(&rig(&c, &[12]));
    assert!(after.permanents().all(|o| o.card.name != "Test Walker"));
    assert_eq!(after.players[1].life, 18);
}

// ----- Goblin Morningstar ----------------------------------------------------------------

/// Goblin Morningstar: entering rolls a d20 for a Goblin token, attached to
/// it on a 10 or more.
#[test]
fn goblin_morningstar_makes_a_goblin_and_attaches_on_ten_or_more() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_MORNINGSTAR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_MORNINGSTAR,
        vec![],
        Payment::from_pool(),
    ));
    for (natural, attached) in [(9, false), (10, true)] {
        let after = resolve_top(&rig(&c, &[natural]));
        let star = after.find_on_battlefield(P0, &GOBLIN_MORNINGSTAR).unwrap();
        let goblin = after
            .permanents()
            .find(|o| o.card.name == "Goblin Token")
            .map(|o| o.id)
            .expect("a Goblin token");
        assert_eq!(after.object(star).unwrap().attached_to.is_some(), attached);
        if attached {
            assert_eq!(after.object(star).unwrap().attached_to, Some(goblin));
            assert_eq!(after.power(goblin), Some(2));
            assert!(after.has_keyword(goblin, Keyword::Trample));
        } else {
            assert_eq!(after.power(goblin), Some(1));
        }
    }
}

/// Equip {1}{R}: +1/+0 and trample.
#[test]
fn goblin_morningstar_equips_for_one_red() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_MORNINGSTAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let star = s.find_on_battlefield(P0, &GOBLIN_MORNINGSTAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, star, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            star,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- Hoarding Ogre ---------------------------------------------------------------------

/// Hoarding Ogre: attacking rolls for one, two or three Treasures.
#[test]
fn hoarding_ogre_makes_one_two_or_three_treasures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HOARDING_OGRE])
        .build();
    let ogre = s.find_on_battlefield(P0, &HOARDING_OGRE).unwrap();
    let attacked = attack(&s, P0, &[ogre], P1);
    for (natural, treasures) in [(9, 1), (10, 2), (19, 2), (20, 3)] {
        let after = resolve_top(&rig(&attacked, &[natural]));
        assert_eq!(
            count_named(&after, P0, "Treasure Token"),
            treasures,
            "natural {natural}"
        );
    }
}

// ----- Pack tactics: Hobgoblin Captain, Minion of the Mighty, Tiger-Tribe Hunter ---------

/// Hobgoblin Captain: first strike only if the attackers' total power is 6.
#[test]
fn hobgoblin_captain_gains_first_strike_with_pack_tactics() {
    let attack_with = |others: &[OracleId]| {
        let mut cards = vec![HOBGOBLIN_CAPTAIN];
        cards.extend_from_slice(others);
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .build();
        let ids: Vec<ObjectId> = cards
            .iter()
            .map(|c| s.find_on_battlefield(P0, c).unwrap())
            .collect();
        let s = settle(&attack(&s, P0, &ids, P1));
        (s.has_keyword(ids[0], Keyword::FirstStrike), s)
    };
    assert!(attack_with(&[HILL_GIANT]).0, "3 + 3 power");
    assert!(!attack_with(&[GRIZZLY_BEARS]).0, "3 + 2 power");
    assert!(!attack_with(&[]).0, "3 power");
}

/// Minion of the Mighty: with 6 power attacking, a Dragon card from hand may
/// enter tapped and attacking; only Dragon creature cards are offered.
#[test]
fn minion_of_the_mighty_puts_a_dragon_into_the_attack() {
    let build = |others: &[OracleId]| {
        let mut cards = vec![MINION_OF_THE_MIGHTY];
        cards.extend_from_slice(others);
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .hand(P0, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
            .build();
        let ids: Vec<ObjectId> = cards
            .iter()
            .map(|c| s.find_on_battlefield(P0, c).unwrap())
            .collect();
        attack(&s, P0, &ids, P1)
    };
    let s = build(&[HILL_GIANT, HULKING_BUGBEAR]);
    let s = resolve_top(&s);
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a Dragon creature card"
    );
    let put = choose(&s, P0, vec![dragon]);
    let on = put
        .find_on_battlefield(P0, &SHIVAN_DRAGON)
        .expect("the Dragon");
    assert!(put.object(on).unwrap().tapped);
    assert!(is_attacking(&put, on));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &SHIVAN_DRAGON).is_none());
    // Not enough power: no trigger.
    let weak = build(&[GRIZZLY_BEARS]);
    assert!(weak.stack.is_empty() && weak.pending.is_none());
}

/// Tiger-Tribe Hunter: sacrifice another creature, then damage equal to its
/// power to target creature.
#[test]
fn tiger_tribe_hunter_sacrifices_for_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TIGER_TRIBE_HUNTER, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let hunter = s.find_on_battlefield(P0, &TIGER_TRIBE_HUNTER).unwrap();
    let mine = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[hunter, mine], P1));
    assert!(
        apply(
            &attacked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![hunter]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    // Declining does nothing.
    let declined = choose(&attacked, P0, vec![]);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    assert!(declined.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // Sacrificing the 3-power Giant deals 3 to the target.
    let sacrificed = choose(&attacked, P0, vec![mine]);
    let s = settle(&answer_targets(&sacrificed, vec![Target::Object(theirs)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "3 damage kills the Giant"
    );
}

/// Tiger-Tribe Hunter alone (4 power): no pack tactics.
#[test]
fn tiger_tribe_hunter_needs_six_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TIGER_TRIBE_HUNTER, GRIZZLY_BEARS])
        .build();
    let hunter = s.find_on_battlefield(P0, &TIGER_TRIBE_HUNTER).unwrap();
    let s = attack(&s, P0, &[hunter], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Kick in the Door ------------------------------------------------------------------

/// Kick in the Door: counter, haste, can't be blocked by Walls, venture.
#[test]
fn kick_in_the_door_pumps_ventures_and_evades_walls() {
    let s = Scenario::new()
        .hand(P0, &[KICK_IN_THE_DOOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_BRAMBLES, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &KICK_IN_THE_DOOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = lost_mine(&resolve_top(&s));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    let view = queries::dungeon_view(&s, P0).expect("a dungeon");
    assert_eq!(view.rooms[view.room as usize].name, "Cave Entrance");
    let s = keep_all(&resolve_top(&s));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let wall = s.find_on_battlefield(P1, &WALL_OF_BRAMBLES).unwrap();
    let other = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(block(&s, P1, wall, bears).is_err(), "not by a Wall");
    assert!(block(&s, P1, other, bears).is_ok(), "by another creature");
}

// ----- Zalto, Fire Giant Duke ------------------------------------------------------------

/// Zalto: being dealt damage ventures into the dungeon.
#[test]
fn zalto_ventures_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ZALTO_FIRE_GIANT_DUKE])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let zalto = s.find_on_battlefield(P0, &ZALTO_FIRE_GIANT_DUKE).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(zalto)],
        Payment::from_pool(),
    );
    let s = lost_mine(&resolve_top(&resolve_top(&s)));
    let view = queries::dungeon_view(&s, P0).expect("a dungeon");
    assert_eq!(view.rooms[view.room as usize].name, "Cave Entrance");
    assert!(s.find_on_battlefield(P0, &ZALTO_FIRE_GIANT_DUKE).is_some());
}

// ----- Wish ------------------------------------------------------------------------------

/// Wish: "You may play a card you own from outside the game this turn"
/// (rules 400.11b, 601.3): one card, with its costs paid; a land is the
/// turn's land play.
#[test]
fn wish_plays_one_card_from_outside_the_game() {
    let s = Scenario::new()
        .hand(P0, &[WISH])
        .sideboard(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WISH, vec![], Payment::from_pool()));
    let s = act(
        &s,
        GameAction::cast(P0, CardToPlay::outside(0))
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    // Only one card: the Forest stays outside the game.
    let land = GameAction::play_land(P0, CardToPlay::outside(0)).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Wish lets a land be played from outside the game, and only this turn.
#[test]
fn wish_plays_a_land_this_turn_only() {
    let s = Scenario::new()
        .hand(P0, &[WISH])
        .sideboard(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let s = resolve_top(&cast(&s, P0, &WISH, vec![], Payment::from_pool()));
    let land = GameAction::play_land(P0, CardToPlay::outside(0)).build();
    let played = act(&s, land.clone());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(played.lands_played_this_turn(P0), 1);
    let next_turn = advance_until(&s, |s| s.turn.number == 3);
    assert!(apply(&next_turn, land, &ApplyFlags::NONE).is_err());
}

/// Flameskull: it can't block; when it dies it's exiled with the top card,
/// and one of the two may be played until the end of your next turn.
#[test]
fn flameskull_rejuvenates_one_of_two_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMESKULL])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SHOCK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 6)
        .build();
    let skull = s.find_on_battlefield(P0, &FLAMESKULL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skull)],
        Payment::from_pool(),
    ));
    let (skull, shock) = (exiled(&s, &FLAMESKULL), exiled(&s, &SHOCK));
    let face = || vec![Target::Player(P1)];
    // Playing either ends the permission for the other.
    let again = settle(&cast_from(&s, P0, skull, vec![], Payment::from_pool()).unwrap());
    assert!(again.find_on_battlefield(P0, &FLAMESKULL).is_some());
    assert!(cast_from(&again, P0, shock, face(), Payment::from_pool()).is_err());
    let shocked = settle(&cast_from(&s, P0, shock, face(), Payment::from_pool()).unwrap());
    assert!(cast_from(&shocked, P0, skull, vec![], Payment::from_pool()).is_err());
    // Still playable on your next turn, not the one after.
    let later = |turn: u32| {
        let s = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        });
        let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
        cast_from(&s, P0, skull, vec![], Payment::from_pool()).is_ok()
    };
    assert!(later(3));
    assert!(!later(5));
}

/// Flameskull: if it has left the graveyard as the ability resolves,
/// nothing is exiled from the library.
#[test]
fn flameskull_that_left_the_graveyard_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMESKULL])
        .battlefield(P1, &[TORMODS_CRYPT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skull = s.find_on_battlefield(P0, &FLAMESKULL).unwrap();
    let crypt = s.find_on_battlefield(P1, &TORMODS_CRYPT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skull)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, crypt, "graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(find_in_library(&s, P0, &SHOCK).is_some());
}

/// Meteor Swarm: 8 damage among exactly X different creatures and
/// planeswalkers, each getting some.
#[test]
fn meteor_swarm_divides_eight_among_x_targets() {
    let s = Scenario::new()
        .hand(P0, &[METEOR_SWARM])
        .battlefield(P1, &[GIANT_SPIDER, GRIZZLY_BEARS, BEAR_CUB]);
    let s = pool_for(s, P0, "{2}{R}{R}{R}").build();
    let at = |card| Target::Object(s.find_on_battlefield(P1, card).unwrap());
    let (spider, bears, cub) = (at(&GIANT_SPIDER), at(&GRIZZLY_BEARS), at(&BEAR_CUB));
    let swarm = s.find_in_hand(P0, &METEOR_SWARM).unwrap();
    let cast = |x: u32, shares: &[(Target, usize)]| {
        let targets = shares
            .iter()
            .flat_map(|(t, n)| std::iter::repeat_n(*t, *n))
            .collect();
        apply(
            &s,
            GameAction::cast(P0, swarm)
                .x(x)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let query = queries::TargetQuery {
        source: Some(swarm),
        x: Some(2),
        ..Default::default()
    };
    let asked = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(asked[0].limit_label.as_deref(), Some("exactly 2 targets"));
    assert!(cast(2, &[(spider, 8)]).is_err());
    assert!(cast(2, &[(spider, 4), (bears, 2), (cub, 2)]).is_err());
    assert!(cast(2, &[(spider, 5), (bears, 2)]).is_err(), "all 8");
    assert!(cast(2, &[]).is_err());
    let done = resolve_top(&cast(2, &[(spider, 3), (bears, 5)]).unwrap());
    let Target::Object(spider) = spider else {
        unreachable!()
    };
    assert_eq!(damage_on(&done, spider), 3);
    assert!(done.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(done.find_on_battlefield(P1, &BEAR_CUB).is_some());
}
