//! Marvel's Spider-Man (SPM) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// +1/+1 counters on a permanent (SPM green tests).
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Every Forest `player` controls, as a payment.
fn forests(s: &GameState) -> Payment {
    Payment::tap(&s.find_all_on_battlefield(P0, &FOREST))
}

/// Passes until a trigger asks for targets, something is on the stack, or
/// the step is reached (SPM green tests).
fn until_trigger_or(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || !s.stack.is_empty()
            || s.turn.step == step
    })
}

/// Damage Control Crew: Repair returns a card with mana value 4 or greater
/// from your graveyard (not a smaller one); Impound exiles an artifact.
#[test]
fn damage_control_crew_repairs_or_impounds() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[WALL_OF_JUNK])
        .graveyard(P0, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[DAMAGE_CONTROL_CREW])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let s = resolve_top(&cast(&s, P0, &DAMAGE_CONTROL_CREW, vec![], forests(&s)));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));

    let repair = option(&s, P0, 0);
    assert!(
        apply(
            &repair,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let repair = resolve_top(&choose_targets(&repair, P0, vec![Target::Object(angel)]));
    assert!(repair.find_in_hand(P0, &SERRA_ANGEL).is_some());

    let impound = option(&s, P0, 1);
    let impound = resolve_top(&choose_targets(&impound, P0, vec![Target::Object(wall)]));
    assert!(impound.find_on_battlefield(P1, &WALL_OF_JUNK).is_none());
    assert_eq!(impound.exile.len(), 1);
}

/// Ezekiel Sims: at the beginning of combat on your turn, target Spider you
/// control gets +2/+2 (a non-Spider can't be targeted).
#[test]
fn ezekiel_sims_pumps_a_spider_at_combat() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EZEKIEL_SIMS_SPIDER_TOTEM, TREETOP_SNARESPINNER, BEAR_CUB],
        )
        .build();
    let ezekiel = s
        .find_on_battlefield(P0, &EZEKIEL_SIMS_SPIDER_TOTEM)
        .unwrap();
    assert!(s.has_keyword(ezekiel, Keyword::Reach));
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = until_trigger_or(&s, Step::DeclareAttackers);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let before = s.power(spider).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(spider)]));
    assert_eq!(s.power(spider), Some(before + 2));
}

/// Grow Extra Arms: +4/+4; costs {1} less when it targets a Spider.
#[test]
fn grow_extra_arms_is_cheaper_on_a_spider() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, TREETOP_SNARESPINNER, BEAR_CUB])
        .hand(P0, &[GROW_EXTRA_ARMS])
        .build();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GROW_EXTRA_ARMS,
            vec![Target::Object(bear)],
            forests(&s)
        )
        .is_err()
    );
    let before = s.power(spider).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROW_EXTRA_ARMS,
        vec![Target::Object(spider)],
        forests(&s),
    ));
    assert_eq!(s.power(spider), Some(before + 4));
}

/// Guy in the Chair: taps for any color; Web Support puts a +1/+1 counter
/// on a Spider, only as a sorcery.
#[test]
fn guy_in_the_chair_makes_mana_and_supports_a_spider() {
    let s = Scenario::new()
        .battlefield(P0, &[GUY_IN_THE_CHAIR, TREETOP_SNARESPINNER])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let guy = s.find_on_battlefield(P0, &GUY_IN_THE_CHAIR).unwrap();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let blue = activate_for_mana(&s, P0, guy, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.total(), 1);

    let support = ability_index(&s, guy, "Web Support");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            guy,
            support,
            vec![Target::Object(spider)],
            forests(&s),
        )
        .unwrap(),
    );
    assert_eq!(plus(&s2, spider), 1);

    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GUY_IN_THE_CHAIR, TREETOP_SNARESPINNER])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let guy = combat.find_on_battlefield(P0, &GUY_IN_THE_CHAIR).unwrap();
    let spider = combat
        .find_on_battlefield(P0, &TREETOP_SNARESPINNER)
        .unwrap();
    assert!(
        activate(
            &combat,
            P0,
            guy,
            support,
            vec![Target::Object(spider)],
            forests(&combat),
        )
        .is_err()
    );
}

/// Kapow!: a +1/+1 counter, then the creature fights.
#[test]
fn kapow_counters_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[KAPOW])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAPOW,
        vec![Target::Object(mine), Target::Object(theirs)],
        forests(&s),
    ));
    assert_eq!(plus(&s, mine), 1);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "3/3 survives 2"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Kraven's Cats: +2/+2 for {2}{G}, once each turn.
#[test]
fn kravens_cats_pump_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAVENS_CATS])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let cats = s.find_on_battlefield(P0, &KRAVENS_CATS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let pump = ability_index(&s, cats, "gets +2/+2");
    let s =
        resolve_top(&activate(&s, P0, cats, pump, vec![], Payment::tap(&forests[..3])).unwrap());
    assert_eq!(s.power(cats), Some(4));
    assert!(activate(&s, P0, cats, pump, vec![], Payment::tap(&forests[3..])).is_err());
}

/// Kraven's Last Hunt I: mill five, then deal damage equal to the greatest
/// power among creature cards in your graveyard to target creature.
#[test]
fn kravens_last_hunt_mills_then_deals_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, SHIVAN_DRAGON])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[KRAVENS_LAST_HUNT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &KRAVENS_LAST_HUNT, vec![], forests(&s)));
    // Chapter I on the stack; it mills, then the reflexive trigger targets.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage"
    );
}

/// Kraven's Last Hunt II pumps a creature you control; III returns a
/// creature card from your graveyard to your hand.
#[test]
fn kravens_last_hunt_later_chapters() {
    let chapter = |lore: u32| {
        Scenario::new()
            .turn(3)
            .battlefield(P0, &[KRAVENS_LAST_HUNT, BEAR_CUB])
            .counters(P0, &KRAVENS_LAST_HUNT, CounterKind::lore(), lore)
            .graveyard(P0, &[SERRA_ANGEL])
            .unknown_library(P0, 3)
            .step(Step::Draw)
            .build()
    };
    let s = chapter(0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = until_trigger_or(&s, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));

    let s = chapter(1);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = until_trigger_or(&s, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(
        s.find_in_graveyard(P0, &KRAVENS_LAST_HUNT).is_some(),
        "sacrificed after III"
    );
}

/// Lizard, Connors's Curse: up to one other target creature loses all
/// abilities and becomes a green 4/4 Lizard creature; the target may be
/// left out.
#[test]
fn lizard_connorss_curse_turns_a_creature_into_a_lizard() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIZARD_CONNORSS_CURSE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &LIZARD_CONNORSS_CURSE, vec![], forests(&s)));
    let lizard = s.find_on_battlefield(P0, &LIZARD_CONNORSS_CURSE).unwrap();
    assert!(s.has_keyword(lizard, Keyword::Trample));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));

    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.has_keyword(angel, Keyword::Flying));

    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Lizard".to_string()]);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

/// Lurking Lizards: a spell with mana value 4 or greater grows it; a
/// smaller one doesn't.
#[test]
fn lurking_lizards_grow_on_big_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LURKING_LIZARDS, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DAMAGE_CONTROL_CREW, KAPOW])
        .build();
    let lizards = s.find_on_battlefield(P0, &LURKING_LIZARDS).unwrap();
    assert!(s.has_keyword(lizards, Keyword::Trample));
    let big = cast(&s, P0, &DAMAGE_CONTROL_CREW, vec![], forests(&s));
    assert_eq!(big.stack.len(), 2);
    let big = resolve_top(&big);
    assert_eq!(plus(&big, lizards), 1);

    let small = Scenario::new().battlefield(P1, &[BEAR_CUB]).add_to(&s);
    let bear = small.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = small.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let small = cast(
        &small,
        P0,
        &KAPOW,
        vec![Target::Object(bear), Target::Object(theirs)],
        forests(&small),
    );
    assert_eq!(small.stack.len(), 1, "mana value 3: no trigger");
}

/// Miles Morales: enters putting a +1/+1 counter on each of up to two
/// target creatures; transforms as a sorcery.
#[test]
fn miles_morales_enters_with_counters_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MILES_MORALES_ULTIMATE_SPIDER_MAN])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MILES_MORALES_ULTIMATE_SPIDER_MAN,
        vec![],
        forests(&s),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(angel)],
    ));
    assert_eq!(plus(&s, bear), 1);
    assert_eq!(plus(&s, angel), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MILES_MORALES_ULTIMATE_SPIDER_MAN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let miles = s
        .find_on_battlefield(P0, &MILES_MORALES_ULTIMATE_SPIDER_MAN)
        .unwrap();
    let transform = ability_index(&s, miles, "Transform");
    let s = resolve_top(&activate(&s, P0, miles, transform, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, miles), "Ultimate Spider-Man");
    assert!(s.has_keyword(miles, Keyword::FirstStrike));
    assert!(s.has_keyword(miles, Keyword::Haste));
}

/// Ultimate Spider-Man: Camouflage adds a counter, hexproof and makes him
/// colorless; attacking doubles each kind of counter on each Spider and
/// legendary creature you control (not on others).
#[test]
fn ultimate_spider_man_camouflages_and_doubles_counters() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[MILES_MORALES_ULTIMATE_SPIDER_MAN])
        .battlefield(P0, &[TREETOP_SNARESPINNER, BEAR_CUB, FOREST, FOREST])
        .counters(P0, &TREETOP_SNARESPINNER, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let spidey = s
        .find_on_battlefield(P0, &MILES_MORALES_ULTIMATE_SPIDER_MAN)
        .unwrap();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let camo = ability_index(&s, spidey, "Camouflage");
    let s = resolve_top(&activate(&s, P0, spidey, camo, vec![], forests(&s)).unwrap());
    assert_eq!(plus(&s, spidey), 1);
    assert!(s.has_keyword(spidey, Keyword::Hexproof));
    assert!(s.characteristics(spidey).unwrap().colors.is_empty());

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[spidey], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, spidey), 2);
    assert_eq!(plus(&s, spider), 4);
    assert_eq!(plus(&s, bear), 1, "neither a Spider nor legendary");
}

/// Pictures of Spider-Man: look at five, take up to two creature cards,
/// the rest to the bottom; {1}, {T}, sacrifice: a Treasure.
#[test]
fn pictures_of_spider_man_finds_creatures_then_becomes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(
            P0,
            &[
                BEAR_CUB,
                FOREST,
                SERRA_ANGEL,
                LIGHTNING_BOLT,
                LLANOWAR_ELVES,
                ISLAND,
            ],
        )
        .hand(P0, &[PICTURES_OF_SPIDER_MAN])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PICTURES_OF_SPIDER_MAN,
        vec![],
        Payment::tap(&forests[..3]),
    ));
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    let angel = s.player(P0).library[2];
    let bolt = s.player(P0).library[3];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear, angel]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island"
    );

    let pictures = s.find_on_battlefield(P0, &PICTURES_OF_SPIDER_MAN).unwrap();
    let sac = ability_index(&s, pictures, "Create a Treasure");
    let s =
        resolve_top(&activate(&s, P0, pictures, sac, vec![], Payment::tap(&forests[3..])).unwrap());
    assert!(s.find_in_graveyard(P0, &PICTURES_OF_SPIDER_MAN).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Professional Wrestler: a Treasure as it enters; can't be blocked by more
/// than one creature.
#[test]
fn professional_wrestler_makes_treasure_and_takes_one_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[PROFESSIONAL_WRESTLER])
        .build();
    let s = resolve_top(&cast(&s, P0, &PROFESSIONAL_WRESTLER, vec![], forests(&s)));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());

    let s = Scenario::new()
        .battlefield(P0, &[PROFESSIONAL_WRESTLER])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let wrestler = s.find_on_battlefield(P0, &PROFESSIONAL_WRESTLER).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[wrestler], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let both = GameAction::declare_blockers(
        P1,
        bears
            .iter()
            .map(|b| BlockDeclaration {
                blocker: *b,
                attacker: wrestler,
            })
            .collect(),
    )
    .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
    block(&s, P1, bears[0], wrestler);
}

/// Radioactive Spider: reach, deathtouch; Fateful Bite sacrifices it to
/// find a Spider Hero card (a Spider that isn't a Hero won't do).
#[test]
fn radioactive_spider_finds_a_spider_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[RADIOACTIVE_SPIDER, FOREST, FOREST])
        .library(
            P0,
            &[FOREST, TREETOP_SNARESPINNER, SPIDER_MAN_BROOKLYN_VISIONARY],
        )
        .build();
    let spider = s.find_on_battlefield(P0, &RADIOACTIVE_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(s.has_keyword(spider, Keyword::Deathtouch));
    let bite = ability_index(&s, spider, "Fateful Bite");
    let s = resolve_top(&activate(&s, P0, spider, bite, vec![], forests(&s)).unwrap());
    assert!(s.find_in_graveyard(P0, &RADIOACTIVE_SPIDER).is_some());
    let snare = s.player(P0).library[1];
    let spidey = s.player(P0).library[2];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![snare]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![spidey]);
    assert!(s.find_in_hand(P0, &SPIDER_MAN_BROOKLYN_VISIONARY).is_some());
}

/// Sandman: power and toughness equal to your lands; can't be blocked by
/// power 2 or less.
#[test]
fn sandman_counts_lands_and_evades_small_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDMAN_SHIFTING_SCOUNDREL, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let sandman = s
        .find_on_battlefield(P0, &SANDMAN_SHIFTING_SCOUNDREL)
        .unwrap();
    assert_eq!((s.power(sandman), s.toughness(sandman)), (Some(3), Some(3)));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sandman], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: sandman
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    block(&s, P1, angel, sandman);
}

/// Sandman: from the graveyard, {3}{G}{G} returns him and target land card
/// to the battlefield tapped.
#[test]
fn sandman_returns_with_a_land_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[SANDMAN_SHIFTING_SCOUNDREL, ISLAND, BEAR_CUB])
        .build();
    let sandman = s
        .find_in_graveyard(P0, &SANDMAN_SHIFTING_SCOUNDREL)
        .unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let ret = ability_index(&s, sandman, "Return this card");
    assert!(
        activate(
            &s,
            P0,
            sandman,
            ret,
            vec![Target::Object(bear)],
            forests(&s)
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sandman,
            ret,
            vec![Target::Object(island)],
            forests(&s),
        )
        .unwrap(),
    );
    let sandman = s
        .find_on_battlefield(P0, &SANDMAN_SHIFTING_SCOUNDREL)
        .unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(sandman).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped);
    assert_eq!(s.power(sandman), Some(6));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Scout the City: Look Around mills three, may take a permanent card (not
/// an instant) and gains 3 life; Bring Down destroys a flier (not a
/// ground creature).
#[test]
fn scout_the_city_looks_around_or_brings_down() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST, ISLAND])
        .hand(P0, &[SCOUT_THE_CITY])
        .build();
    let look = resolve_top(&cast_mode(
        &s,
        P0,
        &SCOUT_THE_CITY,
        vec![],
        forests(&s),
        Some(0),
    ));
    assert_eq!(look.player(P0).library.len(), 1);
    let bolt = look.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let angel = look.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &look,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let look = choose(&look, P0, vec![angel]);
    assert!(look.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(look.player(P0).life, 23);

    let flier = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SCOUT_THE_CITY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bear)])
                .payment(forests(&s))
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let down = resolve_top(&cast_mode(
        &s,
        P0,
        &SCOUT_THE_CITY,
        vec![Target::Object(flier)],
        forests(&s),
        Some(1),
    ));
    assert!(down.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Spider-Ham: a Food as he enters; other animals of the listed types you
/// control get +1/+1, others don't.
#[test]
fn spider_ham_makes_food_and_pumps_animals() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, BEAR_CUB, TREETOP_SNARESPINNER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SPIDER_HAM_PETER_PORKER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let spider_power = s.power(spider).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_HAM_PETER_PORKER,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    let ham = s.find_on_battlefield(P0, &SPIDER_HAM_PETER_PORKER).unwrap();
    assert_eq!(s.power(ham), Some(2), "other");
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(spider), Some(spider_power + 1));
    assert_eq!(s.power(elves), Some(1));
    assert_eq!(s.power(theirs), Some(2));
}

/// Spider-Man, Brooklyn Visionary: web-slinging {2}{G}; enters fetching a
/// basic land tapped.
#[test]
fn spider_man_brooklyn_visionary_web_slings_and_fetches_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .hand(P0, &[SPIDER_MAN_BROOKLYN_VISIONARY])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SPIDER_MAN_BROOKLYN_VISIONARY).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bear)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..forests(&s)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    let island = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Island");
    let s = choose(&s, P0, vec![island.unwrap()]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
}

/// Spider-Rex: reach, trample, ward {2}.
#[test]
fn spider_rex_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_REX_DARING_DINO])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let rex = s.find_on_battlefield(P0, &SPIDER_REX_DARING_DINO).unwrap();
    assert!(s.has_keyword(rex, Keyword::Reach));
    assert!(s.has_keyword(rex, Keyword::Trample));
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(rex)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2, "Lightning Bolt and ward");
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "countered");
}

/// Spiders-Man: cast with web-slinging, you gain 3 life and make two
/// Spiders; cast normally, nothing.
#[test]
fn spiders_man_rewards_web_slinging() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SPIDERS_MAN_HEROIC_HORDE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let normal = resolve_top(&cast(
        &s,
        P0,
        &SPIDERS_MAN_HEROIC_HORDE,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert!(normal.stack.is_empty());
    assert_eq!(normal.player(P0).life, 20);

    let card = s.find_in_hand(P0, &SPIDERS_MAN_HEROIC_HORDE).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bear)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::tap(&forests)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let spiders = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.subtypes.contains(&"Spider".to_string()))
        .count();
    assert_eq!(spiders, 2);
}

/// Strength of Will: indestructible, and damage dealt to it becomes that
/// many +1/+1 counters.
#[test]
fn strength_of_will_turns_damage_into_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, BEAR_CUB])
        .hand(P0, &[STRENGTH_OF_WILL, LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRENGTH_OF_WILL,
        vec![Target::Object(bear)],
        forests(&s),
    ));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "the granted trigger");
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bear), 3);
}

/// Supportive Parents: tapping two untapped creatures you control (summoning
/// sick ones too) adds one mana of any color; one creature isn't enough.
#[test]
fn supportive_parents_tap_two_creatures_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPPORTIVE_PARENTS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let parents = s.find_on_battlefield(P0, &SUPPORTIVE_PARENTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let with = |tapped: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::activate(P0, parents, 0)
                .payment(Payment {
                    additional: vec![AdditionalCost::Tap(tapped)],
                    ..Payment::default()
                })
                .mana_choice(ManaType::Red)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(vec![bear]).is_err());
    let s = with(vec![parents, bear]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(s.object(bear).unwrap().tapped && s.object(parents).unwrap().tapped);
}

/// Terrific Team-Up: {2} cheaper with a permanent of mana value 4 or more;
/// one or two creatures get +1/+0 and each deal damage equal to their power
/// to the opponent's creature.
#[test]
fn terrific_team_up_two_creatures_gang_up() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TERRIFIC_TEAM_UP])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let targets = vec![
        Target::Object(bear),
        Target::Object(elves),
        Target::Object(angel),
    ];
    assert!(try_cast(&s, P0, &TERRIFIC_TEAM_UP, targets.clone(), forests(&s)).is_err());

    let s = Scenario::new().battlefield(P0, &[SHIVAN_DRAGON]).add_to(&s);
    let both = resolve_top(&cast(&s, P0, &TERRIFIC_TEAM_UP, targets, forests(&s)));
    assert_eq!(both.power(bear), Some(3));
    assert!(
        both.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "3 + 2"
    );

    let one = resolve_top(&cast(
        &s,
        P0,
        &TERRIFIC_TEAM_UP,
        vec![
            Target::Object(bear),
            Target::Unchosen,
            Target::Object(angel),
        ],
        forests(&s),
    ));
    let angel_now = one.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(one.object(angel_now).unwrap().damage, 3);
    assert_eq!(one.power(elves), Some(1));
}

/// Wall Crawl: a Spider token and 1 life per Spider; Spiders get +1/+1 and
/// can't be blocked by defenders.
#[test]
fn wall_crawl_makes_a_spider_and_empowers_spiders() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, TREETOP_SNARESPINNER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[WALL_OF_JUNK])
        .hand(P0, &[WALL_CRAWL])
        .build();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let power = s.power(spider).unwrap();
    let s = resolve_top(&cast(&s, P0, &WALL_CRAWL, vec![], forests(&s)));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "two Spiders");
    assert_eq!(s.power(spider), Some(power + 1));
    assert_eq!(s.power(bear), Some(2));

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[spider, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: wall,
                    attacker: spider
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    block(&s, P1, wall, bear);
}

/// Web of Life and Destiny: convoke; at the beginning of combat on your
/// turn, a creature card from the top five onto the battlefield.
#[test]
fn web_of_life_and_destiny_puts_a_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[WEB_OF_LIFE_AND_DESTINY])
        .library(
            P0,
            &[
                FOREST,
                SERRA_ANGEL,
                LIGHTNING_BOLT,
                ISLAND,
                FOREST,
                BEAR_CUB,
            ],
        )
        .build();
    let web = s.find_on_battlefield(P0, &WEB_OF_LIFE_AND_DESTINY).unwrap();
    assert!(s.has_keyword(web, Keyword::Convoke));
    let s = until_trigger_or(&s, Step::DeclareAttackers);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Bear Cub",
        "the rest went to the bottom"
    );
}
