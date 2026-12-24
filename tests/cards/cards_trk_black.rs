//! Behaviour tests for the black Star Trek (TRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Armus, Skin of Evil: "Menace. At the beginning of your end step, target
/// opponent discards two cards. {2}{B}, Discard this card: Target creature
/// gets -4/-4 until end of turn."
#[test]
fn armus_makes_the_opponent_discard_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMUS_SKIN_OF_EVIL])
        .hand(P1, &[PLAINS, FOREST, ISLAND])
        .build();
    let armus = s.find_on_battlefield(P0, &ARMUS_SKIN_OF_EVIL).unwrap();
    assert!(s.has_keyword(armus, Keyword::Menace));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Armus: the discard ability works from hand.
#[test]
fn armus_discards_itself_to_shrink_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[ARMUS_SKIN_OF_EVIL])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let armus = s.find_in_hand(P0, &ARMUS_SKIN_OF_EVIL).unwrap();
    let i = ability_index(&s, armus, "-4/-4");
    let s =
        resolve_top(&activate(&s, P0, armus, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ARMUS_SKIN_OF_EVIL).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4/4 gets -4/-4"
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Assault Drone: "Artifact creatures you control get +1/+0."
#[test]
fn assault_drone_pumps_your_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSAULT_DRONE, VEXING_DRONE, BEAR_CUB])
        .battlefield(P1, &[VEXING_DRONE])
        .build();
    let assault = s.find_on_battlefield(P0, &ASSAULT_DRONE).unwrap();
    let drone = s.find_on_battlefield(P0, &VEXING_DRONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &VEXING_DRONE).unwrap();
    assert_eq!(s.power(assault), Some(3), "itself");
    assert_eq!(s.power(drone), Some(3));
    assert_eq!(s.power(bear), Some(2), "not an artifact");
    assert_eq!(s.power(theirs), Some(2), "not yours");
    assert_eq!(s.toughness(drone), Some(2));
}

/// Attacks with `attacker` and lets its trigger resolve up to its choice.
fn trigger_resolves(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1))
}

/// Automated Warfare System: "Flying. Whenever this creature attacks, you
/// may sacrifice another creature or artifact. If you do, draw a card."
#[test]
fn automated_warfare_system_sacrifices_to_draw() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AUTOMATED_WARFARE_SYSTEM, BEAR_CUB, ENTERPRISE_NX_01])
            .unknown_library(P0, 3)
            .build()
    };
    let s = position();
    let aws = s
        .find_on_battlefield(P0, &AUTOMATED_WARFARE_SYSTEM)
        .unwrap();
    assert!(s.has_keyword(aws, Keyword::Flying));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    // Sacrificing a creature, or a (noncreature) artifact: draw.
    for fodder in [bear, ship] {
        let s = trigger_resolves(&position(), aws);
        let s = choose(&s, P0, vec![fodder]);
        assert!(s.object(fodder).is_none_or(|o| o.zone != Zone::Battlefield));
        assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    }
    // Declining draws nothing; it can't sacrifice itself.
    let s = trigger_resolves(&s, aws);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Bat'leth: "When this Equipment enters, target creature an opponent
/// controls gets -2/-2 until end of turn. Equipped creature gets +2/+0.
/// Equip {2}"
#[test]
fn batleth_shrinks_a_creature_and_equips() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .hand(P0, &[BATLETH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &BATLETH, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    let bat = s.find_on_battlefield(P0, &BATLETH).unwrap();
    let i = ability_index(&s, bat, "Equip");
    let s = resolve_top(&activate(&s, P0, bat, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
}

fn black(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Black, n)
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn in_hand(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.player(p)
        .hand
        .iter()
        .filter(|h| s.object(**h).unwrap().card.oracle_id.as_ref() == Some(id))
        .count()
}

/// Resolves the stack until it is empty or a decision is pending.
fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_on(s: &GameState, card: &OracleId, target: ObjectId) -> GameState {
    drain(&cast(s, P0, card, vec![obj(target)], Payment::from_pool()))
}

/// Battle-Scarred Survivalist: "Menace. Whenever another creature dies, put a
/// +1/+1 counter on this creature. This ability triggers only once each turn."
#[test]
fn battle_scarred_survivalist_grows_once_each_turn() {
    let s = black(Scenario::new(), 6)
        .battlefield(P0, &[BATTLE_SCARRED_SURVIVALIST, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TERROR, TERROR, TERROR])
        .build();
    let surv = s
        .find_on_battlefield(P0, &BATTLE_SCARRED_SURVIVALIST)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(surv, Keyword::Menace));
    let c = cast_on(&s, &TERROR, theirs);
    assert_eq!(plus(&c, surv), 1);
    // A second death the same turn adds nothing.
    let c = cast_on(&c, &TERROR, bear);
    assert_eq!(plus(&c, surv), 1);
}

#[test]
fn battle_scarred_survivalist_ignores_its_own_death() {
    let s = black(Scenario::new(), 2)
        .battlefield(P0, &[BATTLE_SCARRED_SURVIVALIST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let surv = s
        .find_on_battlefield(P0, &BATTLE_SCARRED_SURVIVALIST)
        .unwrap();
    let c = cast_on(&s, &SHOCK, surv);
    assert!(
        c.find_on_battlefield(P0, &BATTLE_SCARRED_SURVIVALIST)
            .is_none()
    );
    assert!(c.stack.is_empty());
}

/// Blastoneuron: "When this creature enters, exile target creature card with
/// mana value 3 or less from your graveyard. Create a token that's a copy of
/// it. That token gains haste. Sacrifice it at the beginning of the next end
/// step. Whenever one or more cards leave your graveyard, each opponent loses
/// 1 life and you gain 1 life."
#[test]
fn blastoneuron_copies_a_cheap_creature_card_for_a_turn() {
    let s = black(Scenario::new(), 4)
        .graveyard(P0, &[BEAR_CUB, SHIVAN_DRAGON])
        .hand(P0, &[BLASTONEURON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let c = resolve_top(&cast(&s, P0, &BLASTONEURON, vec![], Payment::from_pool()));
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(dragon)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 or less"
    );
    let c = resolve_top(&choose_targets(&c, P0, vec![obj(bear)]));
    exiled(&c, &BEAR_CUB);
    let copy = c
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Bear Cub")
        .expect("a token copy")
        .id;
    assert!(c.has_keyword(copy, Keyword::Haste));
    // The card left the graveyard: the drain trigger.
    let c = drain(&c);
    assert_eq!((c.player(P0).life, c.player(P1).life), (21, 19));
    // Sacrificed at the next end step.
    let c = advance_until(&c, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let c = resolve_top(&c);
    assert!(
        !c.permanents()
            .any(|o| o.card.is_token && o.card.name == "Bear Cub"),
        "the token was sacrificed"
    );
    assert!(
        c.object(copy).is_none(),
        "a token that left the battlefield has ceased to exist"
    );
    assert_eq!(c.player(P0).graveyard.len(), 1, "only the Shivan Dragon");
}

/// Blastoneuron: several cards leaving the graveyard at once are one
/// trigger, so each opponent loses 1 life and you gain 1 once (ruling).
#[test]
fn blastoneuron_drains_once_when_several_cards_leave_together() {
    let s = Scenario::new()
        .battlefield(P0, &[BLASTONEURON, TORMODS_CRYPT])
        .graveyard(P0, &[BEAR_CUB, SHIVAN_DRAGON, PLAINS])
        .build();
    let crypt = s.find_on_battlefield(P0, &TORMODS_CRYPT).unwrap();
    let i = ability_index(&s, crypt, "Exile target player's graveyard");
    let c = activate(
        &s,
        P0,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let c = drain(&c);
    assert!(c.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(c.find_in_graveyard(P0, &SHIVAN_DRAGON).is_none());
    assert_eq!((c.player(P0).life, c.player(P1).life), (21, 19));
}

#[test]
fn blastoneuron_drains_whenever_cards_leave_the_graveyard() {
    let s = black(Scenario::new(), 3)
        .battlefield(P0, &[BLASTONEURON])
        .graveyard(P0, &[RELENTLESS_DREDNOK])
        .unknown_library(P0, 5)
        .build();
    let dred = s.find_in_graveyard(P0, &RELENTLESS_DREDNOK).unwrap();
    let i = ability_index(&s, dred, "Exile this card from your graveyard");
    let c = activate(&s, P0, dred, i, vec![], Payment::from_pool()).unwrap();
    let c = drain(&c);
    // Drained once for the exile, then the ability drew and cost 1 life.
    assert_eq!(c.player(P1).life, 19);
    assert_eq!(c.player(P0).life, 20 + 1 - 1);
}

/// Cha'DIch Investigator: "When this creature enters, create a 2/1 red
/// Klingon Warrior creature token with haste."
#[test]
fn chadich_investigator_makes_a_hasty_klingon() {
    let s = black(Scenario::new(), 5)
        .hand(P0, &[CHADICH_INVESTIGATOR])
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &CHADICH_INVESTIGATOR,
        vec![],
        Payment::from_pool(),
    ));
    let k = c
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::KLINGON_WARRIOR))
        .unwrap()
        .id;
    assert!(c.has_keyword(k, Keyword::Haste));
    assert_eq!((c.power(k), c.toughness(k)), (Some(2), Some(1)));
}

/// Collation Trimatrix: "Tap three untapped artifact creatures you control:
/// You draw a card and lose 1 life."
#[test]
fn collation_trimatrix_taps_three_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                COLLATION_TRIMATRIX,
                ASSEMBLY_SPECIALIST,
                ASSEMBLY_SPECIALIST,
                BEAR_CUB,
            ],
        )
        .library(P0, &[PLAINS])
        .build();
    let tri = s.find_on_battlefield(P0, &COLLATION_TRIMATRIX).unwrap();
    let specs = s.find_all_on_battlefield(P0, &ASSEMBLY_SPECIALIST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, tri, "Tap three untapped");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, tri, i, vec![], tap(vec![specs[0], specs[1], bear])).is_err());
    assert!(activate(&s, P0, tri, i, vec![], tap(vec![specs[0], specs[1]])).is_err());
    // It may tap itself (it's an untapped artifact creature, and no {T}).
    let c =
        resolve_top(&activate(&s, P0, tri, i, vec![], tap(vec![specs[0], specs[1], tri])).unwrap());
    assert_eq!(in_hand(&c, P0, &PLAINS), 1);
    assert_eq!(c.player(P0).life, 19);
}

/// Collective Drone: "Collective Drone's power is equal to the number of
/// artifact creatures you control."
#[test]
fn collective_drone_counts_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[COLLECTIVE_DRONE, BEAR_CUB])
        .battlefield(P1, &[ASSEMBLY_SPECIALIST])
        .build();
    let drone = s.find_on_battlefield(P0, &COLLECTIVE_DRONE).unwrap();
    assert_eq!((s.power(drone), s.toughness(drone)), (Some(1), Some(2)));
    let s = Scenario::new()
        .battlefield(
            P0,
            &[COLLECTIVE_DRONE, ASSEMBLY_SPECIALIST, COMMAND_SUBADJUNCT],
        )
        .build();
    let drone = s.find_on_battlefield(P0, &COLLECTIVE_DRONE).unwrap();
    assert_eq!(s.power(drone), Some(3));
}

/// Commander Raffi Musiker: "When Commander Musiker enters, choose one —
/// Exile up to one target card from a graveyard. You gain 2 life. / Investigate.
/// You lose 2 life."
#[test]
fn commander_raffi_musiker_exiles_a_card_and_gains_life() {
    let s = black(Scenario::new(), 3)
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[COMMANDER_RAFFI_MUSIKER])
        .build();
    let card = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &COMMANDER_RAFFI_MUSIKER,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let with = drain(&choose_targets(&c, P0, vec![obj(card)]));
    exiled(&with, &BEAR_CUB);
    assert_eq!(with.player(P0).life, 22);
    // Up to one: the life is gained anyway.
    let none = drain(&choose_targets(&c, P0, vec![]));
    assert!(none.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(none.player(P0).life, 22);
}

#[test]
fn commander_raffi_musiker_investigates_and_loses_life() {
    let s = black(Scenario::new(), 3)
        .hand(P0, &[COMMANDER_RAFFI_MUSIKER])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &COMMANDER_RAFFI_MUSIKER,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&option(&c, P0, 1));
    assert_eq!(count_of(&c, P0, &cards::token_ids::CLUE), 1);
    assert_eq!(c.player(P0).life, 18);
}

/// D'Ghor Bloodletter: "When this creature enters, choose one — All other
/// creatures get -1/-1 until end of turn. / Each player sacrifices a creature
/// of their choice."
#[test]
fn dghor_bloodletter_shrinks_all_other_creatures() {
    let s = black(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[DGHOR_BLOODLETTER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DGHOR_BLOODLETTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&option(&c, P0, 0));
    assert!(c.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert_eq!(c.power(bear), Some(1));
    let me = c.find_on_battlefield(P0, &DGHOR_BLOODLETTER).unwrap();
    assert_eq!(c.power(me), Some(2), "other creatures only");
}

/// A creature that enters after D'Ghor's trigger resolved isn't shrunk
/// (rule 611.2c: the effect covers only creatures on the battlefield then).
#[test]
fn dghor_bloodletter_minus_one_does_not_reach_later_creatures() {
    let s = black(Scenario::new(), 6)
        .hand(P0, &[DGHOR_BLOODLETTER, FUGITIVE_LISTENER])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DGHOR_BLOODLETTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&option(&c, P0, 0));
    let c = drain(&cast(
        &c,
        P0,
        &FUGITIVE_LISTENER,
        vec![],
        Payment::from_pool(),
    ));
    let listener = c.find_on_battlefield(P0, &FUGITIVE_LISTENER).unwrap();
    assert_eq!(c.power(listener), Some(3));
    assert_eq!(c.toughness(listener), Some(1), "no -1/-1");
}

#[test]
fn dghor_bloodletter_makes_each_player_sacrifice() {
    let s = black(Scenario::new(), 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[DGHOR_BLOODLETTER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DGHOR_BLOODLETTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 1);
    let c = drain(&c);
    // P0 chooses between the Bear and Bloodletter itself.
    let c = drain(&choose(&c, P0, vec![bear]));
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(c.find_on_battlefield(P0, &DGHOR_BLOODLETTER).is_some());
    assert!(c.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

/// The Destruction of Praxis: "All creatures get -X/-X until end of turn,
/// where X is the number of differently named lands you control. If X is 6
/// or more, create two 2/1 red Klingon Warrior creature tokens with haste."
#[test]
fn the_destruction_of_praxis_scales_with_land_names() {
    let s = black(Scenario::new(), 5)
        .battlefield(
            P0,
            &[PLAINS, PLAINS, ISLAND, FOREST, BEAR_CUB, SHIVAN_DRAGON],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THE_DESTRUCTION_OF_PRAXIS])
        .build();
    let c = cast(
        &s,
        P0,
        &THE_DESTRUCTION_OF_PRAXIS,
        vec![],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let dragon = c.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    assert_eq!(c.power(dragon), Some(2), "-3/-3");
    assert_eq!(count_of(&c, P0, &cards::token_ids::KLINGON_WARRIOR), 0);
}

#[test]
fn the_destruction_of_praxis_makes_klingons_at_six_names() {
    let s = black(Scenario::new(), 5)
        .battlefield(
            P0,
            &[
                PLAINS,
                ISLAND,
                SWAMP,
                MOUNTAIN,
                FOREST,
                COMMAND_TOWER,
                SHIVAN_DRAGON,
            ],
        )
        .hand(P0, &[THE_DESTRUCTION_OF_PRAXIS])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_DESTRUCTION_OF_PRAXIS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &SHIVAN_DRAGON).is_none());
    assert_eq!(count_of(&c, P0, &cards::token_ids::KLINGON_WARRIOR), 2);
}

/// De-evolve: "Enchanted creature gets -4/-0, can't block, and is a
/// Salamander. Threshold — At the beginning of each upkeep, if there are
/// seven or more cards in your graveyard, exile enchanted creature."
#[test]
fn de_evolve_shrinks_and_stops_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
        .attached(P0, &DE_EVOLVE, P0, &SHIVAN_DRAGON)
        .build();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(dragon), Some(1));
    let ch = s.characteristics(dragon).unwrap();
    assert!(ch.has_subtype("Salamander") && !ch.has_subtype("Dragon"));
    assert!(s.has_keyword(dragon, Keyword::Flying), "abilities stay");
    let attacker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let a = attack(&s, P1, &[attacker], P0);
    let a = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blockers = |b: ObjectId| {
        apply(
            &a,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blockers(dragon).is_err(), "can't block");
    let r = blockers(grizzly);
    assert!(r.is_ok(), "{:?}", r.err());
}

#[test]
fn de_evolve_exiles_with_threshold_at_each_upkeep() {
    let run = |cards: usize| {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P1, &[SHIVAN_DRAGON])
            .attached(P0, &DE_EVOLVE, P1, &SHIVAN_DRAGON)
            .graveyard(P0, &vec![PLAINS; cards])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
        drain(&s)
    };
    let c = run(7);
    assert!(c.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    exiled(&c, &SHIVAN_DRAGON);
    let c = run(6);
    assert!(c.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
}

/// De-evolve triggers at each upkeep, including its controller's own.
#[test]
fn de_evolve_exiles_at_its_controllers_upkeep_too() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .attached(P0, &DE_EVOLVE, P1, &SHIVAN_DRAGON)
        .graveyard(P0, &vec![PLAINS; 7])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
    let c = drain(&s);
    assert!(c.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    exiled(&c, &SHIVAN_DRAGON);
}

/// De-evolve: the threshold is an intervening "if" (603.4), rechecked as the
/// trigger resolves: with the graveyard down to six, nothing is exiled.
#[test]
fn de_evolve_threshold_is_rechecked_on_resolution() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .attached(P0, &DE_EVOLVE, P1, &SHIVAN_DRAGON)
        .graveyard(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[RELENTLESS_DREDNOK])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "the threshold trigger is on the stack");
    // The active player (P1) has priority first.
    let s = act(&s, GameAction::pass(P1));
    let dred = s.find_in_graveyard(P0, &RELENTLESS_DREDNOK).unwrap();
    let i = ability_index(&s, dred, "Exile this card from your graveyard");
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let s = activate(&s, P0, dred, i, vec![], Payment::tap(&swamps)).unwrap();
    let c = drain(&s);
    assert!(
        c.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some(),
        "six cards in the graveyard: the trigger does nothing"
    );
}

/// Eject the Warp Core: "Kicker—Sacrifice an artifact or creature. Target
/// creature gets -2/-2 until end of turn. If this spell was kicked, that
/// creature gets -6/-6 until end of turn instead."
#[test]
fn eject_the_warp_core_is_minus_two_or_minus_six_when_kicked() {
    let s = black(Scenario::new(), 2)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EJECT_THE_WARP_CORE])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = cast_on(&s, &EJECT_THE_WARP_CORE, giant);
    assert_eq!(c.power(giant), Some(1));
    let kick = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(bear),
        ],
        ..Payment::from_pool()
    };
    let c = drain(&cast(&s, P0, &EJECT_THE_WARP_CORE, vec![obj(giant)], kick));
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_none(), "sacrificed");
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none(), "-6/-6");
}

/// Fugitive Listener: "When this creature enters, each opponent discards a
/// card."
#[test]
fn fugitive_listener_makes_the_opponent_discard() {
    let s = black(Scenario::new(), 3)
        .hand(P0, &[FUGITIVE_LISTENER])
        .hand(P1, &[PLAINS, SHOCK])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &FUGITIVE_LISTENER,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let plains = c.find_in_hand(P1, &PLAINS).unwrap();
    let c = choose(&c, P1, vec![plains]);
    assert!(c.find_in_graveyard(P1, &PLAINS).is_some());
    assert_eq!(c.player(P1).hand.len(), 1);
}

/// General Chang, Cold Warrior: "{1}, Sacrifice a creature: Put a +1/+1
/// counter on each Klingon you control."
#[test]
fn general_chang_pumps_every_klingon_you_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(
            P0,
            &[
                GENERAL_CHANG_COLD_WARRIOR,
                BATTLE_SCARRED_SURVIVALIST,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[CHADICH_INVESTIGATOR])
        .build();
    let chang = s
        .find_on_battlefield(P0, &GENERAL_CHANG_COLD_WARRIOR)
        .unwrap();
    let surv = s
        .find_on_battlefield(P0, &BATTLE_SCARRED_SURVIVALIST)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &CHADICH_INVESTIGATOR).unwrap();
    let i = ability_index(&s, chang, "Put a +1/+1 counter on each Klingon");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let c = drain(&activate(&s, P0, chang, i, vec![], pay(bear)).unwrap());
    // The Survivalist also grows for the sacrificed Bear dying.
    assert_eq!((plus(&c, chang), plus(&c, surv)), (1, 2));
    assert_eq!(plus(&c, theirs), 0);
    // Sacrificing a Klingon itself: it doesn't get a counter.
    let c = drain(&activate(&s, P0, chang, i, vec![], pay(surv)).unwrap());
    assert_eq!(plus(&c, chang), 1);
}

/// Georgiou, Terran Emperor: "You don't lose the game for having 0 or less
/// life. At the beginning of your end step, you lose 3 life and draw a card.
/// Then if your life total is 0 or less, create ten 1/1 red Officer creature
/// tokens."
#[test]
fn georgiou_makes_officers_when_at_zero_or_less() {
    let run = |life: i32| {
        let s = black(Scenario::new(), 0)
            .battlefield(P0, &[GEORGIOU_TERRAN_EMPEROR])
            .life(P0, life)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 1);
        resolve_top(&s)
    };
    let c = run(2);
    assert_eq!(c.player(P0).life, -1);
    assert_eq!(c.status, GameStatus::InProgress, "no loss at 0 or less");
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 10);
    assert_eq!(c.player(P0).hand.len(), 1);
    let c = run(10);
    assert_eq!(c.player(P0).life, 7);
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 0);
    let c = run(3);
    assert_eq!(c.player(P0).life, 0);
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 10);
}

/// A Good Day to Die: "Target creature gets +2/+0 until end of turn. When
/// that creature dies this turn, you draw a card."
#[test]
fn a_good_day_to_die_draws_when_the_creature_dies() {
    let s = black(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[A_GOOD_DAY_TO_DIE, TERROR])
        .library(P0, &[PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = cast_on(&s, &A_GOOD_DAY_TO_DIE, bear);
    assert_eq!(c.power(bear), Some(4));
    assert_eq!(in_hand(&c, P0, &PLAINS), 0, "it hasn't died");
    let c = cast_on(&c, &TERROR, bear);
    assert_eq!(in_hand(&c, P0, &PLAINS), 1);
}

/// Grand Nagus Zek: "Grand Nagus Zek gets +1/+1 for each Treasure you
/// control. Whenever another creature dies, create a Treasure token. This
/// ability triggers only once each turn."
#[test]
fn grand_nagus_zek_grows_and_makes_one_treasure_a_turn() {
    let s = black(Scenario::new(), 4)
        .battlefield(P0, &[GRAND_NAGUS_ZEK])
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[TERROR, TERROR])
        .build();
    let zek = s.find_on_battlefield(P0, &GRAND_NAGUS_ZEK).unwrap();
    assert_eq!((s.power(zek), s.toughness(zek)), (Some(2), Some(2)));
    let g = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = cast_on(&s, &TERROR, g);
    assert_eq!(count_of(&c, P0, &cards::token_ids::TREASURE), 2);
    assert_eq!(c.power(zek), Some(3));
    let c = cast_on(&c, &TERROR, b);
    assert_eq!(
        count_of(&c, P0, &cards::token_ids::TREASURE),
        2,
        "once a turn"
    );
}

/// Gul Dukat, Colonial Prefect: "At the beginning of each end step, each
/// opponent loses life equal to the life that player lost this turn. You gain
/// life equal to the life lost this way."
#[test]
fn gul_dukat_doubles_the_life_an_opponent_lost() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GUL_DUKAT_COLONIAL_PREFECT])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 18);
    let c = advance_until(&c, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let c = resolve_top(&c);
    assert_eq!(c.player(P1).life, 16);
    assert_eq!(c.player(P0).life, 22);
}

#[test]
fn gul_dukat_does_nothing_when_no_life_was_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[GUL_DUKAT_COLONIAL_PREFECT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let c = drain(&c);
    assert_eq!((c.player(P0).life, c.player(P1).life), (20, 20));
}

/// He's Dead, Jim: "Destroy target creature. Surveil 1."
#[test]
fn hes_dead_jim_destroys_and_surveils() {
    let s = black(Scenario::new(), 4)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HES_DEAD_JIM])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = cast(&s, P0, &HES_DEAD_JIM, vec![obj(bear)], Payment::from_pool());
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let top = c.player(P0).library[0];
    let c = choose(&c, P0, vec![top]);
    assert_eq!(
        c.player(P0).graveyard.len(),
        2,
        "the spell and the surveilled card"
    );
}

/// Hive Mind Coprocessor: "Artifact creatures you control have 'Whenever this
/// creature deals combat damage to a player, you may pay 1 life. If you do,
/// draw a card.'"
#[test]
fn hive_mind_coprocessor_lets_artifact_creatures_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[HIVE_MIND_COPROCESSOR, ASSEMBLY_SPECIALIST, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS])
        .unknown_library(P1, 5)
        .build();
    let spec = s.find_on_battlefield(P0, &ASSEMBLY_SPECIALIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hit = hit_unblocked(&s, spec);
    let paid = pay(&resolve_top(&hit), P0, Some(Payment::default()));
    assert_eq!(in_hand(&paid, P0, &PLAINS), 1);
    assert_eq!(paid.player(P0).life, 19);
    let declined = pay(&resolve_top(&hit), P0, None);
    assert_eq!(in_hand(&declined, P0, &PLAINS), 0);
    assert_eq!(declined.player(P0).life, 20);
    // A non-artifact creature gets nothing.
    assert!(hit_unblocked(&s, bear).stack.is_empty());
}

/// Impossible Choice: "Choose one — Surgical Separation — Destroy target
/// creature. Its controller creates two 1/1 red Officer creature tokens. /
/// Remain Fused — You draw two cards and each player loses 2 life."
#[test]
fn impossible_choice_gives_the_victim_officers() {
    let s = black(Scenario::new(), 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[IMPOSSIBLE_CHOICE])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &IMPOSSIBLE_CHOICE,
        vec![obj(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(c.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(count_of(&c, P1, &cards::token_ids::OFFICER), 2);
    assert_eq!(count_of(&c, P0, &cards::token_ids::OFFICER), 0);
}

#[test]
fn impossible_choice_remain_fused_draws_and_drains_everyone() {
    let s = black(Scenario::new(), 3)
        .hand(P0, &[IMPOSSIBLE_CHOICE])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &IMPOSSIBLE_CHOICE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(in_hand(&c, P0, &PLAINS), 2);
    assert_eq!((c.player(P0).life, c.player(P1).life), (18, 18));
}

/// In the Pale Moonlight: "I — Each opponent sacrifices a nontoken creature
/// of their choice. II — Investigate. III — You may sacrifice an artifact or
/// creature. If you do, create two 2/2 black Romulan creature tokens."
#[test]
fn in_the_pale_moonlight_runs_its_three_chapters() {
    let s = black(Scenario::new(), 5)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token(&cards::token_ids::BORG))
        .hand(P0, &[IN_THE_PALE_MOONLIGHT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &IN_THE_PALE_MOONLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    // The token isn't eligible: the Grizzly Bears go.
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(count_of(&c, P1, &cards::token_ids::BORG), 1);
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    assert_eq!(count_of(&c, P0, &cards::token_ids::CLUE), 1);
    let c = advance_until(&c, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    let bear = c.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Declined: nothing happens.
    let declined = choose(&c, P0, vec![]);
    assert_eq!(count_of(&declined, P0, &cards::token_ids::ROMULAN), 0);
    let c = choose(&c, P0, vec![bear]);
    assert_eq!(count_of(&c, P0, &cards::token_ids::ROMULAN), 2);
    assert!(c.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Kai Winn, Faithless Leader: "As Kai Winn enters, choose a nonland card
/// name. Whenever an opponent casts a spell with the chosen name or activates
/// an ability of a source with the chosen name, that player loses 3 life."
#[test]
fn kai_winn_punishes_casting_the_chosen_name() {
    let s = black(Scenario::new(), 2)
        .mana(P1, ManaType::Red, 2)
        .hand(P0, &[KAI_WINN_FAITHLESS_LEADER])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &KAI_WINN_FAITHLESS_LEADER,
        vec![],
        Payment::from_pool(),
    ));
    enter_choice_for(&c, &KAI_WINN_FAITHLESS_LEADER);
    let c = name(&c, P0, "Lightning Bolt");
    let c = act(&c, GameAction::pass(P0));
    // Another name: no loss.
    let other = drain(&cast(
        &c,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(other.player(P1).life, 20);
    // The chosen name: 3 life.
    let hit = drain(&cast(
        &c,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(hit.player(P1).life, 17);
}

#[test]
fn kai_winn_punishes_activating_an_ability_including_mana_abilities() {
    let s = black(Scenario::new(), 2)
        .hand(P0, &[KAI_WINN_FAITHLESS_LEADER])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &KAI_WINN_FAITHLESS_LEADER,
        vec![],
        Payment::from_pool(),
    ));
    let c = name(&c, P0, "Llanowar Elves");
    let c = act(&c, GameAction::pass(P0));
    let c = activate_for_mana(&c, P1, elves, 0, Payment::default(), ManaType::Green)
        .or_else(|_| activate(&c, P1, elves, 0, vec![], Payment::default()))
        .unwrap();
    let c = drain(&c);
    assert_eq!(c.player(P1).life, 17);
}

/// Khan, Vengeful Heart: "When Khan enters, you may sacrifice another creature
/// or artifact. If you do, draw two cards. You may cast this card from exile."
#[test]
fn khan_draws_two_when_you_sacrifice_another_permanent() {
    let s = black(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KHAN_VENGEFUL_HEART])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &KHAN_VENGEFUL_HEART,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let declined = pay_sacrifice(&c, vec![]);
    assert_eq!(in_hand(&declined, P0, &PLAINS), 0);
    let c = pay_sacrifice(&c, vec![bear]);
    assert_eq!(in_hand(&c, P0, &PLAINS), 2);
    assert!(c.find_on_battlefield(P0, &KHAN_VENGEFUL_HEART).is_some());
}

fn pay_sacrifice(s: &GameState, objects: Vec<ObjectId>) -> GameState {
    choose(s, P0, objects)
}

#[test]
fn khan_can_be_cast_from_exile() {
    let s = black(Scenario::new(), 4)
        .exile(P0, &[KHAN_VENGEFUL_HEART])
        .build();
    let khan = exiled(&s, &KHAN_VENGEFUL_HEART);
    let c = cast_from(&s, P0, khan, vec![], Payment::from_pool()).unwrap();
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &KHAN_VENGEFUL_HEART).is_some());
}

/// Organic Avulsion Unit: "{2}: Artifact creatures you control gain menace
/// until end of turn."
#[test]
fn organic_avulsion_unit_gives_artifact_creatures_menace() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[ORGANIC_AVULSION_UNIT, ASSEMBLY_SPECIALIST, BEAR_CUB])
        .battlefield(P1, &[ANDROMEDAN_AUTOMATONS])
        .build();
    let unit = s.find_on_battlefield(P0, &ORGANIC_AVULSION_UNIT).unwrap();
    let i = ability_index(&s, unit, "gain menace");
    let c = resolve_top(&activate(&s, P0, unit, i, vec![], Payment::from_pool()).unwrap());
    let id = |p: PlayerId, card: &OracleId| c.find_on_battlefield(p, card).unwrap();
    assert!(c.has_keyword(unit, Keyword::Menace));
    assert!(c.has_keyword(id(P0, &ASSEMBLY_SPECIALIST), Keyword::Menace));
    assert!(!c.has_keyword(id(P0, &BEAR_CUB), Keyword::Menace));
    assert!(!c.has_keyword(id(P1, &ANDROMEDAN_AUTOMATONS), Keyword::Menace));
}

/// Overflow Submatrix: "Once during each of your turns, you may cast an
/// artifact creature spell from your graveyard. If you cast a spell this way,
/// that artifact creature enters with a finality counter on it."
#[test]
fn overflow_submatrix_recasts_one_artifact_creature_a_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 6)
        .battlefield(P0, &[OVERFLOW_SUBMATRIX])
        .graveyard(
            P0,
            &[
                ASSEMBLY_SPECIALIST,
                ANDROMEDAN_AUTOMATONS,
                BEAR_CUB,
                SWIFTFOOT_BOOTS,
            ],
        )
        .build();
    let gy = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    for no in [BEAR_CUB, SWIFTFOOT_BOOTS] {
        assert!(
            cast_from(&s, P0, gy(&no), vec![], Payment::from_pool()).is_err(),
            "artifact creature spells only"
        );
    }
    let c = cast_from(
        &s,
        P0,
        gy(&ASSEMBLY_SPECIALIST),
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let c = drain(&c);
    let spec = c.find_on_battlefield(P0, &ASSEMBLY_SPECIALIST).unwrap();
    assert_eq!(c.object(spec).unwrap().counter(&CounterKind::finality()), 1);
    // Once each turn.
    let other = c.find_in_graveyard(P0, &ANDROMEDAN_AUTOMATONS).unwrap();
    assert!(cast_from(&c, P0, other, vec![], Payment::from_pool()).is_err());
}

/// Relentless Drednok: "Lifelink. {2}{B}, Exile this card from your
/// graveyard: You draw a card and lose 1 life."
#[test]
fn relentless_drednok_draws_from_the_graveyard() {
    let s = black(Scenario::new(), 3)
        .graveyard(P0, &[RELENTLESS_DREDNOK])
        .library(P0, &[PLAINS])
        .build();
    let dred = s.find_in_graveyard(P0, &RELENTLESS_DREDNOK).unwrap();
    let i = ability_index(&s, dred, "Exile this card from your graveyard");
    let c = resolve_top(&activate(&s, P0, dred, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(in_hand(&c, P0, &PLAINS), 1);
    assert_eq!(c.player(P0).life, 19);
    exiled(&c, &RELENTLESS_DREDNOK);
    // It works only from the graveyard.
    let b = black(Scenario::new(), 3)
        .battlefield(P0, &[RELENTLESS_DREDNOK])
        .build();
    let d = b.find_on_battlefield(P0, &RELENTLESS_DREDNOK).unwrap();
    assert!(b.has_keyword(d, Keyword::Lifelink));
    assert!(activate(&b, P0, d, i, vec![], Payment::from_pool()).is_err());
}

/// Resistance Is Futile: "Choose one — Destroy target nonartifact creature. /
/// Return target artifact creature card with mana value 3 or less from your
/// graveyard to the battlefield."
#[test]
fn resistance_is_futile_destroys_only_nonartifact_creatures() {
    let s = black(Scenario::new(), 2)
        .battlefield(P1, &[BEAR_CUB, ASSEMBLY_SPECIALIST])
        .hand(P0, &[RESISTANCE_IS_FUTILE])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let spec = s.find_on_battlefield(P1, &ASSEMBLY_SPECIALIST).unwrap();
    let id = s.find_in_hand(P0, &RESISTANCE_IS_FUTILE).unwrap();
    let try_cast_at = |t: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, id)
                .targets(vec![obj(t)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_cast_at(spec).is_err());
    let c = resolve_top(&try_cast_at(bear).unwrap());
    assert!(c.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn resistance_is_futile_reanimates_a_cheap_artifact_creature() {
    let s = black(Scenario::new(), 2)
        .graveyard(P0, &[ASSEMBLY_SPECIALIST, DOT_7_REPAIR_SQUAD, BEAR_CUB])
        .hand(P0, &[RESISTANCE_IS_FUTILE])
        .build();
    let id = s.find_in_hand(P0, &RESISTANCE_IS_FUTILE).unwrap();
    let cast_at = |c: &OracleId| {
        apply(
            &s,
            GameAction::cast(P0, id)
                .targets(vec![obj(s.find_in_graveyard(P0, c).unwrap())])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_at(&DOT_7_REPAIR_SQUAD).is_err(), "mana value 4");
    assert!(cast_at(&BEAR_CUB).is_err(), "not an artifact");
    let c = resolve_top(&cast_at(&ASSEMBLY_SPECIALIST).unwrap());
    assert!(c.find_on_battlefield(P0, &ASSEMBLY_SPECIALIST).is_some());
}

/// Rogue Artificial Intelligence: "When this creature enters, choose one —
/// You gain 3 life. / Surveil 2. Basic landcycling {2}"
#[test]
fn rogue_artificial_intelligence_gains_life_or_surveils() {
    let s = black(Scenario::new(), 6)
        .hand(P0, &[ROGUE_ARTIFICIAL_INTELLIGENCE])
        .library(P0, &[PLAINS, ISLAND, FOREST])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ROGUE_ARTIFICIAL_INTELLIGENCE,
        vec![],
        Payment::from_pool(),
    ));
    let life = drain(&option(&c, P0, 0));
    assert_eq!(life.player(P0).life, 23);
    let sv = option(&c, P0, 1);
    let sv = drain(&sv);
    assert!(matches!(
        sv.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = sv.player(P0).library[0];
    let sv = choose(&sv, P0, vec![top]);
    assert!(sv.player(P0).graveyard.len() == 1);
}

#[test]
fn rogue_artificial_intelligence_basic_landcycles() {
    let s = black(Scenario::new(), 2)
        .hand(P0, &[ROGUE_ARTIFICIAL_INTELLIGENCE])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let card = s.find_in_hand(P0, &ROGUE_ARTIFICIAL_INTELLIGENCE).unwrap();
    let i = ability_index(&s, card, "cycling");
    let c = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    let c = choose(&c, P0, vec![forest]);
    assert_eq!(in_hand(&c, P0, &FOREST), 1);
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

fn refused_targets(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

/// Salt Vampire: "Lifelink. When this creature enters, look at target
/// opponent's hand. You may choose a nonland card from it. If you do, that
/// player exiles that card, then draws a card."
#[test]
fn salt_vampire_exiles_a_nonland_card_and_the_opponent_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .hand(P0, &[SALT_VAMPIRE])
        .hand(P1, &[BEAR_CUB, FOREST])
        .unknown_library(P1, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SALT_VAMPIRE, vec![], Payment::from_pool()));
    let vampire = s.find_on_battlefield(P0, &SALT_VAMPIRE).unwrap();
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nonland card"
    );
    // "You may": declining exiles nothing and nobody draws.
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P1).hand.len(), 2);
    assert_eq!(declined.player(P1).library.len(), 4);
    let taken = choose(&s, P0, vec![bear]);
    assert!(taken.find_in_hand(P1, &BEAR_CUB).is_none());
    exiled(&taken, &BEAR_CUB);
    assert_eq!(taken.player(P1).hand.len(), 2, "Forest and the card drawn");
    assert_eq!(taken.player(P1).library.len(), 3);
}

/// Sela, Tal Shiar Paradox: "Whenever Sela attacks, exile up to one target
/// card from a graveyard. Whenever one or more cards leave your graveyard,
/// create a tapped 2/2 black Romulan creature token."
#[test]
fn sela_exiles_graveyard_cards_and_makes_romulans_when_yours_leave() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SELA_TAL_SHIAR_PARADOX])
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[SERRA_ANGEL])
            .build()
    };
    let romulans = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Romulan Token")
            .map(|o| (o.id, o.tapped))
            .collect::<Vec<_>>()
    };
    let s = position();
    let sela = s.find_on_battlefield(P0, &SELA_TAL_SHIAR_PARADOX).unwrap();
    let mine = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[sela], P1);
    let s = resolve_all(&choose_targets(&s, P0, vec![obj(mine)]));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let r = romulans(&s);
    assert_eq!(r.len(), 1);
    assert!(r[0].1, "tapped");
    // An opponent's card leaving doesn't count.
    let s = position();
    let sela = s.find_on_battlefield(P0, &SELA_TAL_SHIAR_PARADOX).unwrap();
    let theirs = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[sela], P1);
    let s = resolve_all(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert!(romulans(&s).is_empty());
    // Up to one: none chosen.
    let s = position();
    let sela = s.find_on_battlefield(P0, &SELA_TAL_SHIAR_PARADOX).unwrap();
    let s = resolve_all(&choose_targets(&attack(&s, P0, &[sela], P1), P0, vec![]));
    assert!(romulans(&s).is_empty());
}

/// Storied Veteran: "This creature can't block. You may cast this card from
/// your graveyard. If you do, it enters with a finality counter on it."
#[test]
fn storied_veteran_returns_from_the_graveyard_with_a_finality_counter() {
    let finality =
        |s: &GameState, id: ObjectId| s.object(id).unwrap().counter(&CounterKind::finality());
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .graveyard(P0, &[STORIED_VETERAN])
        .build();
    let card = s.find_in_graveyard(P0, &STORIED_VETERAN).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let vet = s.find_on_battlefield(P0, &STORIED_VETERAN).unwrap();
    assert_eq!(finality(&s, vet), 1);
    // From hand: no counter.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[STORIED_VETERAN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORIED_VETERAN,
        vec![],
        Payment::from_pool(),
    ));
    let vet = s.find_on_battlefield(P0, &STORIED_VETERAN).unwrap();
    assert_eq!(finality(&s, vet), 0);
    // It can't block.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORIED_VETERAN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let vet = s.find_on_battlefield(P0, &STORIED_VETERAN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: vet,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Stray from History: "Choose one — Return one or two target creature
/// and/or Spacecraft cards from your graveyard to your hand; or target
/// opponent reveals their hand, you choose a nonland card from it, exile
/// that card."
#[test]
fn stray_from_history_returns_cards_or_takes_a_nonland_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[STRAY_FROM_HISTORY])
        .graveyard(P0, &[BEAR_CUB, ENTERPRISE_NX_01, SET_PHASERS_TO])
        .hand(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let ship = s.find_in_graveyard(P0, &ENTERPRISE_NX_01).unwrap();
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    assert!(try_mode(&s, &STRAY_FROM_HISTORY, vec![obj(phasers)], 0).is_err());
    let one = resolve_top(&try_mode(&s, &STRAY_FROM_HISTORY, vec![obj(ship)], 0).unwrap());
    assert!(one.find_in_hand(P0, &ENTERPRISE_NX_01).is_some());
    let two =
        resolve_top(&try_mode(&s, &STRAY_FROM_HISTORY, vec![obj(bear), obj(ship)], 0).unwrap());
    assert!(two.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(two.find_in_hand(P0, &ENTERPRISE_NX_01).is_some());
    // Repair the Timeline.
    let s = resolve_top(&try_mode(&s, &STRAY_FROM_HISTORY, vec![Target::Player(P1)], 1).unwrap());
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Tal Shiar Operative: "Whenever this creature attacks, choose one —
/// target creature you control gains deathtouch until end of turn; or
/// surveil 1."
#[test]
fn tal_shiar_operative_grants_deathtouch_or_surveils() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TAL_SHIAR_OPERATIVE, BEAR_CUB])
            .library(P0, &[PLAINS, FOREST])
            .build()
    };
    let s = position();
    let op = s.find_on_battlefield(P0, &TAL_SHIAR_OPERATIVE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = attack(&s, P0, &[op], P1);
    assert!(matches!(a.pending, Some(Decision::TriggerMode { .. })));
    let a = resolve_top(&choose_targets(&option(&a, P0, 0), P0, vec![obj(bear)]));
    assert!(a.has_keyword(bear, Keyword::Deathtouch));
    let b = resolve_top(&option(&attack(&position(), P0, &[op], P1), P0, 1));
    assert!(matches!(b.pending, Some(Decision::EffectChoice { .. })));
    let top = *b.player(P0).library.first().unwrap();
    let b = choose(&b, P0, vec![top]);
    assert_eq!(b.player(P0).graveyard.len(), 1);
}

/// Tenacious Drone: "When this creature dies, create a 1/1 colorless Borg
/// artifact creature token."
#[test]
fn tenacious_drone_leaves_a_borg_token() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[TENACIOUS_DRONE])
        .build();
    let drone = s.find_on_battlefield(P0, &TENACIOUS_DRONE).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(drone)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TENACIOUS_DRONE).is_none());
    let borg = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Borg Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(borg), s.toughness(borg)), (Some(1), Some(1)));
    assert!(s.is_creature(borg));
}

/// Test of Loyalty: "Choose one — Exile target card from a graveyard. Draw
/// a card; or return target creature card from your graveyard to your hand."
#[test]
fn test_of_loyalty_exiles_and_draws_or_returns_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[TEST_OF_LOYALTY])
        .graveyard(P0, &[BEAR_CUB, SET_PHASERS_TO])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    let a = resolve_top(&try_mode(&s, &TEST_OF_LOYALTY, vec![obj(angel)], 0).unwrap());
    exiled(&a, &SERRA_ANGEL);
    assert_eq!(a.player(P0).hand.len(), 1, "drew a card");
    let b = resolve_top(&try_mode(&s, &TEST_OF_LOYALTY, vec![obj(bear)], 1).unwrap());
    assert!(b.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(try_mode(&s, &TEST_OF_LOYALTY, vec![obj(angel)], 1).is_err());
    assert!(try_mode(&s, &TEST_OF_LOYALTY, vec![obj(phasers)], 1).is_err());
}

/// U.S.S. Reliant, From Hell's Heart: "Whenever U.S.S. Reliant enters or
/// deals combat damage to a player, return target creature card with mana
/// value 4 or less from your graveyard to the battlefield with a finality
/// counter on it. Station. 10+ | Flying"
#[test]
fn reliant_reanimates_small_creatures_with_a_finality_counter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[U_S_S_RELIANT_FROM_HELLS_HEART])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &U_S_S_RELIANT_FROM_HELLS_HEART,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, angel), "mana value 5");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(bear).unwrap().counter(&CounterKind::finality()), 1);
    // At 10 charge counters it is a creature that flies and deals combat
    // damage.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[U_S_S_RELIANT_FROM_HELLS_HEART])
        .counters(
            P0,
            &U_S_S_RELIANT_FROM_HELLS_HEART,
            mtg_engine::mechanics::station::charge(),
            10,
        )
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_RELIANT_FROM_HELLS_HEART)
        .unwrap();
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[ship], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 16);
}

/// Vengeance Mission: "Whenever a creature dies, put a quest counter on this
/// enchantment. Target opponent loses 1 life. That player loses 2 life
/// instead if there are seven or more quest counters on this enchantment."
#[test]
fn vengeance_mission_drains_more_at_seven_quest_counters() {
    let run = |counters: u32| {
        let mut s = Scenario::new()
            .mana(P0, ManaType::Red, 1)
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[VENGEANCE_MISSION])
            .battlefield(P1, &[BEAR_CUB]);
        if counters > 0 {
            s = s.counters(P0, &VENGEANCE_MISSION, quest(), counters);
        }
        let s = s.build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(bear)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        let mission = s.find_on_battlefield(P0, &VENGEANCE_MISSION).unwrap();
        (
            s.player(P1).life,
            s.object(mission).unwrap().counter(&quest()),
        )
    };
    assert_eq!(run(0), (19, 1));
    assert_eq!(run(5), (19, 6));
    assert_eq!(run(6), (18, 7), "this is the seventh counter");
}

/// Death Is Irrelevant assimilates a creature card from an opponent's
/// graveyard at your end step (rule 701.72b): under your control, a +1/+1
/// counter, a Borg artifact creature — so indestructible under its own
/// static ability.
#[test]
fn death_is_irrelevant_assimilates_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_IS_IRRELEVANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("assimilated");
    let c = s.characteristics(bear).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Borg"));
    assert!(!c.has_subtype("Bear"));
    assert_eq!(s.power(bear), Some(3), "a +1/+1 counter");
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Elim Garak drains 2 whenever you choose a modal spell's mode (rule
/// 700.17).
#[test]
fn elim_garak_drains_when_you_face_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[ELIM_GARAK_SIMPLE_TAILOR])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Casts Boros Charm choosing its "permanents you control gain
/// indestructible" mode: a dilemma faced (rule 700.17), with no target.
fn face_a_dilemma(s: &GameState) -> GameState {
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    act(
        s,
        GameAction::cast(P0, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Obsidian Order Operative drains 1 whenever you face a dilemma.
#[test]
fn obsidian_order_operative_drains_on_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_ORDER_OPERATIVE])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&face_a_dilemma(&s));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Gabriel Lorca's dilemma trigger works from the graveyard (rule
/// 113.6k): paying {B} returns it to hand.
#[test]
fn gabriel_lorca_returns_from_the_graveyard_on_a_dilemma() {
    let s = Scenario::new()
        .graveyard(P0, &[GABRIEL_LORCA_MIRROR_MENACE])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = face_a_dilemma(&s);
    assert_eq!(s.stack.len(), 2, "the trigger is above the charm");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        s.find_in_hand(P0, &GABRIEL_LORCA_MIRROR_MENACE).is_some(),
        "returned to hand"
    );
}

/// Tell Me What You See: the opponent declines to let you draw, so they
/// lose 4 and you surveil 1; a dilemma lets you return it to hand.
#[test]
fn tell_me_what_you_see_punishes_and_returns_on_a_dilemma() {
    let s = Scenario::new()
        .hand(P0, &[TELL_ME_WHAT_YOU_SEE, BOROS_CHARM])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TELL_ME_WHAT_YOU_SEE,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    // P1 chooses the second option: no draw.
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_hand(P0, &ISLAND).is_none(), "no card drawn");
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected the surveil, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    let s = choose(&s, P0, vec![]);
    let s = resolve_top(&face_a_dilemma(&s));
    let s = option(&s, P0, 1);
    assert!(
        s.find_in_hand(P0, &TELL_ME_WHAT_YOU_SEE).is_some(),
        "returned to hand"
    );
}

/// Pattern Buffer Preservation: "Look at the top two cards of your library.
/// Put one of them into your hand and the other into your graveyard. Beam me
/// up {1}{B}"
#[test]
fn pattern_buffer_preservation_takes_one_of_two() {
    let position = |graveyard: bool| {
        let s = Scenario::new()
            .mana(P0, ManaType::Black, 2)
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[PLAINS, FOREST, ISLAND]);
        let s = if graveyard {
            s.graveyard(P0, &[PATTERN_BUFFER_PRESERVATION])
        } else {
            s.hand(P0, &[PATTERN_BUFFER_PRESERVATION])
        };
        s.build()
    };
    let s = position(false);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATTERN_BUFFER_PRESERVATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top two"
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some(), "the other");
    assert_eq!(s.player(P0).library.len(), 1);
    // Beam me up {1}{B}: the same cost.
    let s = position(true);
    let card = s
        .find_in_graveyard(P0, &PATTERN_BUFFER_PRESERVATION)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let beam = Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(bear)],
        ..Payment::from_pool()
    };
    let cast = cast_from(&s, P0, card, vec![], beam).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty());
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(
        s.find_in_graveyard(P0, &PATTERN_BUFFER_PRESERVATION)
            .is_none()
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref()
                == Some(&PATTERN_BUFFER_PRESERVATION))
    );
}
