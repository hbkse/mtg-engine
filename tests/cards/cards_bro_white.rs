//! The Brothers' War (BRO): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Meticulous Excavation: "{2}{W}: Return target permanent you control to
/// its owner's hand. If it has unearth, instead exile it, then return that
/// card to its owner's hand. Activate only during your turn."
#[test]
fn meticulous_excavation_bounces_and_rescues_an_unearthed_card() {
    let s = Scenario::new()
        .battlefield(P0, &[METICULOUS_EXCAVATION, GRIZZLY_BEARS])
        .graveyard(P0, &[RECONSTRUCTED_THOPTER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let excavation = s.find_on_battlefield(P0, &METICULOUS_EXCAVATION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, excavation, "Return target permanent");

    // No unearth: returned to hand.
    let bounced = resolve_top(
        &activate(
            &s,
            P0,
            excavation,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(bounced.find_in_hand(P0, &GRIZZLY_BEARS).is_some());

    // An unearthed Thopter: exiled, then returned to hand rather than lost.
    let thopter = s.find_in_graveyard(P0, &RECONSTRUCTED_THOPTER).unwrap();
    let u = ability_index(&s, thopter, "Unearth");
    let s = resolve_top(&activate(&s, P0, thopter, u, vec![], Payment::from_pool()).unwrap());
    let thopter = s.find_on_battlefield(P0, &RECONSTRUCTED_THOPTER).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            excavation,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &RECONSTRUCTED_THOPTER).is_some());
    assert!(s.exile.is_empty());
}

#[test]
fn meticulous_excavation_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[METICULOUS_EXCAVATION, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let excavation = s.find_on_battlefield(P0, &METICULOUS_EXCAVATION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, excavation, "Return target permanent");
    assert!(
        activate(
            &s,
            P0,
            excavation,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

fn recommission(card: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[RECOMMISSION])
        .graveyard(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::White, 2)
        .build();
    let target = s.find_in_graveyard(P0, card).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECOMMISSION,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, card).unwrap();
    (s, back)
}

/// Recommission: a creature card returns with an additional +1/+1 counter;
/// a noncreature artifact returns with none.
#[test]
fn recommission_returns_with_a_counter_only_for_a_creature() {
    let plus = CounterKind::PlusOnePlusOne;
    let (s, bear) = recommission(&GRIZZLY_BEARS);
    assert_eq!(s.object(bear).unwrap().counter(&plus), 1);
    assert_eq!(s.power(bear), Some(3));
    let (s, ring) = recommission(&SOL_RING);
    assert_eq!(s.object(ring).unwrap().counter(&plus), 0);
}

/// Recommission: only mana value 3 or less, from your own graveyard.
#[test]
fn recommission_targets_mana_value_three_or_less() {
    let s = Scenario::new()
        .hand(P0, &[RECOMMISSION])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RECOMMISSION,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &RECOMMISSION,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Resolves everything on the stack until a decision is asked.
fn settle(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target decision (if one is asked) and settles.
fn settle_with_targets(s: GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, targets)
    } else {
        s
    };
    settle(s)
}

fn powerstones(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    named_permanents(s, p, "Powerstone Token")
}

fn named_permanents(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn soldier_tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    named_permanents(s, p, "Soldier Token")
}

fn library_cards(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.player(p)
        .library
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
        })
        .collect()
}

/// Aeronaut Cavalry: "Flying. When this creature enters, put a +1/+1
/// counter on another target Soldier you control."
#[test]
fn aeronaut_cavalry_counters_another_soldier() {
    let s = Scenario::new()
        .hand(P0, &[AERONAUT_CAVALRY])
        .battlefield(P0, &[YOTIAN_MEDIC, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let medic = s.find_on_battlefield(P0, &YOTIAN_MEDIC).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERONAUT_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let cavalry = s.find_on_battlefield(P0, &AERONAUT_CAVALRY).unwrap();
    assert!(s.has_keyword(cavalry, Keyword::Flying));
    // Only the other Soldier is a legal target: not itself, not a Bear.
    let s = settle_with_targets(s, vec![Target::Object(medic)]);
    assert_eq!(s.power(medic), Some(2));
    assert_eq!(s.power(cavalry), Some(3));
}

#[test]
fn aeronaut_cavalry_cannot_target_itself_or_a_nonsoldier() {
    let s = Scenario::new()
        .hand(P0, &[AERONAUT_CAVALRY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERONAUT_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let cavalry = s.find_on_battlefield(P0, &AERONAUT_CAVALRY).unwrap();
    // No legal target: the trigger never goes on the stack.
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert_eq!(s.power(cavalry), Some(3));
}

/// Airlift Chaplain: "Flying. When this creature enters, mill three cards.
/// You may put a Plains card or a creature card with mana value 3 or less
/// from among the cards milled this way into your hand. If you don't, put
/// a +1/+1 counter on this creature."
#[test]
fn airlift_chaplain_takes_a_plains_or_a_cheap_creature() {
    for taken in [PLAINS, GRIZZLY_BEARS] {
        let s = Scenario::new()
            .hand(P0, &[AIRLIFT_CHAPLAIN])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .library(P0, &[FOREST, taken.clone(), HILL_GIANT, ISLAND])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &AIRLIFT_CHAPLAIN,
            vec![],
            Payment::from_pool(),
        ));
        let chaplain = s.find_on_battlefield(P0, &AIRLIFT_CHAPLAIN).unwrap();
        assert!(s.has_keyword(chaplain, Keyword::Flying));
        let s = resolve_top(&s);
        let card = s.find_in_graveyard(P0, &taken).unwrap();
        let s = choose(&s, P0, vec![card]);
        assert!(s.find_in_hand(P0, &taken).is_some());
        assert_eq!(
            s.power(chaplain),
            Some(1),
            "no counter when a card was taken"
        );
        assert_eq!(s.player(P0).graveyard.len(), 2);
    }
}

#[test]
fn airlift_chaplain_gets_a_counter_when_it_takes_nothing() {
    // Declined although a Plains was milled.
    let s = Scenario::new()
        .hand(P0, &[AIRLIFT_CHAPLAIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[PLAINS, HILL_GIANT, FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRLIFT_CHAPLAIN,
        vec![],
        Payment::from_pool(),
    ));
    let chaplain = s.find_on_battlefield(P0, &AIRLIFT_CHAPLAIN).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    assert_eq!(s.power(chaplain), Some(2));

    // Nothing milled qualifies (a 4-mana creature, a Forest and an Island).
    let s = Scenario::new()
        .hand(P0, &[AIRLIFT_CHAPLAIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[HILL_GIANT, FOREST, ISLAND, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRLIFT_CHAPLAIN,
        vec![],
        Payment::from_pool(),
    ));
    let chaplain = s.find_on_battlefield(P0, &AIRLIFT_CHAPLAIN).unwrap();
    let s = settle(s);
    assert_eq!(s.power(chaplain), Some(2));
    assert_eq!(s.player(P0).hand.len(), 0);
    // The fourth card was not milled.
    assert!(find_in_library(&s, P0, &PLAINS).is_some());
}

/// Ambush Paratrooper: "Flash. Flying. {5}: Creatures you control get
/// +1/+1 until end of turn."
#[test]
fn ambush_paratrooper_pumps_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSH_PARATROOPER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let trooper = s.find_on_battlefield(P0, &AMBUSH_PARATROOPER).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(trooper, Keyword::Flash));
    assert!(s.has_keyword(trooper, Keyword::Flying));
    let i = ability_index(&s, trooper, "Creatures you control get +1/+1");
    let s = resolve_top(&activate(&s, P0, trooper, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(trooper), Some(2));
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Calamity's Wake: "Exile all graveyards. Players can't cast noncreature
/// spells this turn. Exile Calamity's Wake."
#[test]
fn calamitys_wake_exiles_graveyards_and_stops_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[CALAMITYS_WAKE, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CALAMITYS_WAKE, vec![], Payment::from_pool()));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 4, "three graveyard cards and the Wake");
    assert!(s.find_in_graveyard(P0, &CALAMITYS_WAKE).is_none());
    // A noncreature spell is refused, a creature spell isn't.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Great Desert Prospector: "When this creature enters, create a tapped
/// Powerstone token for each other creature you control."
#[test]
fn great_desert_prospector_makes_a_powerstone_per_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[GREAT_DESERT_PROSPECTOR])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(cast(
        &s,
        P0,
        &GREAT_DESERT_PROSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 2, "not the opponent's creature, not itself");
    assert!(stones.iter().all(|&id| s.object(id).unwrap().tapped));

    let s = Scenario::new()
        .hand(P0, &[GREAT_DESERT_PROSPECTOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(cast(
        &s,
        P0,
        &GREAT_DESERT_PROSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(powerstones(&s, P0).is_empty());
}

/// In the Trenches: "Creatures you control get +1/+1. {5}{W}: Exile target
/// nonland permanent you don't control until this enchantment leaves the
/// battlefield. Activate only as a sorcery and only once."
#[test]
fn in_the_trenches_pumps_and_exiles_once_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[IN_THE_TRENCHES, GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let trenches = s.find_on_battlefield(P0, &IN_THE_TRENCHES).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
    let i = ability_index(&s, trenches, "Exile target nonland permanent");
    for illegal in [forest, plains, mine] {
        assert!(
            activate(
                &s,
                P0,
                trenches,
                i,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trenches,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Only once.
    assert!(
        activate(
            &s,
            P0,
            trenches,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    // It comes back when the enchantment leaves.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(trenches)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Kayla's Command: "Choose two — Create a 2/2 colorless Construct artifact
/// creature token; put a +1/+1 counter on a creature you control, it gains
/// double strike until end of turn; search for a basic Plains card; you
/// gain 2 life and scry 2."
fn kaylas_command(s: &GameState, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, &KAYLAS_COMMAND).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    )
}

fn kaylas_command_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[KAYLAS_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .library(P0, &[FOREST, PLAINS, ISLAND])
}

#[test]
fn kaylas_command_makes_a_construct_and_doubles_strike() {
    let s = kaylas_command_position().build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(kaylas_command(&s, vec![0, 1]));
    // The token is made first, so the counter's creature is a choice.
    let s = settle(choose(&s, P0, vec![bears]));
    let constructs = named_permanents(&s, P0, "Construct Token");
    assert_eq!(constructs.len(), 1);
    assert_eq!(s.power(constructs[0]), Some(2));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

#[test]
fn kaylas_command_searches_a_plains_and_gains_life_and_scries() {
    let s = kaylas_command_position().build();
    let s = kaylas_command(&s, vec![2, 3]);
    let s = resolve_top(&s);
    // The search asks which Plains (the only basic Plains in the library).
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).life, 22);
    // The scry follows.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Kayla's Reconstruction: "Look at the top seven cards of your library.
/// Put up to X artifact and/or creature cards with mana value 3 or less
/// from among them onto the battlefield. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn kaylas_reconstruction_puts_up_to_x_cheap_cards_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[KAYLAS_RECONSTRUCTION])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 2)
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                ISLAND,
                PLAINS,
                SWAMP,
            ],
        )
        .build();
    let s = cast_x(
        &s,
        P0,
        &KAYLAS_RECONSTRUCTION,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bears = library_cards(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(bears.len(), 3);
    // Three qualify; more than X = 2 is refused.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: bears.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, bears[..2].to_vec());
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    // The Hill Giant (mana value 4) stays in the library, the eighth card
    // was never looked at.
    assert!(find_in_library(&s, P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Lay Down Arms: "Exile target creature with mana value less than or equal
/// to the number of Plains you control. Its controller gains 3 life."
#[test]
fn lay_down_arms_exiles_a_creature_up_to_your_plains() {
    let s = Scenario::new()
        .hand(P0, &[LAY_DOWN_ARMS])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Two Plains: the 4-mana Giant is out of reach, the Island doesn't count.
    assert!(
        try_cast(
            &s,
            P0,
            &LAY_DOWN_ARMS,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAY_DOWN_ARMS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P1).life, 23, "its controller gains 3");
    assert_eq!(s.player(P0).life, 20);
}

/// Loran of the Third Path: "Vigilance. When Loran enters, destroy up to one
/// target artifact or enchantment. {T}: You and target opponent each draw a
/// card."
#[test]
fn loran_of_the_third_path_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[LORAN_OF_THE_THIRD_PATH])
        .battlefield(P1, &[ALCHEMISTS_VIAL, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vial = s.find_on_battlefield(P1, &ALCHEMISTS_VIAL).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORAN_OF_THE_THIRD_PATH,
        vec![],
        Payment::from_pool(),
    ));
    let loran = s.find_on_battlefield(P0, &LORAN_OF_THE_THIRD_PATH).unwrap();
    assert!(s.has_keyword(loran, Keyword::Vigilance));
    // A creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let after = settle_with_targets(s.clone(), vec![Target::Object(anthem)]);
    assert!(after.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(after.find_on_battlefield(P1, &ALCHEMISTS_VIAL).is_some());
    let after = settle_with_targets(s, vec![Target::Object(vial)]);
    assert!(after.find_in_graveyard(P1, &ALCHEMISTS_VIAL).is_some());
    // "Up to one": it can destroy nothing.
    let s = Scenario::new()
        .hand(P0, &[LORAN_OF_THE_THIRD_PATH])
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORAN_OF_THE_THIRD_PATH,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_with_targets(s, vec![Target::Unchosen]);
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn loran_of_the_third_path_taps_to_draw_for_you_and_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[LORAN_OF_THE_THIRD_PATH])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let loran = s.find_on_battlefield(P0, &LORAN_OF_THE_THIRD_PATH).unwrap();
    let i = ability_index(&s, loran, "You and target opponent each draw");
    // Not a legal target: yourself.
    assert!(
        activate(
            &s,
            P0,
            loran,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            loran,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.object(loran).unwrap().tapped);
}

/// Loran, Disciple of History: "Whenever Loran or another legendary creature
/// you control enters, return target artifact card from your graveyard to
/// your hand."
#[test]
fn loran_disciple_of_history_returns_an_artifact_for_legends_entering() {
    // Another legendary creature enters.
    let s = Scenario::new()
        .battlefield(P0, &[LORAN_DISCIPLE_OF_HISTORY])
        .hand(P0, &[MYREL_SHIELD_OF_ARGIVE, GRIZZLY_BEARS])
        .graveyard(P0, &[ALCHEMISTS_VIAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let vial = s.find_in_graveyard(P0, &ALCHEMISTS_VIAL).unwrap();
    let bears_card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // A nonlegendary creature doesn't trigger it.
    let plain = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(plain.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &MYREL_SHIELD_OF_ARGIVE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Only an artifact card is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears_card)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle_with_targets(s, vec![Target::Object(vial)]);
    assert!(s.find_in_hand(P0, &ALCHEMISTS_VIAL).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn loran_disciple_of_history_triggers_for_itself_but_not_an_opponents_legend() {
    let s = Scenario::new()
        .hand(P0, &[LORAN_DISCIPLE_OF_HISTORY])
        .graveyard(P0, &[ALCHEMISTS_VIAL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let vial = s.find_in_graveyard(P0, &ALCHEMISTS_VIAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORAN_DISCIPLE_OF_HISTORY,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_with_targets(s, vec![Target::Object(vial)]);
    assert!(s.find_in_hand(P0, &ALCHEMISTS_VIAL).is_some());

    // The opponent's legendary creature entering does nothing.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LORAN_DISCIPLE_OF_HISTORY])
        .hand(P1, &[MYREL_SHIELD_OF_ARGIVE])
        .graveyard(P0, &[ALCHEMISTS_VIAL])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MYREL_SHIELD_OF_ARGIVE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &ALCHEMISTS_VIAL).is_some());
}

/// Loran's Escape: "Target artifact or creature gains hexproof and
/// indestructible until end of turn. Scry 1."
#[test]
fn lorans_escape_protects_an_artifact_or_creature_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[LORANS_ESCAPE])
        .battlefield(P0, &[GRIZZLY_BEARS, ALCHEMISTS_VIAL, PLAINS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vial = s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LORANS_ESCAPE,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    for target in [bears, vial] {
        let after = resolve_top(&cast(
            &s,
            P0,
            &LORANS_ESCAPE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(after.has_keyword(target, Keyword::Hexproof));
        assert!(after.has_keyword(target, Keyword::Indestructible));
        // Scry 1 is asked; the Forest goes to the bottom.
        let forest = find_in_library(&after, P0, &FOREST).unwrap();
        let after = choose(&after, P0, vec![forest]);
        assert_eq!(after.player(P0).library.last(), Some(&forest));
    }
}

/// Mass Production: "Create four 1/1 colorless Soldier artifact creature
/// tokens."
#[test]
fn mass_production_makes_four_soldier_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MASS_PRODUCTION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASS_PRODUCTION,
        vec![],
        Payment::from_pool(),
    ));
    let soldiers = soldier_tokens(&s, P0);
    assert_eq!(soldiers.len(), 4);
    for id in soldiers {
        let c = s.characteristics(id).unwrap();
        assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
        assert!(c.has_subtype("Soldier"));
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
        assert!(c.colors.is_empty());
    }
}

/// Military Discipline: "Flash. Enchant creature. When this Aura enters,
/// enchanted creature gains first strike until end of turn. Enchanted
/// creature gets +1/+0."
#[test]
fn military_discipline_gives_first_strike_this_turn_and_plus_one_power() {
    let s = Scenario::new()
        .hand(P0, &[MILITARY_DISCIPLINE])
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let card = s.find_in_hand(P0, &MILITARY_DISCIPLINE).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
    // It enchants a creature only.
    assert!(
        try_cast(
            &s,
            P0,
            &MILITARY_DISCIPLINE,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(cast(
        &s,
        P0,
        &MILITARY_DISCIPLINE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Myrel, Shield of Argive: "During your turn, your opponents can't cast
/// spells or activate abilities of artifacts, creatures, or enchantments.
/// Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature
/// tokens, where X is the number of Soldiers you control."
#[test]
fn myrel_stops_opponents_casting_and_activating_during_your_turn_only() {
    let position = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[MYREL_SHIELD_OF_ARGIVE])
            .battlefield(P1, &[AMBUSH_PARATROOPER])
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 5)
            .build()
    };
    // Your turn: you cast a spell, the opponent may not respond.
    let s = position(P0);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let trooper = s.find_on_battlefield(P1, &AMBUSH_PARATROOPER).unwrap();
    let i = ability_index(&s, trooper, "Creatures you control get +1/+1");
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(activate(&s, P1, trooper, i, vec![], Payment::from_pool()).is_err());

    // The opponent's turn: both are fine.
    let s = position(P1);
    let trooper = s.find_on_battlefield(P1, &AMBUSH_PARATROOPER).unwrap();
    let i = ability_index(&s, trooper, "Creatures you control get +1/+1");
    assert!(activate(&s, P1, trooper, i, vec![], Payment::from_pool()).is_ok());
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn myrel_makes_a_soldier_per_soldier_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MYREL_SHIELD_OF_ARGIVE, YOTIAN_MEDIC, GRIZZLY_BEARS])
        .build();
    let myrel = s.find_on_battlefield(P0, &MYREL_SHIELD_OF_ARGIVE).unwrap();
    let s = attack(&s, P0, &[myrel], P1);
    let s = settle(s);
    // Myrel and the Medic are Soldiers: X = 2.
    assert_eq!(soldier_tokens(&s, P0).len(), 2);
}

/// Phalanx Vanguard: "Vigilance. Whenever an artifact you control enters,
/// this creature gets +1/+0 until end of turn."
#[test]
fn phalanx_vanguard_grows_for_your_artifacts_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PHALANX_VANGUARD])
        .hand(P0, &[ALCHEMISTS_VIAL, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let vanguard = s.find_on_battlefield(P0, &PHALANX_VANGUARD).unwrap();
    assert!(s.has_keyword(vanguard, Keyword::Vigilance));
    // A nonartifact creature doesn't trigger it.
    let plain = settle(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(plain.power(vanguard), Some(2));
    // An artifact does.
    let s = settle(cast(&s, P0, &ALCHEMISTS_VIAL, vec![], Payment::from_pool()));
    assert_eq!(s.power(vanguard), Some(3));

    // An artifact the opponent controls doesn't.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PHALANX_VANGUARD])
        .hand(P1, &[ALCHEMISTS_VIAL])
        .unknown_library(P1, 3)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let vanguard = s.find_on_battlefield(P0, &PHALANX_VANGUARD).unwrap();
    let s = settle(cast(&s, P1, &ALCHEMISTS_VIAL, vec![], Payment::from_pool()));
    assert_eq!(s.power(vanguard), Some(2));
}

/// Powerstone Engineer: "When this creature dies, create a tapped Powerstone
/// token."
#[test]
fn powerstone_engineer_leaves_a_tapped_powerstone() {
    let s = Scenario::new()
        .battlefield(P0, &[POWERSTONE_ENGINEER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let engineer = s.find_on_battlefield(P0, &POWERSTONE_ENGINEER).unwrap();
    assert!(powerstones(&s, P0).is_empty());
    let s = settle(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(engineer)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &POWERSTONE_ENGINEER).is_some());
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

/// Prison Sentence: "Enchant creature. When this Aura enters, scry 2.
/// Enchanted creature can't attack or block, and its activated abilities
/// can't be activated."
#[test]
fn prison_sentence_scries_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[PRISON_SENTENCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PRISON_SENTENCE,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRISON_SENTENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn prison_sentence_stops_attacking_blocking_and_activating() {
    // Attacking: the enchanted creature can't be declared.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, AMBUSH_PARATROOPER])
        .attached(P0, &PRISON_SENTENCE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let trooper = s.find_on_battlefield(P0, &AMBUSH_PARATROOPER).unwrap();
    assert!(try_attack_enlisting(&s, P0, &[bears], &[], P1).is_err());
    // The Aura's creature isn't the Paratrooper: it attacks freely.
    let _ = attack(&s, P0, &[trooper], P1);

    // Activated abilities: the Paratrooper enchanted can't pump.
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSH_PARATROOPER])
        .attached(P0, &PRISON_SENTENCE, P0, &AMBUSH_PARATROOPER)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let trooper = s.find_on_battlefield(P0, &AMBUSH_PARATROOPER).unwrap();
    let i = ability_index(&s, trooper, "Creatures you control get +1/+1");
    assert!(activate(&s, P0, trooper, i, vec![], Payment::from_pool()).is_err());

    // Blocking: the opponent's enchanted creature can't block.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PRISON_SENTENCE, P1, &GRIZZLY_BEARS)
        .build();
    let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Recruitment Officer: "{3}{W}: Look at the top four cards of your library.
/// You may reveal a creature card with mana value 3 or less from among them
/// and put it into your hand. Put the rest on the bottom of your library in
/// a random order."
#[test]
fn recruitment_officer_digs_four_for_a_cheap_creature() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[RECRUITMENT_OFFICER])
            .library(
                P0,
                &[
                    HILL_GIANT,
                    FOREST,
                    GRIZZLY_BEARS,
                    ISLAND,
                    GRIZZLY_BEARS,
                    SWAMP,
                ],
            )
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = position();
    let officer = s.find_on_battlefield(P0, &RECRUITMENT_OFFICER).unwrap();
    let i = ability_index(&s, officer, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, officer, i, vec![], Payment::from_pool()).unwrap());
    // Only the Bears among the top four qualify (not the Giant, mana value
    // 4, and not the fifth card).
    let bears = library_cards(&s, P0, &GRIZZLY_BEARS);
    let candidate = *bears
        .iter()
        .find(|id| s.player(P0).library.iter().position(|l| l == *id) < Some(4))
        .unwrap();
    // The Giant can't be taken.
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let taken = choose(&s, P0, vec![candidate]);
    assert!(taken.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(taken.player(P0).library.len(), 5);
    // The Giant went to the bottom with the other cards looked at.
    let giant = find_in_library(&taken, P0, &HILL_GIANT).unwrap();
    assert!(taken.player(P0).library.iter().position(|l| *l == giant) >= Some(2));

    // Declined: all four go to the bottom, nothing in hand.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    assert_eq!(declined.player(P0).library.len(), 6);
}

/// Repair and Recharge: "Return target artifact, enchantment, or
/// planeswalker card from your graveyard to the battlefield. Create a tapped
/// Powerstone token."
#[test]
fn repair_and_recharge_returns_a_noncreature_card_and_makes_a_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[REPAIR_AND_RECHARGE])
        .graveyard(P0, &[ALCHEMISTS_VIAL, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let vial = s.find_in_graveyard(P0, &ALCHEMISTS_VIAL).unwrap();
    let anthem = s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REPAIR_AND_RECHARGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    for (target, card) in [(vial, ALCHEMISTS_VIAL), (anthem, GLORIOUS_ANTHEM)] {
        let after = settle(cast(
            &s,
            P0,
            &REPAIR_AND_RECHARGE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(after.find_on_battlefield(P0, &card).is_some());
        let stones = powerstones(&after, P0);
        assert_eq!(stones.len(), 1);
        assert!(after.object(stones[0]).unwrap().tapped);
    }
}

/// Siege Veteran: "At the beginning of combat on your turn, put a +1/+1
/// counter on target creature you control. Whenever another nontoken Soldier
/// you control dies, create a 1/1 colorless Soldier artifact creature
/// token."
#[test]
fn siege_veteran_puts_a_counter_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_VETERAN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    let s = settle_with_targets(s, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn siege_veteran_replaces_a_dying_nontoken_soldier_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_VETERAN, SURVIVOR_OF_KORLIS, GRIZZLY_BEARS])
        .battlefield(P1, &[SURVIVOR_OF_KORLIS])
        .hand(
            P0,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::Red, 4)
        .build();
    let bolt = |s: &GameState, id: ObjectId| {
        settle(cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let medic = s.find_on_battlefield(P0, &SURVIVOR_OF_KORLIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let survivor = s.find_on_battlefield(P1, &SURVIVOR_OF_KORLIS).unwrap();
    let veteran = s.find_on_battlefield(P0, &SIEGE_VETERAN).unwrap();
    // A nonSoldier of yours, and an opponent's Soldier: nothing.
    assert!(soldier_tokens(&bolt(&s, bears), P0).is_empty());
    assert!(soldier_tokens(&bolt(&s, survivor), P0).is_empty());
    // Another Soldier of yours: a token.
    let after = bolt(&s, medic);
    assert_eq!(soldier_tokens(&after, P0).len(), 1);
    // The token dying (a token) makes nothing more.
    let token = soldier_tokens(&after, P0)[0];
    let after = bolt(&after, token);
    assert!(soldier_tokens(&after, P0).is_empty());
    // The Veteran itself dying makes nothing ("another").
    let after = bolt(&s, veteran);
    assert!(soldier_tokens(&after, P0).is_empty());
}

/// Soul Partition: "Exile target nonland permanent. For as long as that card
/// remains exiled, its owner may play it. A spell cast by an opponent this
/// way costs {2} more to cast."
#[test]
fn soul_partition_exiles_and_the_owner_may_replay_it() {
    // Your own permanent: replayed at its normal cost.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SOUL_PARTITION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_PARTITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let exiled_bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, exiled_bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    // An opponent's permanent: its owner pays {2} more.
    let position = |mana: u32| {
        Scenario::new()
            .battlefield(P1, &[AMBUSH_PARATROOPER])
            .hand(P0, &[SOUL_PARTITION, GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, 1)
            .mana(P1, ManaType::White, 1)
            .mana(P1, ManaType::Colorless, mana)
            .build()
    };
    for (mana, ok) in [(1, false), (3, true)] {
        let s = position(mana);
        let trooper = s.find_on_battlefield(P1, &AMBUSH_PARATROOPER).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SOUL_PARTITION,
            vec![Target::Object(trooper)],
            Payment::from_pool(),
        ));
        // Give the opponent priority with a spell on the stack: the
        // Paratrooper has flash.
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P0));
        let card = exiled(&s, &AMBUSH_PARATROOPER);
        let result = cast_from(&s, P1, card, vec![], Payment::from_pool());
        assert_eq!(result.is_ok(), ok, "mana {mana}");
    }
}

/// Static Net: "When this enchantment enters, exile target nonland permanent
/// an opponent controls until this enchantment leaves the battlefield. When
/// this enchantment enters, you gain 2 life and create a tapped Powerstone
/// token."
#[test]
fn static_net_exiles_gains_life_and_makes_a_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[STATIC_NET, DISENCHANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &STATIC_NET, vec![], Payment::from_pool()));
    assert_eq!(
        s.stack.len(),
        0,
        "the first trigger is waiting for a target"
    );
    for illegal in [mine, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle_with_targets(s, vec![Target::Object(theirs)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
    // It comes back when the Net leaves.
    let net = s.find_on_battlefield(P0, &STATIC_NET).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(net)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Survivor of Korlis: "First strike. {1}{W}, Exile this card from your
/// graveyard: Scry 2."
#[test]
fn survivor_of_korlis_scries_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SURVIVOR_OF_KORLIS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let survivor = s.find_on_battlefield(P0, &SURVIVOR_OF_KORLIS).unwrap();
    assert!(s.has_keyword(survivor, Keyword::FirstStrike));
    // The scry works only from the graveyard.
    let i = ability_index(&s, survivor, "Scry 2");
    assert!(activate(&s, P0, survivor, i, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .graveyard(P0, &[SURVIVOR_OF_KORLIS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let survivor = s.find_in_graveyard(P0, &SURVIVOR_OF_KORLIS).unwrap();
    let i = ability_index(&s, survivor, "Scry 2");
    let s = resolve_top(&activate(&s, P0, survivor, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SURVIVOR_OF_KORLIS).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Thopter Architect: "Whenever an artifact you control enters, target
/// creature gains flying until end of turn."
#[test]
fn thopter_architect_gives_flying_when_your_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[THOPTER_ARCHITECT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ALCHEMISTS_VIAL, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // A nonartifact doesn't trigger it.
    let plain = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(plain.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALCHEMISTS_VIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_with_targets(s, vec![Target::Object(theirs)]);
    assert!(s.has_keyword(theirs, Keyword::Flying));
}

/// Tocasia's Welcome: "Whenever one or more creatures you control with mana
/// value 3 or less enter, draw a card. This ability triggers only once each
/// turn."
#[test]
fn tocasias_welcome_draws_once_a_turn_for_cheap_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TOCASIAS_WELCOME])
        .hand(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, MASS_PRODUCTION],
        )
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 8)
        .mana(P0, ManaType::White, 1)
        .build();
    // Mana value 4: no card.
    let s = settle(cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    // The first cheap creature draws.
    let s = settle(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    // Not again this turn.
    let s = settle(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);

    // One or more: four tokens at once draw a single card.
    let s = Scenario::new()
        .battlefield(P0, &[TOCASIAS_WELCOME])
        .hand(P0, &[MASS_PRODUCTION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(cast(&s, P0, &MASS_PRODUCTION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);

    // The opponent's creatures don't count.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TOCASIAS_WELCOME])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.player(P0).hand.is_empty());
}

/// Union of the Third Path: "Draw a card, then you gain life equal to the
/// number of cards in your hand."
#[test]
fn union_of_the_third_path_gains_life_for_the_hand_after_drawing() {
    let s = Scenario::new()
        .hand(P0, &[UNION_OF_THE_THIRD_PATH, FOREST, ISLAND])
        .library(P0, &[SWAMP, PLAINS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNION_OF_THE_THIRD_PATH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 23);
}

/// Warlord's Elite: "As an additional cost to cast this spell, tap two
/// untapped artifacts, creatures, and/or lands you control."
#[test]
fn warlords_elite_taps_two_permanents_to_cast() {
    let s = Scenario::new()
        .hand(P0, &[WARLORDS_ELITE])
        .battlefield(P0, &[GRIZZLY_BEARS, ALCHEMISTS_VIAL, PLAINS])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vial = s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let tapped = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let paid = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    };
    // No tapping, one permanent, a tapped one, the opponent's: refused.
    assert!(try_cast(&s, P0, &WARLORDS_ELITE, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &WARLORDS_ELITE, vec![], paid(vec![bears])).is_err());
    assert!(try_cast(&s, P0, &WARLORDS_ELITE, vec![], paid(vec![bears, tapped])).is_err());
    assert!(try_cast(&s, P0, &WARLORDS_ELITE, vec![], paid(vec![bears, theirs])).is_err());
    // Two untapped ones of different kinds: cast.
    for pair in [vec![bears, vial], vec![vial, plains], vec![bears, plains]] {
        let after = resolve_top(&cast(&s, P0, &WARLORDS_ELITE, vec![], paid(pair.clone())));
        let elite = after.find_on_battlefield(P0, &WARLORDS_ELITE).unwrap();
        assert_eq!(after.power(elite), Some(4));
        assert!(pair.iter().all(|id| after.object(*id).unwrap().tapped));
    }
}

/// Yotian Medic: "Lifelink."
#[test]
fn yotian_medic_gains_life_with_lifelink() {
    let s = Scenario::new().battlefield(P0, &[YOTIAN_MEDIC]).build();
    let medic = s.find_on_battlefield(P0, &YOTIAN_MEDIC).unwrap();
    assert!(s.has_keyword(medic, Keyword::Lifelink));
    let s = hit_unblocked(&s, medic);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Rescue Retriever: "Flash. When this creature enters, put a +1/+1 counter
/// on each other Soldier you control. Prevent all damage that would be
/// dealt to other attacking Soldiers you control."
#[test]
fn rescue_retriever_counters_each_other_soldier_you_control() {
    let s = Scenario::new()
        .hand(P0, &[RESCUE_RETRIEVER])
        .battlefield(P0, &[YOTIAN_MEDIC, SURVIVOR_OF_KORLIS, GRIZZLY_BEARS])
        .battlefield(P1, &[SURVIVOR_OF_KORLIS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let retriever = s.find_in_hand(P0, &RESCUE_RETRIEVER).unwrap();
    assert!(s.has_keyword(retriever, Keyword::Flash));
    let medic = s.find_on_battlefield(P0, &YOTIAN_MEDIC).unwrap();
    let survivor = s.find_on_battlefield(P0, &SURVIVOR_OF_KORLIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SURVIVOR_OF_KORLIS).unwrap();
    let s = settle(cast(
        &s,
        P0,
        &RESCUE_RETRIEVER,
        vec![],
        Payment::from_pool(),
    ));
    let retriever = s.find_on_battlefield(P0, &RESCUE_RETRIEVER).unwrap();
    assert_eq!(s.power(medic), Some(2));
    assert_eq!(s.power(survivor), Some(2));
    assert_eq!(s.power(bears), Some(2), "not a Soldier");
    assert_eq!(s.power(theirs), Some(1), "not yours");
    assert_eq!(s.power(retriever), Some(3), "not itself");
}

#[test]
fn rescue_retriever_prevents_damage_to_other_attacking_soldiers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                RESCUE_RETRIEVER,
                SURVIVOR_OF_KORLIS,
                GRIZZLY_BEARS,
                YOTIAN_MEDIC,
            ],
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let retriever = s.find_on_battlefield(P0, &RESCUE_RETRIEVER).unwrap();
    let survivor = s.find_on_battlefield(P0, &SURVIVOR_OF_KORLIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[retriever, survivor, bears], P1);
    let s = settle(s);
    let bolt = |s: &GameState, id: ObjectId| {
        settle(cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    // An attacking Soldier other than the Retriever: the damage is prevented
    // (a 1/1, it would die).
    let after = bolt(&s, survivor);
    assert!(after.find_on_battlefield(P0, &SURVIVOR_OF_KORLIS).is_some());
    // The Retriever itself and a nonSoldier attacker take it.
    assert!(
        bolt(&s, retriever)
            .find_on_battlefield(P0, &RESCUE_RETRIEVER)
            .is_none()
    );
    assert!(
        bolt(&s, bears)
            .find_on_battlefield(P0, &GRIZZLY_BEARS)
            .is_none()
    );
}

/// Aeronaut Cavalry: "another target Soldier you control" is any Soldier
/// permanent, a noncreature changeling artifact too (rule 109.2).
#[test]
fn aeronaut_cavalry_can_target_a_noncreature_soldier() {
    let s = Scenario::new()
        .hand(P0, &[AERONAUT_CAVALRY])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERONAUT_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(core)]));
    assert_eq!(
        s.object(core)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Siege Veteran: "another nontoken Soldier you control dies" is any such
/// permanent, a noncreature changeling artifact too.
#[test]
fn siege_veteran_makes_a_soldier_when_a_noncreature_soldier_dies() {
    let shatter = CardDefinition::instant(OracleId::new("sweep-shatter"), "Sweep Shatter", "{0}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_VETERAN, FIRDOCH_CORE])
        .card_in_hand(P0, shatter)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = cast(
        &s,
        P0,
        &OracleId::new("sweep-shatter"),
        vec![Target::Object(core)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Soldier Token").is_some());
}
