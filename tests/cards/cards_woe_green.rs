//! Behaviour tests for the green Wilds of Eldraine (WOE) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Brave the Wilds, not bargained: no target (702.166d), "Search your
/// library for a basic land card, reveal it, put it into your hand, then
/// shuffle."
#[test]
fn brave_the_wilds_unbargained_only_searches() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BRAVE_THE_WILDS])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BRAVE_THE_WILDS,
            vec![Target::Object(land)],
            Payment::from_pool()
        )
        .is_err(),
        "the land is a target only if it's bargained"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAVE_THE_WILDS,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();

    let s = choose(&s, P0, vec![forest]);

    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(!s.is_creature(land));
}

/// Brave the Wilds, bargained: "target land you control becomes a 3/3
/// Elemental creature with haste that's still a land."
#[test]
fn brave_the_wilds_bargained_animates_a_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[FOREST, FOUNTAINPORT_BELL])
        .hand(P0, &[BRAVE_THE_WILDS])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let bargained = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(bell),
        ],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAVE_THE_WILDS,
        vec![Target::Object(land)],
        bargained,
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);

    let card = s.characteristics(land).unwrap();
    assert!(card.is_creature() && card.has_type(CardType::Land));
    assert!(card.has_subtype("Elemental"));
    assert_eq!((card.power, card.toughness), (Some(3), Some(3)));
    assert!(s.has_keyword(land, Keyword::Haste));
}

/// Virtue of Strength: "If you tap a basic land for mana, it produces three
/// times as much of that mana instead." A creature tapped for mana, or an
/// opponent's basic land, isn't affected.
#[test]
fn virtue_of_strength_triples_mana_from_your_basic_lands() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH, FOREST, LLANOWAR_ELVES],
        )
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 3);
    let tapped = activate(&s, P0, elves, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 1);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH])
        .battlefield(P1, &[FOREST])
        .build();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let tapped = activate(&s, P1, theirs, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P1).mana_pool.get(ManaType::Green), 1);
}

/// Garenbrig Growth: "Return target creature or land card from your
/// graveyard to your hand." Then the card goes on an adventure.
#[test]
fn garenbrig_growth_returns_a_creature_or_land_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH])
        .graveyard(P0, &[FOREST, SHOCK])
        .build();
    let virtue = s
        .find_in_hand(P0, &VIRTUE_OF_STRENGTH_GARENBRIG_GROWTH)
        .unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            virtue,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            virtue,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.exile.len(), 1, "on an adventure");
}

// ----- Shared helpers ---------------------------------------------------------

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Bargain (702.166): sacrificing `permanent` as an optional additional cost.
fn bargain_with(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(permanent),
        ],
        ..Payment::from_pool()
    }
}

/// Chooses `targets` if a trigger asks for them (a lone legal target is
/// chosen automatically).
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refuses_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn counter_count(s: &GameState, id: ObjectId, counter: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&counter)
}

/// Agatha's Champion: "Bargain. Trample. When this creature enters, if it was
/// bargained, it fights up to one target creature you don't control."
#[test]
fn agathas_champion_fights_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 5)
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[AGATHAS_CHAMPION])
            .build()
    };
    let s = setup();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &AGATHAS_CHAMPION).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(bargain_with(ring))
            .build(),
    ));
    let s = targets_if_asked(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "fought");
    let champion = s.find_on_battlefield(P0, &AGATHAS_CHAMPION).unwrap();
    assert_eq!(s.object(champion).unwrap().damage, 3);
    assert!(s.has_keyword(champion, Keyword::Trample));

    // Not bargained: no trigger.
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &AGATHAS_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Beanstalk Wurm // Plant Beans: "You may play an additional land this
/// turn."
#[test]
fn plant_beans_allows_an_additional_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .hand(P0, &[BEANSTALK_WURM_PLANT_BEANS, FOREST, FOREST, FOREST])
        .build();
    let card = s.find_in_hand(P0, &BEANSTALK_WURM_PLANT_BEANS).unwrap();
    // Without it a second land is refused.
    let two = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &two,
            GameAction::play_land(P0, two.find_in_hand(P0, &FOREST).unwrap()).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
    // The Wurm is then cast from exile.
    let wurm = exiled(&s, &BEANSTALK_WURM_PLANT_BEANS);
    let s = resolve_top(&cast_from(&s, P0, wurm, vec![], Payment::from_pool()).unwrap());
    let wurm = s
        .find_on_battlefield(P0, &BEANSTALK_WURM_PLANT_BEANS)
        .unwrap();
    assert!(s.has_keyword(wurm, Keyword::Reach));
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(5), Some(4)));
}

/// Bestial Bloodline: "Enchanted creature gets +2/+2. {4}{G}: Return this card
/// from your graveyard to your hand."
#[test]
fn bestial_bloodline_pumps_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BESTIAL_BLOODLINE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESTIAL_BLOODLINE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));

    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .graveyard(P0, &[BESTIAL_BLOODLINE])
        .build();
    let card = s.find_in_graveyard(P0, &BESTIAL_BLOODLINE).unwrap();
    let index = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &BESTIAL_BLOODLINE).is_some());
}

/// Blossoming Tortoise: "Whenever this creature enters or attacks, mill three
/// cards, then return a land card from your graveyard to the battlefield
/// tapped. Land creatures you control get +1/+1."
#[test]
fn blossoming_tortoise_mills_then_returns_a_land_tapped() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[BLOSSOMING_TORTOISE])
        .library(P0, &[ISLAND, GRIZZLY_BEARS, PLAINS, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOSSOMING_TORTOISE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Milled Island, Bears and Plains: a land comes back.
    let Some(Decision::EffectChoice { .. }) = s.pending.clone() else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    // A non-land card isn't offered.
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert_eq!(plains, s.find_in_graveyard(P0, &PLAINS).unwrap());
}

/// Bramble Familiar: "{T}: Add {G}. {1}{G}, {T}, Discard a card: Return this
/// creature to its owner's hand." Fetch Quest: "Mill seven cards. Then put a
/// creature, enchantment, or land card from among the milled cards onto the
/// battlefield."
#[test]
fn bramble_familiar_taps_for_green_and_returns_itself_for_a_discard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[BRAMBLE_FAMILIAR_FETCH_QUEST])
        .hand(P0, &[ISLAND, PLAINS])
        .build();
    let familiar = s
        .find_on_battlefield(P0, &BRAMBLE_FAMILIAR_FETCH_QUEST)
        .unwrap();
    let mana_index = s
        .abilities_of(familiar)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let after = activate(&s, P0, familiar, mana_index, vec![], Payment::default()).unwrap();
    assert!(after.object(familiar).unwrap().tapped);

    let index = ability_index(&s, familiar, "Return this creature");
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, familiar, index, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &BRAMBLE_FAMILIAR_FETCH_QUEST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn fetch_quest_puts_a_milled_permanent_onto_the_battlefield() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .hand(P0, &[BRAMBLE_FAMILIAR_FETCH_QUEST])
        .library(
            P0,
            &[
                SHOCK,
                SOL_RING,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
                SERRA_ANGEL,
                SWAMP,
            ],
        )
        .build();
    let card = s.find_in_hand(P0, &BRAMBLE_FAMILIAR_FETCH_QUEST).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // Seven milled: Shock, Sol Ring, 4 Shocks and Serra Angel. The Swamp
    // wasn't milled. An artifact isn't offered; the Angel is.
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Curse of the Werefox: "Create a Monster Role token attached to target
/// creature you control. When you do, that creature fights up to one target
/// creature you don't control."
#[test]
fn curse_of_the_werefox_gives_a_monster_role_then_fights() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .hand(P0, &[CURSE_OF_THE_WEREFOX])
            .build()
    };
    let s = setup();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Only a creature you control gets the Role.
    assert!(
        try_cast(
            &s,
            P0,
            &CURSE_OF_THE_WEREFOX,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_THE_WEREFOX,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    // The reflexive trigger: only a creature you don't control.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_target(&s, mine));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_all(&s);
    let role = s.find_on_battlefield_named(P0, "Monster").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(mine));
    // 3/3 trampling Bears fights the 2/2: the opponent's dies.
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(mine).unwrap().damage, 2);

    // "Up to one": no fight when it isn't chosen.
    let s = setup();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_THE_WEREFOX,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = targets_if_asked(&s, P0, vec![Target::Unchosen]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield_named(P0, "Monster").is_some());
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

/// Elvish Archivist: "Whenever one or more artifacts you control enter, put
/// two +1/+1 counters on this creature. This ability triggers only once each
/// turn. Whenever one or more enchantments you control enter, draw a card.
/// This ability triggers only once each turn."
#[test]
fn elvish_archivist_triggers_once_each_turn_for_artifacts_and_enchantments() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .battlefield(P0, &[ELVISH_ARCHIVIST])
        .hand(
            P0,
            &[SOL_RING, SOL_RING, UP_THE_BEANSTALK, UP_THE_BEANSTALK],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let archivist = s.find_on_battlefield(P0, &ELVISH_ARCHIVIST).unwrap();
    let s = resolve_all(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(counter_count(&s, archivist, CounterKind::PlusOnePlusOne), 2);
    let s = resolve_all(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(
        counter_count(&s, archivist, CounterKind::PlusOnePlusOne),
        2,
        "once each turn"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(
        &s,
        P0,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    // The Beanstalk's own draw and the Archivist's.
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(
        &s,
        P0,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 1, "no second draw");
}

/// Ferocious Werefox // Guard Change: "Create a Monster Role token attached
/// to target creature you control."
#[test]
fn guard_change_gives_a_monster_role_then_the_werefox_is_cast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FEROCIOUS_WEREFOX_GUARD_CHANGE])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &FEROCIOUS_WEREFOX_GUARD_CHANGE).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(mine)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let role = s.find_on_battlefield_named(P0, "Monster").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(mine));
    let werefox = exiled(&s, &FEROCIOUS_WEREFOX_GUARD_CHANGE);
    let s = resolve_top(&cast_from(&s, P0, werefox, vec![], Payment::from_pool()).unwrap());
    let werefox = s
        .find_on_battlefield(P0, &FEROCIOUS_WEREFOX_GUARD_CHANGE)
        .unwrap();
    assert!(s.has_keyword(werefox, Keyword::Trample));
    assert_eq!(s.power(werefox), Some(4));
}

/// Feral Encounter: "Look at the top five cards of your library. You may exile
/// a creature card from among them. Put the rest on the bottom of your
/// library in a random order. You may cast the exiled card this turn. At the
/// beginning of the next combat phase this turn, target creature you control
/// deals damage equal to its power to up to one target creature you don't
/// control."
#[test]
fn feral_encounter_exiles_a_creature_casts_it_and_bites_at_combat() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FERAL_ENCOUNTER])
        .library(
            P0,
            &[ISLAND, GRIZZLY_BEARS, SERRA_ANGEL, ISLAND, ISLAND, PLAINS],
        )
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_ENCOUNTER,
        vec![],
        Payment::from_pool(),
    ));
    // Only creature cards among the top five may be exiled.
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let _ = angel;
    let s = choose(&s, P0, vec![bears]);
    // Cast the exiled card this turn.
    let exiled_bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, exiled_bears, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "the exiled card was cast"
    );
    // At the next combat: the Giant bites the opponent's Bears.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(giant), Target::Object(theirs)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 0, "it only deals damage");
}

/// Graceful Takedown: "Any number of target enchanted creatures you control
/// and up to one other target creature you control each deal damage equal to
/// their power to target creature you don't control."
#[test]
fn graceful_takedown_adds_up_the_powers_of_the_chosen_creatures() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 2)
            .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
            .attached(P0, &HOLY_ARMOR, P0, &HILL_GIANT)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .hand(P0, &[GRACEFUL_TAKEDOWN])
            .build()
    };
    let s = setup();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    // Giant (enchanted, 3) + Bears (the "other" creature, 2) = 5: dead.
    let done = resolve_top(&cast(
        &s,
        P0,
        &GRACEFUL_TAKEDOWN,
        vec![
            Target::Object(dragon),
            Target::Object(bears),
            Target::Object(giant),
        ],
        Payment::from_pool(),
    ));
    assert!(done.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    // Only the enchanted creatures count in the any-number group.
    assert!(
        try_cast(
            &s,
            P0,
            &GRACEFUL_TAKEDOWN,
            vec![
                Target::Object(dragon),
                Target::Unchosen,
                Target::Object(angel)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    // The "other" creature isn't one of the enchanted ones chosen.
    assert!(
        try_cast(
            &s,
            P0,
            &GRACEFUL_TAKEDOWN,
            vec![
                Target::Object(dragon),
                Target::Object(giant),
                Target::Object(giant)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    // Just the enchanted Giant: 3 damage doesn't kill the 5/5.
    let done = resolve_top(&cast(
        &s,
        P0,
        &GRACEFUL_TAKEDOWN,
        vec![
            Target::Object(dragon),
            Target::Unchosen,
            Target::Object(giant),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(done.object(dragon).unwrap().damage, 3);
    assert_eq!(done.object(giant).unwrap().damage, 0);
}

/// Gruff Triplets: "Trample. When this creature enters, if it isn't a token,
/// create two tokens that are copies of it. When this creature dies, put a
/// number of +1/+1 counters equal to its power on each creature you control
/// named Gruff Triplets."
#[test]
fn gruff_triplets_makes_two_copies_and_shares_its_power_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[GRUFF_TRIPLETS, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(&s, P0, &GRUFF_TRIPLETS, vec![], Payment::from_pool()));
    let s = resolve_all(&s);
    let triplets = permanents_named(&s, P0, "Gruff Triplets");
    assert_eq!(triplets.len(), 3, "the copies don't make more copies");
    let original = s.find_on_battlefield(P0, &GRUFF_TRIPLETS).unwrap();
    let tokens: Vec<_> = triplets.iter().filter(|id| **id != original).collect();
    assert_eq!(tokens.len(), 2);
    assert!(s.object(*tokens[0]).unwrap().card.is_token);
    // Kill the original: each other Triplets gets three +1/+1 counters.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(original)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    let left = permanents_named(&s, P0, "Gruff Triplets");
    assert_eq!(left.len(), 2);
    for id in left {
        assert_eq!(counter_count(&s, id, CounterKind::PlusOnePlusOne), 3);
        assert_eq!(s.power(id), Some(6));
    }
}

/// Hamlet Glutton: "Bargain. This spell costs {2} less to cast if it's
/// bargained. Trample. When this creature enters, you gain 3 life."
#[test]
fn hamlet_glutton_costs_two_less_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 5)
            .battlefield(P0, &[SOL_RING])
            .hand(P0, &[HAMLET_GLUTTON])
            .build()
    };
    let s = setup();
    // {5}{G}{G} is too much for five mana.
    assert!(try_cast(&s, P0, &HAMLET_GLUTTON, vec![], Payment::from_pool()).is_err());
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let card = s.find_in_hand(P0, &HAMLET_GLUTTON).unwrap();
    let s = resolve_all(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(bargain_with(ring))
            .build(),
    ));
    let glutton = s.find_on_battlefield(P0, &HAMLET_GLUTTON).unwrap();
    assert!(s.has_keyword(glutton, Keyword::Trample));
    assert_eq!(s.player(P0).life, 23);
}

/// Hollow Scavenger: "{1}, Sacrifice a Food: This creature gets +2/+2 until
/// end of turn. Activate only once each turn." Bakery Raid: "Create a Food
/// token."
#[test]
fn hollow_scavenger_pumps_once_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[HOLLOW_SCAVENGER_BAKERY_RAID])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .build();
    let scavenger = s
        .find_on_battlefield(P0, &HOLLOW_SCAVENGER_BAKERY_RAID)
        .unwrap();
    let foods = permanents_named(&s, P0, "Food Token");
    let index = ability_index(&s, scavenger, "Sacrifice a Food");
    let pay = |food| Payment {
        additional: vec![AdditionalCost::Sacrifice(food)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, scavenger, index, vec![], pay(foods[0])).unwrap());
    assert_eq!(s.power(scavenger), Some(5));
    assert!(
        activate(&s, P0, scavenger, index, vec![], pay(foods[1])).is_err(),
        "once each turn"
    );
}

#[test]
fn bakery_raid_makes_a_food_then_the_scavenger_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[HOLLOW_SCAVENGER_BAKERY_RAID])
        .build();
    let card = s.find_in_hand(P0, &HOLLOW_SCAVENGER_BAKERY_RAID).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
    let scavenger = exiled(&s, &HOLLOW_SCAVENGER_BAKERY_RAID);
    let s = resolve_top(&cast_from(&s, P0, scavenger, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &HOLLOW_SCAVENGER_BAKERY_RAID)
            .is_some()
    );
}

/// Howling Galefang: "Vigilance. This creature has haste as long as you own a
/// card in exile that has an Adventure."
#[test]
fn howling_galefang_has_haste_while_you_own_an_adventurer_in_exile() {
    let build = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[HOWLING_GALEFANG])
            .exile(P0, mine)
            .exile(P1, theirs)
            .build()
    };
    let has_haste = |s: &GameState| {
        let id = s.find_on_battlefield(P0, &HOWLING_GALEFANG).unwrap();
        s.has_keyword(id, Keyword::Haste)
    };
    assert!(!has_haste(&build(&[], &[])));
    assert!(!has_haste(&build(&[SHOCK], &[])), "no Adventure");
    assert!(
        !has_haste(&build(&[], &[BEANSTALK_WURM_PLANT_BEANS])),
        "not yours"
    );
    assert!(has_haste(&build(&[BEANSTALK_WURM_PLANT_BEANS], &[])));
    let s = build(&[], &[]);
    let id = s.find_on_battlefield(P0, &HOWLING_GALEFANG).unwrap();
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// The Huntsman's Redemption: "I — Create a 3/3 green Beast creature token."
#[test]
fn the_huntsmans_redemption_chapter_one_makes_a_beast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[THE_HUNTSMANS_REDEMPTION])
        .build();
    let s = cast(
        &s,
        P0,
        &THE_HUNTSMANS_REDEMPTION,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    let beasts = permanents_named(&s, P0, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert_eq!(
        (s.power(beasts[0]), s.toughness(beasts[0])),
        (Some(3), Some(3))
    );
}

/// The Huntsman's Redemption: "II — You may sacrifice a creature. If you do,
/// search your library for a creature or basic land card, reveal it, put it
/// into your hand, then shuffle."
#[test]
fn the_huntsmans_redemption_chapter_two_sacrifices_to_search() {
    let setup = || {
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[THE_HUNTSMANS_REDEMPTION, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, SHOCK, SERRA_ANGEL, FOREST])
            .build()
    };
    let s = advance_until(&setup(), |s| s.turn.step == Step::PrecombatMain);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let s = choose(&s, P0, vec![bears]);
    // A creature or basic land card: not the Shock.
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());

    // Declined: nothing is sacrificed or searched.
    let s = advance_until(&setup(), |s| s.turn.step == Step::PrecombatMain);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_none());
}

/// The Huntsman's Redemption: "III — Up to two target creatures each get +2/+2
/// and gain trample until end of turn."
#[test]
fn the_huntsmans_redemption_chapter_three_pumps_two_creatures() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_HUNTSMANS_REDEMPTION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &THE_HUNTSMANS_REDEMPTION, CounterKind::lore(), 1)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = targets_if_asked(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = resolve_all(&s);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(giant), Some(5));
    assert!(s.has_keyword(giant, Keyword::Trample));
}

/// Leaping Ambush: "Target creature gets +1/+3 and gains reach until end of
/// turn. Untap it."
#[test]
fn leaping_ambush_pumps_gives_reach_and_untaps() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LEAPING_AMBUSH])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAPING_AMBUSH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Night of the Sweets' Revenge: "When this enchantment enters, create a Food
/// token. Foods you control have '{T}: Add {G}.' {5}{G}{G}, Sacrifice this
/// enchantment: Creatures you control get +X/+X until end of turn, where X is
/// the number of Foods you control. Activate only as a sorcery."
#[test]
fn night_of_the_sweets_revenge_makes_foods_tap_for_green_and_pumps() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .permanent(P1, cards::token(&cards::token_ids::FOOD).unwrap())
        .hand(P0, &[NIGHT_OF_THE_SWEETS_REVENGE])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &NIGHT_OF_THE_SWEETS_REVENGE,
        vec![],
        Payment::from_pool(),
    ));
    let food = permanents_named(&s, P0, "Food Token");
    assert_eq!(food.len(), 1);
    // The Food taps for {G}.
    let mana_index = s
        .abilities_of(food[0])
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let after = activate(&s, P0, food[0], mana_index, vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 1);
    // An opponent's Food doesn't.
    let theirs = permanents_named(&s, P1, "Food Token")[0];
    assert!(
        !s.abilities_of(theirs)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
}

#[test]
fn night_of_the_sweets_revenge_sacrifices_to_pump_by_foods() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .battlefield(P0, &[GRIZZLY_BEARS, NIGHT_OF_THE_SWEETS_REVENGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .build();
    let night = s
        .find_on_battlefield(P0, &NIGHT_OF_THE_SWEETS_REVENGE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, night, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, night, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(4), "two Foods");
    assert_eq!(s.power(theirs), Some(2));
    assert!(
        s.find_on_battlefield(P0, &NIGHT_OF_THE_SWEETS_REVENGE)
            .is_none()
    );
}

fn food_token() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

fn attack_alone_to_declare_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Redtooth Genealogist: "When this creature enters, create a Royal Role token
/// attached to another target creature you control."
#[test]
fn redtooth_genealogist_gives_another_creature_a_royal_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REDTOOTH_GENEALOGIST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDTOOTH_GENEALOGIST,
        vec![],
        Payment::from_pool(),
    ));
    let genealogist = s.find_on_battlefield(P0, &REDTOOTH_GENEALOGIST).unwrap();
    // Another creature: not itself.
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(refuses_target(&s, genealogist), "another creature");
    }
    let s = targets_if_asked(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    let role = s.find_on_battlefield_named(P0, "Royal").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Redtooth Vanguard: "Trample. Whenever an enchantment you control enters, you
/// may pay {2}. If you do, return this card from your graveyard to your
/// hand."
#[test]
fn redtooth_vanguard_returns_from_the_graveyard_when_you_pay() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 4)
            .graveyard(P0, &[REDTOOTH_VANGUARD])
            .battlefield(P0, &[SOL_RING, SOL_RING])
            .hand(P0, &[UP_THE_BEANSTALK])
            .library(P0, &[ISLAND, ISLAND])
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    // The Beanstalk's own draw and the Vanguard's trigger are on the stack.
    let rings = setup().find_all_on_battlefield(P0, &SOL_RING);
    let mut s = s;
    let mut paid = false;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice { .. }) => {
                paid = true;
                pay(&s, P0, Some(Payment::tap(&rings)))
            }
            None => resolve_top(&s),
            other => panic!("unexpected {other:?}"),
        };
    }
    assert!(paid, "the Vanguard asked for {{2}}");
    assert!(s.find_in_hand(P0, &REDTOOTH_VANGUARD).is_some());

    // Declined.
    let mut s = resolve_top(&cast(
        &setup(),
        P0,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice { .. }) => pay(&s, P0, None),
            None => resolve_top(&s),
            other => panic!("unexpected {other:?}"),
        };
    }
    assert!(s.find_in_graveyard(P0, &REDTOOTH_VANGUARD).is_some());
    // An opponent's enchantment doesn't trigger it.
    let s = Scenario::new()
        .graveyard(P0, &[REDTOOTH_VANGUARD])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .hand(P1, &[UP_THE_BEANSTALK])
        .library(P1, &[ISLAND])
        .build();
    let s = resolve_all(&cast(
        &s,
        P1,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &REDTOOTH_VANGUARD).is_some());
}

/// Return from the Wilds: "Choose two — • Search your library for a basic land
/// card, put it onto the battlefield tapped, then shuffle. • Create a 1/1
/// white Human creature token. • Create a Food token."
#[test]
fn return_from_the_wilds_chooses_two_modes() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .hand(P0, &[RETURN_FROM_THE_WILDS])
            .library(P0, &[ISLAND, FOREST, SHOCK])
            .build()
    };
    let cast_modes = |modes: Vec<usize>| {
        let s = setup();
        let card = s.find_in_hand(P0, &RETURN_FROM_THE_WILDS).unwrap();
        act(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        )
    };
    // Human and Food.
    let s = resolve_all(&cast_modes(vec![1, 2]));
    assert_eq!(permanents_named(&s, P0, "Human Token").len(), 1);
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
    // Search and Human.
    let s = resolve_all(&cast_modes(vec![0, 1]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = resolve_all(&s);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(permanents_named(&s, P0, "Human Token").len(), 1);
    // Choosing one or three modes is refused.
    let s = setup();
    let card = s.find_in_hand(P0, &RETURN_FROM_THE_WILDS).unwrap();
    for modes in [vec![1], vec![0, 1, 2]] {
        assert!(
            apply(
                &s,
                GameAction::cast(P0, card)
                    .payment(Payment::from_pool())
                    .modes(modes)
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

/// Rootrider Faun: "{T}: Add {G}. {1}, {T}: Add one mana of any color."
#[test]
fn rootrider_faun_makes_green_or_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTRIDER_FAUN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let faun = s.find_on_battlefield(P0, &ROOTRIDER_FAUN).unwrap();
    let abilities = s.abilities_of(faun);
    let mana_abilities: Vec<usize> = abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(mana_abilities.len(), 2);
    let after = activate(&s, P0, faun, mana_abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 2);
    // The second costs {1}: it nets one mana of a chosen color.
    let any = apply(
        &s,
        GameAction::activate(P0, faun, mana_abilities[1])
            .mana_choice(ManaType::Red)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(any.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Royal Treatment: "Target creature you control gains hexproof until end of
/// turn. Create a Royal Role token attached to that creature."
#[test]
fn royal_treatment_gives_hexproof_and_a_royal_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ROYAL_TREATMENT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROYAL_TREATMENT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROYAL_TREATMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    let role = s.find_on_battlefield_named(P0, "Royal").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Sentinel of Lost Lore: "When this creature enters, choose one or more —
/// Return target card you own in exile that has an Adventure to your hand.
/// Put target card you don't own in exile that has an Adventure on the bottom
/// of its owner's library. Exile target player's graveyard."
#[test]
fn sentinel_of_lost_lore_modes() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .hand(P0, &[SENTINEL_OF_LOST_LORE])
            .exile(P0, &[BEANSTALK_WURM_PLANT_BEANS, SHOCK])
            .exile(P1, &[BELLOWING_BRUISER_BEAT_A_PATH])
            .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
            .library(P1, &[ISLAND])
            .build()
    };
    let enter = || {
        resolve_top(&cast(
            &setup(),
            P0,
            &SENTINEL_OF_LOST_LORE,
            vec![],
            Payment::from_pool(),
        ))
    };
    // Mode choices come one at a time; the last answer ends the list.
    let pick = |mut s: GameState, modes: &[usize]| {
        for mode in modes {
            let Some(Decision::TriggerMode { .. }) = s.pending.clone() else {
                panic!("expected a mode choice, got {:?}", s.pending);
            };
            s = option(&s, P0, *mode);
        }
        s
    };
    // Mode 1 (return your Adventure card from exile).
    let s = pick(enter(), &[0]);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
            unreachable!()
        };
        option(&s, P0, choose_none.expect("one or more: done"))
    } else {
        s
    };
    let wurm = exiled(&s, &BEANSTALK_WURM_PLANT_BEANS);
    let s = targets_if_asked(&s, P0, vec![Target::Object(wurm)]);
    let s = resolve_all(&s);
    assert!(s.find_in_hand(P0, &BEANSTALK_WURM_PLANT_BEANS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Skybeast Tracker: "Reach. Whenever you cast a spell with mana value 5 or
/// greater, create a Food token."
#[test]
fn skybeast_tracker_makes_a_food_for_a_big_spell_only() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .battlefield(P0, &[SKYBEAST_TRACKER])
        .hand(P0, &[GRIZZLY_BEARS, BEANSTALK_WURM_PLANT_BEANS])
        .build();
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(permanents_named(&s, P0, "Food Token").is_empty());
    // Beanstalk Wurm has mana value 5.
    let s = resolve_all(&cast(
        &s,
        P0,
        &BEANSTALK_WURM_PLANT_BEANS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
}

/// Spider Food: "Destroy up to one target artifact, enchantment, or creature
/// with flying. Create a Food token."
#[test]
fn spider_food_destroys_a_flier_or_artifact_or_enchantment_and_makes_a_food() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, SOL_RING])
            .hand(P0, &[SPIDER_FOOD])
            .build()
    };
    let s = setup();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    // A creature without flying isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &SPIDER_FOOD,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    for (target, card) in [(angel, SERRA_ANGEL), (ring, SOL_RING)] {
        let done = resolve_top(&cast(
            &s,
            P0,
            &SPIDER_FOOD,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(done.find_on_battlefield(P1, &card).is_none());
        assert_eq!(permanents_named(&done, P0, "Food Token").len(), 1);
    }
    // No target: just the Food.
    let done = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_FOOD,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&done, P0, "Food Token").len(), 1);
    assert!(done.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Stormkeld Vanguard // Bear Down: "This creature can't be blocked by
/// creatures with power 2 or less." / "Destroy target artifact or
/// enchantment."
#[test]
fn stormkeld_vanguard_is_blocked_only_by_power_three_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMKELD_VANGUARD_BEAR_DOWN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let vanguard = s
        .find_on_battlefield(P0, &STORMKELD_VANGUARD_BEAR_DOWN)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack_alone_to_declare_blockers(&s, &[vanguard]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: vanguard,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bears).is_err());
    assert!(try_block(giant).is_ok());
}

#[test]
fn bear_down_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 8)
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[STORMKELD_VANGUARD_BEAR_DOWN])
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &STORMKELD_VANGUARD_BEAR_DOWN).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let vanguard = exiled(&s, &STORMKELD_VANGUARD_BEAR_DOWN);
    let s = resolve_top(&cast_from(&s, P0, vanguard, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &STORMKELD_VANGUARD_BEAR_DOWN)
            .is_some()
    );
}

/// Tanglespan Lookout: "Whenever an Aura you control enters, draw a card."
#[test]
fn tanglespan_lookout_draws_for_your_auras() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[TANGLESPAN_LOOKOUT, GRIZZLY_BEARS])
        .hand(P0, &[PACIFISM])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 1);
    // A Role is an Aura, too.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[TANGLESPAN_LOOKOUT, GRIZZLY_BEARS])
        .hand(P0, &[ROYAL_TREATMENT])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(
        &s,
        P0,
        &ROYAL_TREATMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 1);
}

/// Territorial Witchstalker: "Defender. At the beginning of combat on your
/// turn, if you control a creature with power 4 or greater, this creature
/// gets +1/+0 until end of turn and can attack this turn as though it didn't
/// have defender."
#[test]
fn territorial_witchstalker_attacks_when_you_control_a_big_creature() {
    let setup = |big: bool| {
        let mine = if big { vec![SERRA_ANGEL] } else { vec![] };
        Scenario::new()
            .battlefield(P0, &[TERRITORIAL_WITCHSTALKER])
            .battlefield(P0, &mine)
            .build()
    };
    let s = advance_until(&setup(true), |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let wolf = s
        .find_on_battlefield(P0, &TERRITORIAL_WITCHSTALKER)
        .unwrap();
    assert_eq!(s.power(wolf), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[wolf], P1);
    assert!(s.object(wolf).unwrap().tapped, "it attacked");

    // Without a big creature it can't attack, and doesn't grow.
    let s = advance_until(&setup(false), |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let wolf = s
        .find_on_battlefield(P0, &TERRITORIAL_WITCHSTALKER)
        .unwrap();
    assert_eq!(s.power(wolf), Some(2));
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: wolf,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Thunderous Debut: "Bargain. Look at the top twenty cards of your library.
/// You may reveal up to two creature cards from among them. If this spell was
/// bargained, put the revealed cards onto the battlefield. Otherwise, put the
/// revealed cards into your hand. Then shuffle."
#[test]
fn thunderous_debut_puts_creatures_in_hand_or_onto_the_battlefield() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 8)
            .battlefield(P0, &[SOL_RING])
            .hand(P0, &[THUNDEROUS_DEBUT])
            .library(
                P0,
                &[
                    ISLAND,
                    SERRA_ANGEL,
                    SHOCK,
                    GRIZZLY_BEARS,
                    HILL_GIANT,
                    ISLAND,
                ],
            )
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &THUNDEROUS_DEBUT,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    // More than two is refused.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel, bears, giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![angel, bears]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());

    // Bargained: onto the battlefield.
    let s = setup();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let card = s.find_in_hand(P0, &THUNDEROUS_DEBUT).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(bargain_with(ring))
            .build(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_none());
}

/// Toadstool Admirer: "Ward {2}. {3}{G}: Put a +1/+1 counter on this
/// creature."
#[test]
fn toadstool_admirer_grows_for_four_mana() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[TOADSTOOL_ADMIRER])
        .build();
    let admirer = s.find_on_battlefield(P0, &TOADSTOOL_ADMIRER).unwrap();
    let index = ability_index(&s, admirer, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, admirer, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(admirer), Some(2));
}

/// Tough Cookie: "When this creature enters, create a Food token. {2}{G}:
/// Until end of turn, target noncreature artifact you control becomes a 4/4
/// artifact creature. {2}, {T}, Sacrifice this creature: You gain 3 life."
#[test]
fn tough_cookie_makes_a_food_and_animates_a_noncreature_artifact() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[TOUGH_COOKIE])
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_all(&cast(&s, P0, &TOUGH_COOKIE, vec![], Payment::from_pool()));
    let cookie = s.find_on_battlefield(P0, &TOUGH_COOKIE).unwrap();
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
    let index = ability_index(&s, cookie, "4/4 artifact creature");
    // Not a creature (the Cookie itself).
    assert!(
        activate(
            &s,
            P0,
            cookie,
            index,
            vec![Target::Object(cookie)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cookie,
            index,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
    assert!(
        s.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

#[test]
fn tough_cookie_sacrifices_itself_for_three_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[TOUGH_COOKIE])
        .build();
    let cookie = s.find_on_battlefield(P0, &TOUGH_COOKIE).unwrap();
    let index = ability_index(&s, cookie, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, cookie, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &TOUGH_COOKIE).is_none());
}

/// Troublemaker Ouphe: "Bargain. When this creature enters, if it was
/// bargained, exile target artifact or enchantment an opponent controls."
#[test]
fn troublemaker_ouphe_exiles_an_opponents_artifact_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 2)
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
            .hand(P0, &[TROUBLEMAKER_OUPHE])
            .build()
    };
    let s = setup();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let card = s.find_in_hand(P0, &TROUBLEMAKER_OUPHE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(bargain_with(ring))
            .build(),
    ));
    let s = targets_if_asked(&s, P0, vec![Target::Object(stone)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());
    // Not bargained: no trigger.
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &TROUBLEMAKER_OUPHE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
}

/// Up the Beanstalk: "When this enchantment enters and whenever you cast a
/// spell with mana value 5 or greater, draw a card."
#[test]
fn up_the_beanstalk_draws_on_entering_and_for_big_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 9)
        .hand(
            P0,
            &[UP_THE_BEANSTALK, GRIZZLY_BEARS, BEANSTALK_WURM_PLANT_BEANS],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &UP_THE_BEANSTALK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "drew on entering");
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2, "mana value 2 draws nothing");
    let s = resolve_all(&cast(
        &s,
        P0,
        &BEANSTALK_WURM_PLANT_BEANS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "cast the Wurm and drew a card");
}

/// Verdant Outrider: "{1}{G}: This creature can't be blocked by creatures with
/// power 2 or less this turn."
#[test]
fn verdant_outrider_evades_small_creatures_when_activated() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDANT_OUTRIDER, MOUNTAIN, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let outrider = s.find_on_battlefield(P0, &VERDANT_OUTRIDER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lands = [
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
        s.find_on_battlefield(P0, &FOREST).unwrap(),
    ];
    let index = ability_index(&s, outrider, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, outrider, index, vec![], Payment::tap(&lands)).unwrap());
    let s = attack_alone_to_declare_blockers(&s, &[outrider]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: outrider,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bears).is_err());
    assert!(try_block(giant).is_ok());
}

/// Welcome to Sweettooth: "I — Create a 1/1 white Human creature token. II —
/// Create a Food token. III — Put X +1/+1 counters on target creature you
/// control, where X is one plus the number of Foods you control."
#[test]
fn welcome_to_sweettooth_chapters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[WELCOME_TO_SWEETTOOTH])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &WELCOME_TO_SWEETTOOTH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Human Token").len(), 1);

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[WELCOME_TO_SWEETTOOTH])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_all(&s);
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[WELCOME_TO_SWEETTOOTH, GRIZZLY_BEARS])
        .permanent(P0, food_token())
        .permanent(P0, food_token())
        .counters(P0, &WELCOME_TO_SWEETTOOTH, CounterKind::lore(), 1)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = targets_if_asked(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    assert_eq!(
        counter_count(&s, bears, CounterKind::PlusOnePlusOne),
        3,
        "one plus two Foods"
    );
}

/// Intrepid Trufflesnout // Go Hog Wild: "Whenever this creature attacks alone,
/// create a Food token." / "Target creature gets +2/+2 until end of turn."
#[test]
fn intrepid_trufflesnout_makes_a_food_only_when_attacking_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[INTREPID_TRUFFLESNOUT_GO_HOG_WILD, GRIZZLY_BEARS])
        .build();
    let boar = s
        .find_on_battlefield(P0, &INTREPID_TRUFFLESNOUT_GO_HOG_WILD)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let alone = attack_alone_to_declare_blockers(&s, &[boar]);
    let alone = resolve_all(&alone);
    assert_eq!(permanents_named(&alone, P0, "Food Token").len(), 1);
    let both = attack_alone_to_declare_blockers(&s, &[boar, bears]);
    assert!(both.stack.is_empty());
    assert!(permanents_named(&both, P0, "Food Token").is_empty());
}

#[test]
fn go_hog_wild_pumps_then_the_boar_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INTREPID_TRUFFLESNOUT_GO_HOG_WILD])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &INTREPID_TRUFFLESNOUT_GO_HOG_WILD)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let boar = exiled(&s, &INTREPID_TRUFFLESNOUT_GO_HOG_WILD);
    let s = resolve_top(&cast_from(&s, P0, boar, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &INTREPID_TRUFFLESNOUT_GO_HOG_WILD)
            .is_some()
    );
}

/// Provisions Merchant: "When this creature enters, create a Food token.
/// Whenever this creature attacks, you may sacrifice a Food. If you do,
/// attacking creatures get +1/+1 and gain trample until end of turn."
#[test]
fn provisions_merchant_sacrifices_a_food_to_pump_the_attackers() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[PROVISIONS_MERCHANT])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PROVISIONS_MERCHANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);

    let setup = || {
        Scenario::new()
            .battlefield(P0, &[PROVISIONS_MERCHANT, GRIZZLY_BEARS, HILL_GIANT])
            .permanent(P0, food_token())
            .build()
    };
    let attack_with = |sacrifice: bool| {
        let s = setup();
        let merchant = s.find_on_battlefield(P0, &PROVISIONS_MERCHANT).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = attack_alone_to_declare_blockers(&s, &[merchant, bears]);
        let s = resolve_top(&s);
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            let food = permanents_named(&s, P0, "Food Token");
            choose(&s, P0, if sacrifice { food } else { vec![] })
        } else {
            s
        };
        (
            s.power(merchant).unwrap(),
            s.power(bears).unwrap(),
            s.power(giant).unwrap(),
            s.has_keyword(bears, Keyword::Trample),
            permanents_named(&s, P0, "Food Token").len(),
        )
    };
    assert_eq!(attack_with(true), (4, 3, 3, true, 0));
    assert_eq!(attack_with(false), (3, 2, 3, false, 1));
}

/// Wildwood Mentor: "Whenever a token you control enters, put a +1/+1 counter
/// on this creature. Whenever this creature attacks, another target attacking
/// creature gets +X/+X until end of turn, where X is this creature's power."
#[test]
fn wildwood_mentor_grows_for_tokens_and_pumps_another_attacker() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[WILDWOOD_MENTOR])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let mentor = s.find_on_battlefield(P0, &WILDWOOD_MENTOR).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(mentor), Some(1), "a card isn't a token");
    let s = Scenario::new()
        .battlefield(P0, &[WILDWOOD_MENTOR, GRIZZLY_BEARS])
        .permanent(P0, food_token())
        .build();
    let mentor = s.find_on_battlefield(P0, &WILDWOOD_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_alone_to_declare_blockers(&s, &[mentor, bears]);
    // Another attacking creature (not the Mentor itself).
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(refuses_target(&s, mentor));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    assert_eq!(s.power(bears), Some(3), "+1/+1: the Mentor's power is 1");
}

#[test]
fn wildwood_mentor_gets_a_counter_when_a_token_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[WILDWOOD_MENTOR])
        .battlefield(P1, &[WILDWOOD_MENTOR])
        .hand(P0, &[TOUGH_COOKIE])
        .build();
    let mentor = s.find_on_battlefield(P0, &WILDWOOD_MENTOR).unwrap();
    let theirs = s.find_on_battlefield(P1, &WILDWOOD_MENTOR).unwrap();
    // The Cookie's Food token enters: only your tokens count.
    let s = resolve_all(&cast(&s, P0, &TOUGH_COOKIE, vec![], Payment::from_pool()));
    assert_eq!(counter_count(&s, mentor, CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counter_count(&s, theirs, CounterKind::PlusOnePlusOne), 0);
}

// ----- Green cards with an Adventure of another colour ------------------------

/// Gingerbread Hunter: "When this creature enters, create a Food token."
/// Puny Snack: "Target creature gets -2/-2 until end of turn."
#[test]
fn gingerbread_hunter_makes_a_food() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[GINGERBREAD_HUNTER_PUNY_SNACK])
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &GINGERBREAD_HUNTER_PUNY_SNACK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
    let hunter = s
        .find_on_battlefield(P0, &GINGERBREAD_HUNTER_PUNY_SNACK)
        .unwrap();
    assert_eq!((s.power(hunter), s.toughness(hunter)), (Some(5), Some(5)));
}

#[test]
fn puny_snack_shrinks_a_creature_then_the_hunter_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 5)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GINGERBREAD_HUNTER_PUNY_SNACK])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &GINGERBREAD_HUNTER_PUNY_SNACK).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2/2 dies"
    );
    let hunter = exiled(&s, &GINGERBREAD_HUNTER_PUNY_SNACK);
    let s = resolve_all(&cast_from(&s, P0, hunter, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GINGERBREAD_HUNTER_PUNY_SNACK)
            .is_some()
    );
}

/// Questing Druid: "Whenever you cast a spell that's white, blue, black, or
/// red, put a +1/+1 counter on this creature." Seek the Beast: "Exile the top
/// two cards of your library. Until your next end step, you may play those
/// cards."
#[test]
fn questing_druid_grows_for_non_green_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[QUESTING_DRUID_SEEK_THE_BEAST])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let druid = s
        .find_on_battlefield(P0, &QUESTING_DRUID_SEEK_THE_BEAST)
        .unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(counter_count(&s, druid, CounterKind::PlusOnePlusOne), 1);
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(
        counter_count(&s, druid, CounterKind::PlusOnePlusOne),
        1,
        "a green spell doesn't count"
    );
}

#[test]
fn seek_the_beast_exiles_two_cards_you_may_play() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[QUESTING_DRUID_SEEK_THE_BEAST])
        .battlefield(P0, &[MOUNTAIN])
        .library(P0, &[LIGHTNING_BOLT, ISLAND, PLAINS])
        .build();
    let card = s.find_in_hand(P0, &QUESTING_DRUID_SEEK_THE_BEAST).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Tempest Hart: "Trample. Whenever you cast a spell with mana value 5 or
/// greater, put a +1/+1 counter on this creature." Scan the Clouds: "Draw two
/// cards, then discard two cards."
#[test]
fn tempest_hart_grows_when_you_cast_a_big_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .battlefield(P0, &[TEMPEST_HART_SCAN_THE_CLOUDS])
        .hand(P0, &[GRIZZLY_BEARS, BEANSTALK_WURM_PLANT_BEANS])
        .build();
    let hart = s
        .find_on_battlefield(P0, &TEMPEST_HART_SCAN_THE_CLOUDS)
        .unwrap();
    assert!(s.has_keyword(hart, Keyword::Trample));
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(counter_count(&s, hart, CounterKind::PlusOnePlusOne), 0);
    let s = resolve_all(&cast(
        &s,
        P0,
        &BEANSTALK_WURM_PLANT_BEANS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counter_count(&s, hart, CounterKind::PlusOnePlusOne), 1);
}

#[test]
fn scan_the_clouds_draws_two_and_discards_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[TEMPEST_HART_SCAN_THE_CLOUDS, ISLAND, ISLAND])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let card = s.find_in_hand(P0, &TEMPEST_HART_SCAN_THE_CLOUDS).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // Four cards in hand: pick two to discard.
    let Some(Decision::EffectChoice { .. }) = s.pending.clone() else {
        panic!("expected a discard choice, got {:?}", s.pending);
    };
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let hart = exiled(&s, &TEMPEST_HART_SCAN_THE_CLOUDS);
    assert!(s.object(hart).is_some());
}
/// Blossoming Tortoise: "Activated abilities of lands you control cost {1}
/// less to activate. Land creatures you control get +1/+1."
#[test]
fn blossoming_tortoise_discounts_land_abilities_and_pumps_land_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[BLOSSOMING_TORTOISE, RESTLESS_COTTAGE, GRIZZLY_BEARS])
        .build();
    let cottage = s.find_on_battlefield(P0, &RESTLESS_COTTAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // {2}{B}{G} costs {1}{B}{G}.
    let index = ability_index(&s, cottage, "becomes a 4/4");
    let s = resolve_top(&activate(&s, P0, cottage, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cottage), s.toughness(cottage)), (Some(5), Some(5)));
    assert_eq!(s.power(bears), Some(2), "a creature that isn't a land");
}
