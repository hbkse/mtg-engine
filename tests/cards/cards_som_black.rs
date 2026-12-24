//! Behaviour tests for the black Scars of Mirrodin (SOM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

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

fn sac(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Contagious Nim: infect: combat damage to a player is poison counters.
#[test]
fn contagious_nim_gives_poison_counters() {
    let s = Scenario::new().battlefield(P0, &[CONTAGIOUS_NIM]).build();
    let nim = s.find_on_battlefield(P0, &CONTAGIOUS_NIM).unwrap();
    assert!(s.has_keyword(nim, Keyword::Infect));
    let s = hit_unblocked(&s, nim);
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(s.player(P1).life, 20, "no life loss");
}

/// Blackcleave Goblin: haste and infect (rulings: infect deals -1/-1
/// counters to creatures, which stay).
#[test]
fn blackcleave_goblin_has_haste_and_infect() {
    let s = Scenario::new()
        .hand(P0, &[BLACKCLEAVE_GOBLIN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLACKCLEAVE_GOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    let goblin = s.find_on_battlefield(P0, &BLACKCLEAVE_GOBLIN).unwrap();
    assert!(s.has_keyword(goblin, Keyword::Haste));
    let s = hit_unblocked(&s, goblin);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Blackcleave Goblin blocked by a creature: it puts -1/-1 counters on it.
#[test]
fn infect_damage_to_a_creature_is_minus_one_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACKCLEAVE_GOBLIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let goblin = s.find_on_battlefield(P0, &BLACKCLEAVE_GOBLIN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[goblin], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, angel, goblin);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!(s.power(angel), Some(2));
}

/// Bleak Coven Vampires: "Metalcraft - When this creature enters, if you
/// control three or more artifacts, target player loses 4 life and you gain
/// 4 life."
#[test]
fn bleak_coven_vampires_drains_four_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[BLEAK_COVEN_VAMPIRES])
            .battlefield(P0, &mine)
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = resolve_top(&cast(
        &build(3),
        P0,
        &BLEAK_COVEN_VAMPIRES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
    let s = resolve_top(&cast(
        &build(2),
        P0,
        &BLEAK_COVEN_VAMPIRES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    assert_eq!(s.player(P1).life, 20);
}

/// Blistergrub: "Swampwalk. When this creature dies, each opponent loses 2
/// life."
#[test]
fn blistergrub_drains_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BLISTERGRUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let grub = s.find_on_battlefield(P0, &BLISTERGRUB).unwrap();
    assert!(s.has_keyword(grub, Keyword::Swampwalk));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(grub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Carnifex Demon: "This creature enters with two -1/-1 counters on it."
#[test]
fn carnifex_demon_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[CARNIFEX_DEMON])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CARNIFEX_DEMON, vec![], Payment::from_pool()));
    let demon = s.find_on_battlefield(P0, &CARNIFEX_DEMON).unwrap();
    assert_eq!(
        s.object(demon)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(4), Some(4)));
}

/// Carnifex Demon: "{B}, Remove a -1/-1 counter from this creature: Put a
/// -1/-1 counter on each other creature." Ruling: including yours, not the
/// Demon. Without a counter it can't be activated.
#[test]
fn carnifex_demon_spreads_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CARNIFEX_DEMON, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &CARNIFEX_DEMON, CounterKind::MinusOneMinusOne, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let demon = s.find_on_battlefield(P0, &CARNIFEX_DEMON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, demon, "Remove a -1/-1 counter");
    let s = resolve_top(&activate(&s, P0, demon, i, vec![], Payment::from_pool()).unwrap());
    let counters = |s: &GameState, id| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne)
    };
    assert_eq!(counters(&s, demon), 1);
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, angel), 1);
    let bare = Scenario::new()
        .battlefield(P0, &[CARNIFEX_DEMON])
        .mana(P0, ManaType::Black, 1)
        .build();
    let demon = bare.find_on_battlefield(P0, &CARNIFEX_DEMON).unwrap();
    assert!(activate(&bare, P0, demon, i, vec![], Payment::from_pool()).is_err());
}

/// Corrupted Harvester: "{B}, Sacrifice a creature: Regenerate this
/// creature."
#[test]
fn corrupted_harvester_regenerates_by_sacrificing_another() {
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPTED_HARVESTER, GRIZZLY_BEARS, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let harvester = s.find_on_battlefield(P0, &CORRUPTED_HARVESTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, harvester, "Regenerate");
    let mut pay = sac(bears);
    pay.additional = vec![AdditionalCost::Sacrifice(bears)];
    let s = resolve_top(&activate(&s, P0, harvester, i, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(harvester)],
        Payment::tap(&[mountain]),
    ));
    let harvester = s.find_on_battlefield(P0, &CORRUPTED_HARVESTER).unwrap();
    assert!(s.object(harvester).unwrap().tapped, "regenerated");
}

/// Corrupted Harvester ruling: sacrificing itself to pay doesn't
/// regenerate it.
#[test]
fn corrupted_harvester_sacrificing_itself_just_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPTED_HARVESTER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let harvester = s.find_on_battlefield(P0, &CORRUPTED_HARVESTER).unwrap();
    let i = ability_index(&s, harvester, "Regenerate");
    let s = settle(&activate(&s, P0, harvester, i, vec![], sac(harvester)).unwrap());
    assert!(s.find_on_battlefield(P0, &CORRUPTED_HARVESTER).is_none());
    assert!(s.find_in_graveyard(P0, &CORRUPTED_HARVESTER).is_some());
}

/// Dross Hopper: "Sacrifice a creature: This creature gains flying until
/// end of turn."
#[test]
fn dross_hopper_gains_flying_by_sacrificing_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_HOPPER, GRIZZLY_BEARS])
        .build();
    let hopper = s.find_on_battlefield(P0, &DROSS_HOPPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, hopper, "gains flying");
    assert!(!s.has_keyword(hopper, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, hopper, i, vec![], sac(bears)).unwrap());
    assert!(s.has_keyword(hopper, Keyword::Flying));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Dross Hopper ruling: sacrificing itself pays, but it can't gain flying.
#[test]
fn dross_hopper_sacrificing_itself_gains_nothing() {
    let s = Scenario::new().battlefield(P0, &[DROSS_HOPPER]).build();
    let hopper = s.find_on_battlefield(P0, &DROSS_HOPPER).unwrap();
    let i = ability_index(&s, hopper, "gains flying");
    let s = settle(&activate(&s, P0, hopper, i, vec![], sac(hopper)).unwrap());
    assert!(s.find_on_battlefield(P0, &DROSS_HOPPER).is_none());
    assert!(s.find_in_graveyard(P0, &DROSS_HOPPER).is_some());
}

/// Fume Spitter: "Sacrifice this creature: Put a -1/-1 counter on target
/// creature."
#[test]
fn fume_spitter_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FUME_SPITTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let spitter = s.find_on_battlefield(P0, &FUME_SPITTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, spitter, "Put a -1/-1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spitter,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(1));
    assert!(s.find_on_battlefield(P0, &FUME_SPITTER).is_none());
}

/// Fume Spitter ruling: it may target itself; nothing happens but it's
/// sacrificed.
#[test]
fn fume_spitter_can_target_itself() {
    let s = Scenario::new().battlefield(P0, &[FUME_SPITTER]).build();
    let spitter = s.find_on_battlefield(P0, &FUME_SPITTER).unwrap();
    let i = ability_index(&s, spitter, "Put a -1/-1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            spitter,
            i,
            vec![Target::Object(spitter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &FUME_SPITTER).is_none());
    assert!(s.find_in_graveyard(P0, &FUME_SPITTER).is_some());
}

/// Flesh Allergy: "As an additional cost, sacrifice a creature. Destroy
/// target creature. Its controller loses life equal to the number of
/// creatures that died this turn." Ruling: counts the sacrificed creature
/// and the destroyed one.
#[test]
fn flesh_allergy_drains_for_each_creature_that_died() {
    let s = Scenario::new()
        .hand(P0, &[FLESH_ALLERGY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mut pay = Payment::from_pool();
    pay.additional = vec![AdditionalCost::Sacrifice(bears)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLESH_ALLERGY,
        vec![Target::Object(giant)],
        pay,
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 18, "two creatures died");
}

/// Flesh Allergy rulings: an indestructible target survives but its
/// controller still loses life; targeting the creature you sacrifice makes
/// the target illegal and nobody loses life.
#[test]
fn flesh_allergy_indestructible_target_and_sacrificed_target() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FLESH_ALLERGY])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[DARKSTEEL_COLOSSUS])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let colossus = s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).unwrap();
    let mut pay = Payment::from_pool();
    pay.additional = vec![AdditionalCost::Sacrifice(bears)];
    let r = resolve_top(&cast(
        &s,
        P0,
        &FLESH_ALLERGY,
        vec![Target::Object(colossus)],
        pay,
    ));
    assert!(r.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
    assert_eq!(r.player(P1).life, 19, "only the Bears died");
    let mut pay = Payment::from_pool();
    pay.additional = vec![AdditionalCost::Sacrifice(bears)];
    let r = resolve_top(&cast(
        &s,
        P0,
        &FLESH_ALLERGY,
        vec![Target::Object(bears)],
        pay,
    ));
    assert_eq!(r.player(P0).life, 20, "the spell didn't resolve");
    assert_eq!(r.player(P1).life, 20);
}

/// Geth, Lord of the Vault: "{X}{B}: Put target artifact or creature card
/// with mana value X from an opponent's graveyard onto the battlefield
/// tapped under your control. Then that player mills X cards."
#[test]
fn geth_reanimates_from_an_opponents_graveyard_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[GETH_LORD_OF_THE_VAULT])
        .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P0, &[HILL_GIANT])
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let geth = s.find_on_battlefield(P0, &GETH_LORD_OF_THE_VAULT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, geth, "Put target artifact or creature card");
    assert!(
        activate_x(
            &s,
            P0,
            geth,
            i,
            vec![Target::Object(mine)],
            Payment::from_pool(),
            3
        )
        .is_err(),
        "your own graveyard"
    );
    assert!(
        activate_x(
            &s,
            P0,
            geth,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            1
        )
        .is_err(),
        "mana value 2, not X = 1"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            geth,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    let reanimated = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(reanimated).unwrap().tapped);
    assert_eq!(s.player(P1).library.len(), 2, "milled X = 2");
}

/// Geth, Lord of the Vault: intimidate.
#[test]
fn geth_has_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[GETH_LORD_OF_THE_VAULT])
        .build();
    let geth = s.find_on_battlefield(P0, &GETH_LORD_OF_THE_VAULT).unwrap();
    assert!(s.has_keyword(geth, Keyword::Intimidate));
}

/// Hand of the Praetors: "Other creatures you control with infect get
/// +1/+1." Not itself, not non-infect creatures, not the opponent's.
#[test]
fn hand_of_the_praetors_pumps_other_infect_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HAND_OF_THE_PRAETORS, CONTAGIOUS_NIM, GRIZZLY_BEARS])
        .battlefield(P1, &[CONTAGIOUS_NIM])
        .build();
    let hand = s.find_on_battlefield(P0, &HAND_OF_THE_PRAETORS).unwrap();
    let nim = s.find_on_battlefield(P0, &CONTAGIOUS_NIM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &CONTAGIOUS_NIM).unwrap();
    assert_eq!(s.power(hand), Some(3));
    assert_eq!(s.power(nim), Some(3));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

/// Hand of the Praetors: "Whenever you cast a creature spell with infect,
/// target player gets a poison counter." Ruling: only with the Hand already
/// on the battlefield; non-infect spells don't trigger it.
#[test]
fn hand_of_the_praetors_poisons_when_you_cast_infect_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HAND_OF_THE_PRAETORS])
        .hand(P0, &[CONTAGIOUS_NIM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = cast(&s, P0, &CONTAGIOUS_NIM, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    assert_eq!(c.stack.len(), 2);
    let c = resolve_top(&c);
    assert_eq!(c.player(P1).poison(), 1, "before the spell resolves");
    let b = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(b.stack.len(), 1, "no trigger for a non-infect creature");
}

/// Casting Hand of the Praetors itself doesn't trigger its own ability.
#[test]
fn hand_of_the_praetors_does_not_trigger_on_itself() {
    let s = Scenario::new()
        .hand(P0, &[HAND_OF_THE_PRAETORS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = cast(&s, P0, &HAND_OF_THE_PRAETORS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1);
    let c = settle(&c);
    assert_eq!(c.player(P1).poison(), 0);
}

/// Ichor Rats: "Infect. When this creature enters, each player gets a poison
/// counter."
#[test]
fn ichor_rats_poisons_every_player() {
    let s = Scenario::new()
        .hand(P0, &[ICHOR_RATS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ICHOR_RATS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).poison(), 1);
    assert_eq!(s.player(P1).poison(), 1);
    let rats = s.find_on_battlefield(P0, &ICHOR_RATS).unwrap();
    assert!(s.has_keyword(rats, Keyword::Infect));
}

/// Instill Infection: "Put a -1/-1 counter on target creature. Draw a card."
#[test]
fn instill_infection_counters_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[INSTILL_INFECTION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSTILL_INFECTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Moriok Reaver: a vanilla 3/2.
#[test]
fn moriok_reaver_is_a_vanilla_three_two() {
    let s = Scenario::new().battlefield(P0, &[MORIOK_REAVER]).build();
    let id = s.find_on_battlefield(P0, &MORIOK_REAVER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
}

/// Plague Stinger: flying and infect.
#[test]
fn plague_stinger_has_flying_and_infect() {
    let s = Scenario::new().battlefield(P0, &[PLAGUE_STINGER]).build();
    let id = s.find_on_battlefield(P0, &PLAGUE_STINGER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Infect));
}

/// Memoricide: "Choose a nonland card name. Search target player's
/// graveyard, hand, and library for any number of cards with that name and
/// exile them." Ruling: you may find all, none or some.
#[test]
fn memoricide_exiles_the_named_cards_from_every_zone() {
    let build = || {
        Scenario::new()
            .hand(P0, &[MEMORICIDE])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .library(P1, &[GRIZZLY_BEARS, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORICIDE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Grizzly Bears");
    let found: Vec<ObjectId> = [
        s.find_in_hand(P1, &GRIZZLY_BEARS),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS),
        find_in_library(&s, P1, &GRIZZLY_BEARS),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert_eq!(found.len(), 3);
    let all = choose(&s, P0, found.clone());
    assert!(all.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(all.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&all, P1, &GRIZZLY_BEARS).is_none());
    assert!(all.find_in_hand(P1, &HILL_GIANT).is_some());
    let some = choose(&s, P0, found[..1].to_vec());
    assert!(
        find_in_library(&some, P1, &GRIZZLY_BEARS).is_some()
            || some.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "the rest stay"
    );
}

/// Memoricide names nonland cards only.
#[test]
fn memoricide_refuses_a_land_name() {
    let s = Scenario::new()
        .hand(P0, &[MEMORICIDE])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORICIDE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Island".to_string()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Necrotic Ooze: "has all activated abilities of all creature cards in all
/// graveyards." Dross Hopper's ability is gained from any graveyard; a
/// noncreature card's (Sol Ring's mana ability) is not.
#[test]
fn necrotic_ooze_gains_activated_abilities_of_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROTIC_OOZE, GRIZZLY_BEARS])
        .graveyard(P1, &[DROSS_HOPPER, SOL_RING])
        .build();
    let ooze = s.find_on_battlefield(P0, &NECROTIC_OOZE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ooze, "gains flying");
    let s = resolve_top(&activate(&s, P0, ooze, i, vec![], sac(bears)).unwrap());
    assert!(s.has_keyword(ooze, Keyword::Flying));
    assert!(
        !s.abilities_of(ooze)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
}

/// Painsmith: "Whenever you cast an artifact spell, you may have target
/// creature get +2/+0 and gain deathtouch until end of turn."
#[test]
fn painsmith_pumps_a_creature_when_you_cast_an_artifact() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[PAINSMITH, GRIZZLY_BEARS])
            .hand(P0, &[SOL_RING])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Object(bears)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.power(bears), Some(4));
    assert!(yes.has_keyword(bears, Keyword::Deathtouch));
    let no = option(&c, P0, 0);
    assert_eq!(no.power(bears), Some(2));
    assert!(!no.has_keyword(bears, Keyword::Deathtouch));
}

/// Psychic Miasma: "Target player discards a card. If a land card is
/// discarded this way, return Psychic Miasma to its owner's hand." Ruling:
/// it returns from the stack and isn't put into the graveyard.
#[test]
fn psychic_miasma_returns_when_a_land_is_discarded() {
    let build = |card: OracleId| {
        Scenario::new()
            .hand(P0, &[PSYCHIC_MIASMA])
            .hand(P1, &[card])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let go = |s: GameState| {
        settle(&resolve_top(&cast(
            &s,
            P0,
            &PSYCHIC_MIASMA,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )))
    };
    let land = go(build(ISLAND));
    assert!(land.find_in_hand(P0, &PSYCHIC_MIASMA).is_some());
    assert!(land.find_in_graveyard(P0, &PSYCHIC_MIASMA).is_none());
    assert!(land.find_in_graveyard(P1, &ISLAND).is_some());
    let other = go(build(GRIZZLY_BEARS));
    assert!(other.find_in_hand(P0, &PSYCHIC_MIASMA).is_none());
    assert!(other.find_in_graveyard(P0, &PSYCHIC_MIASMA).is_some());
}

/// Relic Putrescence: "Whenever enchanted artifact becomes tapped, its
/// controller gets a poison counter." The artifact's controller, not the
/// Aura's.
#[test]
fn relic_putrescence_poisons_the_artifacts_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &RELIC_PUTRESCENCE, P1, &SOL_RING)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = cast(
        &s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment {
            additional: vec![],
            ..Payment::tap(&[ring])
        },
    );
    let c = settle(&c);
    assert_eq!(c.player(P1).poison(), 1);
    assert_eq!(c.player(P0).poison(), 0);
}

/// Skinrender: "When this creature enters, put three -1/-1 counters on
/// target creature." Ruling: mandatory; alone, it must target itself.
#[test]
fn skinrender_puts_three_counters_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SKINRENDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(&s, P0, &SKINRENDER, vec![], Payment::from_pool()));
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    let c = settle(&c);
    assert!(
        c.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "3/3 minus 3"
    );
    let alone = Scenario::new()
        .hand(P0, &[SKINRENDER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(&alone, P0, &SKINRENDER, vec![], Payment::from_pool()));
    let me = c.find_on_battlefield(P0, &SKINRENDER).unwrap();
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(me)]));
    assert!(
        c.find_on_battlefield(P0, &SKINRENDER).is_none(),
        "3/3 minus 3"
    );
}

/// Skithiryx, the Blight Dragon: flying, infect, "{B}: gains haste",
/// "{B}{B}: Regenerate" (ruling: works undamaged or tapped).
#[test]
fn skithiryx_has_haste_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[SKITHIRYX_THE_BLIGHT_DRAGON])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let dragon = s
        .find_on_battlefield(P0, &SKITHIRYX_THE_BLIGHT_DRAGON)
        .unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Infect));
    let h = ability_index(&s, dragon, "gains haste");
    let r = ability_index(&s, dragon, "Regenerate");
    let s = resolve_top(&activate(&s, P0, dragon, h, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(dragon, Keyword::Haste));
    let s = resolve_top(&activate(&s, P0, dragon, r, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    let dragon = s
        .find_on_battlefield(P0, &SKITHIRYX_THE_BLIGHT_DRAGON)
        .unwrap();
    assert!(s.object(dragon).unwrap().tapped, "regenerated");
}

/// Tainted Strike: "Target creature gets +1/+0 and gains infect until end of
/// turn." A 3-power infect attacker gives three poison counters.
#[test]
fn tainted_strike_gives_infect() {
    let s = Scenario::new()
        .hand(P0, &[TAINTED_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAINTED_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Infect));
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).poison(), 3);
    assert_eq!(s.player(P1).life, 20);
}
