//! Behaviour tests for the black March of the Machine (MOM) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::defense())
}

/// Casts Etched Host Doombringer and chooses its second mode targeting
/// `battle`.
fn doombringer_on(s: &GameState, battle: ObjectId) -> GameState {
    let s = try_cast(
        s,
        P0,
        &ETCHED_HOST_DOOMBRINGER,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(battle)]);
    resolve_top(&s)
}

/// Etched Host Doombringer, second mode: "Choose target battle. If an
/// opponent protects it, remove three defense counters from it. Otherwise,
/// put three defense counters on it."
#[test]
fn etched_host_doombringer_removes_or_adds_defense_by_protector() {
    // Your own Siege: an opponent protects it, so three come off.
    let s = Scenario::new()
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .hand(P0, &[ETCHED_HOST_DOOMBRINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s = doombringer_on(&s, b);
    assert_eq!(defense(&s, b), 2);

    // An opponent's Siege, which you protect: three more go on.
    let s = Scenario::new()
        .battlefield(P1, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .hand(P0, &[ETCHED_HOST_DOOMBRINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let b = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert_eq!(s.object(b).unwrap().protector, Some(P0));
    let s = doombringer_on(&s, b);
    assert_eq!(defense(&s, b), 8);
}

/// Etched Host Doombringer, first mode: "Target opponent loses 2 life and
/// you gain 2 life."
#[test]
fn etched_host_doombringer_drains_two() {
    let s = Scenario::new()
        .hand(P0, &[ETCHED_HOST_DOOMBRINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = try_cast(
        &s,
        P0,
        &ETCHED_HOST_DOOMBRINGER,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Gitaxian Mindstinger: "Whenever this creature deals combat damage to a
/// player or battle, draw a card." — once for a battle it attacks.
#[test]
fn gitaxian_mindstinger_draws_on_combat_damage_to_a_battle() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER])
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .library(P0, &[ISLAND, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let agent = s
        .find_on_battlefield(P0, &AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER)
        .unwrap();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: agent,
                target: AttackTarget::Battle(b),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(defense(&s, b), 2);
}

/// Gitaxian Mindstinger: combat damage to a player draws too.
#[test]
fn gitaxian_mindstinger_draws_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER])
        .library(P0, &[ISLAND, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let agent = s
        .find_on_battlefield(P0, &AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER)
        .unwrap();
    let s = attack(&s, P0, &[agent], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 17);
}

/// Aetherblade Agent: "{4}{U/P}: Transform this creature. Activate only as
/// a sorcery." — paying 2 life for the Phyrexian blue.
#[test]
fn aetherblade_agent_transforms_paying_life() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let agent = s
        .find_on_battlefield(P0, &AETHERBLADE_AGENT_GITAXIAN_MINDSTINGER)
        .unwrap();
    let index = ability_index(&s, agent, "Transform this creature");
    let s = activate(
        &s,
        P0,
        agent,
        index,
        vec![],
        Payment {
            phyrexian_life: 1,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, agent), "Gitaxian Mindstinger");
    assert_eq!(s.player(P0).life, 18);
}

/// Invasion of Fiora: "When this Siege enters, choose one or both —
/// Destroy all legendary creatures. / Destroy all nonlegendary creatures."
/// Choosing only the first destroys only the legendary creature.
#[test]
fn invasion_of_fiora_destroys_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ZURGO_AND_OJUTAI])
        .hand(P0, &[INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let Some(Decision::TriggerMode {
        choose_none: Some(done),
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a second mode choice, got {:?}", s.pending);
    };
    let s = resolve_top(&option(&s, P0, done));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &ZURGO_AND_OJUTAI).is_none());
}

/// Marchesa, Resolute Monarch: "Whenever Marchesa attacks, remove all
/// counters from up to one target permanent."
#[test]
fn marchesa_removes_all_counters_when_attacking() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .step(Step::DeclareAttackers)
        .build();
    let marchesa = s
        .find_on_battlefield(P0, &INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[marchesa], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Marchesa: "At the beginning of your upkeep, if you haven't been dealt
/// combat damage since your last turn, you draw a card and you lose 1
/// life." Unharmed during the opponent's turn: it triggers.
#[test]
fn marchesa_draws_if_you_werent_dealt_combat_damage_since_your_last_turn() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield_transformed(P0, &[INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[SWAMP; 3])
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Marchesa: dealt combat damage during the opponent's turn, it doesn't
/// trigger.
#[test]
fn marchesa_doesnt_draw_after_combat_damage_to_you() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[SWAMP; 3])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).life, 18, "only the Bear's damage");
    assert_eq!(s.player(P0).hand.len(), 1, "only the draw step's card");
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn convoking(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::from_pool()
    }
}

/// Archpriest of Shadows: deathtouch, and "Backup 1" gives another creature
/// deathtouch and the damage trigger until end of turn; that creature then
/// returns a creature card from your graveyard when it connects.
#[test]
fn archpriest_of_shadows_backup_grants_deathtouch_and_the_reanimation_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[ARCHPRIEST_OF_SHADOWS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCHPRIEST_OF_SHADOWS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let archpriest = s.find_on_battlefield(P0, &ARCHPRIEST_OF_SHADOWS).unwrap();
    assert!(s.has_keyword(archpriest, Keyword::Deathtouch));
    // The creature with the granted trigger attacks and connects.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let angel = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Ayara, Widow of the Realm: "{T}, Sacrifice another creature or artifact:
/// Ayara deals X damage to target opponent or battle and you gain X life,
/// where X is the sacrificed permanent's mana value."
#[test]
fn ayara_widow_drains_for_the_sacrificed_mana_value() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN, SERRA_ANGEL],
        )
        .build();
    let ayara = s
        .find_on_battlefield(P0, &AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, ayara, "Sacrifice another creature or artifact");
    let s = activate(
        &s,
        P0,
        ayara,
        index,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(angel)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15, "Serra Angel has mana value 5");
    assert_eq!(s.player(P0).life, 25);
    assert!(s.object(ayara).unwrap().tapped);
}

/// Ayara, Widow of the Realm: it can't sacrifice itself, and only an opponent
/// or a battle is a target.
#[test]
fn ayara_widow_cant_sacrifice_itself_or_target_you() {
    let s = Scenario::new()
        .battlefield(P0, &[AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN])
        .build();
    let ayara = s
        .find_on_battlefield(P0, &AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN)
        .unwrap();
    let index = ability_index(&s, ayara, "Sacrifice another creature or artifact");
    let attempt = activate(
        &s,
        P0,
        ayara,
        index,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(ayara)],
            ..Payment::from_pool()
        },
    );
    assert!(attempt.is_err());
}

/// Ayara, Furnace Queen: at the beginning of combat on your turn, return up
/// to one artifact or creature card from your graveyard to the battlefield; it
/// has haste and is exiled at the next end step.
#[test]
fn ayara_furnace_queen_reanimates_temporarily_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let angel = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Ayara, Furnace Queen: "It gains haste" states no duration (rule
/// 611.2a), so if the delayed exile is countered the creature keeps haste
/// after the turn ends.
#[test]
fn ayara_furnace_queen_haste_lasts_past_the_turn() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN])
        .battlefield(P0, &[ISLAND])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[STIFLE])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let angel = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let exile = s.stack[0].ability_id.unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STIFLE,
        vec![Target::Object(exile)],
        Payment::tap(&[island]),
    ));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.has_keyword(angel, Keyword::Haste));
}

/// Ayara, Widow of the Realm: "{5}{R/P}: Transform Ayara."
#[test]
fn ayara_widow_transforms_into_the_furnace_queen() {
    let s = Scenario::new()
        .battlefield(P0, &[AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ayara = s
        .find_on_battlefield(P0, &AYARA_WIDOW_OF_THE_REALM_AYARA_FURNACE_QUEEN)
        .unwrap();
    let index = ability_index(&s, ayara, "Transform Ayara");
    let s = resolve_top(&activate(&s, P0, ayara, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, ayara), "Ayara, Furnace Queen");
    assert_eq!((s.power(ayara), s.toughness(ayara)), (Some(4), Some(4)));
}

/// Bladed Battle-Fan: flash; when it enters, attach it to a creature you
/// control, which gains indestructible until end of turn; +1/+0.
#[test]
fn bladed_battle_fan_attaches_and_grants_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BLADED_BATTLE_FAN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADED_BATTLE_FAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let fan = s.find_on_battlefield(P0, &BLADED_BATTLE_FAN).unwrap();
    assert_eq!(s.object(fan).unwrap().attached_to, Some(bears));
}

/// Blightreaper Thallid: transforming ({3}{G/P}) creates a Phyrexian Saproling
/// as it becomes Blightsower Thallid, and another when it dies.
#[test]
fn blightreaper_thallid_makes_saprolings_when_it_transforms_and_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTREAPER_THALLID_BLIGHTSOWER_THALLID])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let thallid = s
        .find_on_battlefield(P0, &BLIGHTREAPER_THALLID_BLIGHTSOWER_THALLID)
        .unwrap();
    let index = ability_index(&s, thallid, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, thallid, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, thallid), "Blightsower Thallid");
    let s = resolve_top(&s);
    let saprolings = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Phyrexian Saproling Token")
            .count()
    };
    assert_eq!(saprolings(&s), 1);
    // Blightsower Thallid is a 3/3: a Lightning Bolt kills it, and it leaves
    // a second Saproling.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thallid)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(saprolings(&s), 2);
}

/// Bloated Processor: "Sacrifice another Phyrexian: Put a +1/+1 counter on
/// this creature." and incubates X (its power) when it dies.
#[test]
fn bloated_processor_grows_by_sacrificing_phyrexians_and_incubates_when_it_dies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BLOATED_PROCESSOR, ALABASTER_HOST_SANCTIFIER, GRIZZLY_BEARS],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let processor = s.find_on_battlefield(P0, &BLOATED_PROCESSOR).unwrap();
    let sanctifier = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, processor, "Sacrifice another Phyrexian");
    // A Grizzly Bears isn't a Phyrexian.
    assert!(
        activate(
            &s,
            P0,
            processor,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            processor,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sanctifier)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, processor), 1);
    assert_eq!(s.power(processor), Some(4));
    // Killed with 4 power: incubate 4.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(processor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 4);
}

/// Breach the Multiverse: each player mills ten, you take a creature or
/// planeswalker card from each graveyard, and your creatures are Phyrexians.
#[test]
fn breach_the_multiverse_reanimates_from_each_graveyard() {
    // Two creature cards in each graveyard, so each choice is asked.
    let mut mine = vec![GRIZZLY_BEARS, BEAR_CUB];
    mine.extend(vec![FOREST; 8]);
    let mut theirs = vec![SERRA_ANGEL, SAVANNAH_LIONS];
    theirs.extend(vec![ISLAND; 8]);
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BREACH_THE_MULTIVERSE])
        .library(P0, &mine)
        .library(P1, &theirs)
        .mana(P0, ManaType::Black, 7)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BREACH_THE_MULTIVERSE,
        vec![],
        Payment::from_pool(),
    ));
    // One choice per player's graveyard.
    let bears = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = choose(&s, P0, vec![bears]);
    let angel = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    for id in [bears, angel, cub] {
        assert!(s.characteristics(id).unwrap().has_subtype("Phyrexian"));
    }
}

/// Collective Nightmare: target creature gets -3/-3 until end of turn.
#[test]
fn collective_nightmare_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[COLLECTIVE_NIGHTMARE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLLECTIVE_NIGHTMARE,
        vec![Target::Object(angel)],
        convoking(vec![cub]),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(s.object(cub).unwrap().tapped);
}

/// Compleated Huntmaster: "{1}, {T}, Sacrifice another creature or artifact:
/// Incubate 3."
#[test]
fn compleated_huntmaster_sacrifices_for_incubate_three() {
    let s = Scenario::new()
        .battlefield(P0, &[COMPLEATED_HUNTMASTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let huntmaster = s.find_on_battlefield(P0, &COMPLEATED_HUNTMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, huntmaster, "Incubate 3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            huntmaster,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Consuming Aetherborn: "Backup 1" granting lifelink.
#[test]
fn consuming_aetherborn_backup_grants_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CONSUMING_AETHERBORN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_AETHERBORN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Deadly Derision: destroys a creature or planeswalker and creates a
/// Treasure.
#[test]
fn deadly_derision_destroys_and_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEADLY_DERISION])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_DERISION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Dreg Recycler: "{T}, Sacrifice an artifact or creature: Each opponent loses
/// 1 life and you gain 1 life."
#[test]
fn dreg_recycler_drains_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[DREG_RECYCLER, GRIZZLY_BEARS])
        .build();
    let recycler = s.find_on_battlefield(P0, &DREG_RECYCLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, recycler, "Sacrifice an artifact or creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            recycler,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Etched Familiar: an artifact creature that drains 2 when it dies.
#[test]
fn etched_familiar_drains_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ETCHED_FAMILIAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let familiar = s.find_on_battlefield(P0, &ETCHED_FAMILIAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(familiar)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Failed Conversion: -4/-4, and surveil 2 when the enchanted creature dies.
#[test]
fn failed_conversion_kills_and_surveils() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FAILED_CONVERSION])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAILED_CONVERSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Surveil 2: put the Forest in the graveyard.
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Final Flourish: -2/-2, or -6/-6 when kicked by sacrificing an artifact or
/// creature.
#[test]
fn final_flourish_is_bigger_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_FLOURISH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &FINAL_FLOURISH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (plain.power(angel), plain.toughness(angel)),
        (Some(2), Some(2))
    );
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &FINAL_FLOURISH,
        vec![Target::Object(angel)],
        kicked_with(cub),
    ));
    assert!(kicked.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(kicked.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Kicking with a sacrifice: the creature sacrificed rides in the payment.
fn kicked_with(sacrificed: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(sacrificed),
        ],
        ..Payment::from_pool()
    }
}

/// Flitting Guerrilla: when it dies each player mills two; you may exile it,
/// and when you do, put a creature or battle card from your graveyard on top
/// of your library.
#[test]
fn flitting_guerrilla_exiles_itself_to_put_a_creature_card_on_top() {
    let s = Scenario::new()
        .battlefield(P0, &[FLITTING_GUERRILLA])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .library(P1, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let guerrilla = s.find_on_battlefield(P0, &FLITTING_GUERRILLA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(guerrilla)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    // "You may exile this card": yes.
    let s = option(&s, P0, 1);
    let angel = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Serra Angel"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Flitting Guerrilla")
    );
}

/// Flitting Guerrilla: declining to exile it does nothing more.
#[test]
fn flitting_guerrilla_declined_leaves_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FLITTING_GUERRILLA])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .library(P1, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let guerrilla = s.find_on_battlefield(P0, &FLITTING_GUERRILLA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(guerrilla)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Flitting Guerrilla")
    );
}

/// Gift of Compleation: incubate 3, then surveil 1 whenever a Phyrexian you
/// control dies.
#[test]
fn gift_of_compleation_incubates_and_surveils_for_dying_phyrexians() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_HOST_SANCTIFIER, GRIZZLY_BEARS])
        .hand(P0, &[GIFT_OF_COMPLEATION, LIGHTNING_BOLT, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let sanctifier = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_COMPLEATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
    // A non-Phyrexian dies: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    // A Phyrexian dies: surveil 1.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sanctifier)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Glistening Deluge: -1/-1 for all creatures, an additional -2/-2 for green
/// and/or white creatures.
#[test]
fn glistening_deluge_hits_green_and_white_creatures_harder() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[ETCHED_FAMILIAR, COLOSSAL_DREADMAW])
        .hand(P0, &[GLISTENING_DELUGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let familiar = s.find_on_battlefield(P1, &ETCHED_FAMILIAR).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLISTENING_DELUGE,
        vec![],
        Payment::from_pool(),
    ));
    // Grizzly Bears (green 2/2): -3/-3, dies.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Serra Angel (white 4/4): 1/1.
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    // Etched Familiar (black 3/2): 2/1.
    assert_eq!(
        (s.power(familiar), s.toughness(familiar)),
        (Some(2), Some(1))
    );
    // Colossal Dreadmaw (green 6/6): 3/3.
    assert_eq!(
        (s.power(dreadmaw), s.toughness(dreadmaw)),
        (Some(3), Some(3))
    );
}

/// Gloomfang Mauler: "Swampcycling {2}", "Backup 2" granting menace.
#[test]
fn gloomfang_mauler_backs_up_with_two_counters_and_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GLOOMFANG_MAULER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLOOMFANG_MAULER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.has_keyword(bears, Keyword::Menace));
    // Swampcycling isn't granted.
    let mauler = s.find_on_battlefield(P0, &GLOOMFANG_MAULER).unwrap();
    assert!(!s.has_keyword(mauler, Keyword::Haste));
}

#[test]
fn gloomfang_mauler_swampcycling() {
    let s = Scenario::new()
        .hand(P0, &[GLOOMFANG_MAULER])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &GLOOMFANG_MAULER).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, card, index)
            .payment(Payment::from_pool())
            .build(),
    ));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Grafted Butcher: when it enters Phyrexians you control gain menace until
/// end of turn; other Phyrexians get +1/+1; it can come back from the
/// graveyard for {3}{B} and a sacrifice.
#[test]
fn grafted_butcher_grants_menace_and_pumps_other_phyrexians() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_HOST_SANCTIFIER, GRIZZLY_BEARS])
        .hand(P0, &[GRAFTED_BUTCHER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let sanctifier = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAFTED_BUTCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let butcher = s.find_on_battlefield(P0, &GRAFTED_BUTCHER).unwrap();
    assert!(s.has_keyword(sanctifier, Keyword::Menace));
    assert!(s.has_keyword(butcher, Keyword::Menace));
    assert!(!s.has_keyword(bears, Keyword::Menace));
    assert_eq!(s.power(sanctifier), Some(3));
    assert_eq!(s.power(butcher), Some(2), "other Phyrexians only");
}

#[test]
fn grafted_butcher_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRAFTED_BUTCHER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let butcher = s.player(P0).graveyard[0];
    let index = ability_index(&s, butcher, "Return this card from your graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            butcher,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRAFTED_BUTCHER).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Hoarding Broodlord: search for a card, exile it face down, and play it
/// from exile; spells you cast from exile have convoke.
#[test]
fn hoarding_broodlord_exiles_a_card_to_play_with_convoke() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[HOARDING_BROODLORD])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let creatures: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOARDING_BROODLORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    // The card is exiled face down and may be played.
    let card = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().owner == P0)
        .unwrap();
    // Grizzly Bears ({1}{G}) paid entirely by convoke from exile: the
    // Broodlord gives it convoke.
    let s = resolve_top(&cast_from(&s, P0, card, vec![], convoking(creatures.clone())).unwrap());
    assert!(creatures.iter().all(|c| s.object(*c).unwrap().tapped));
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
            .count(),
        2
    );
}

/// Ichor Drinker: lifelink; {B}, exile it from your graveyard: incubate 2 at
/// sorcery speed.
#[test]
fn ichor_drinker_incubates_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[ICHOR_DRINKER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let drinker = s.player(P0).graveyard[0];
    let index = ability_index(&s, drinker, "Incubate 2");
    let s = resolve_top(&activate(&s, P0, drinker, index, vec![], Payment::from_pool()).unwrap());
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Ichor Drinker")
    );
}

/// Ichor Shade: at your end step, a +1/+1 counter if an artifact or creature
/// was put into a graveyard from the battlefield this turn.
#[test]
fn ichor_shade_grows_if_something_died_this_turn() {
    let build = |kill: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ICHOR_SHADE])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        if kill {
            sc = sc.hand(P0, &[LIGHTNING_BOLT]).mana(P0, ManaType::Red, 1);
        }
        sc.build()
    };
    for kill in [false, true] {
        let s = build(kill);
        let shade = s.find_on_battlefield(P0, &ICHOR_SHADE).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = if kill {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(plus_counters(&s, shade), u32::from(kill));
    }
}

/// Invasion of Eldraine: target opponent discards two cards.
#[test]
fn invasion_of_eldraine_makes_the_opponent_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_ELDRAINE_PRICKLE_FAERIES])
        .hand(P1, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ELDRAINE_PRICKLE_FAERIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![forest, island]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Prickle Faeries: at the beginning of each opponent's upkeep, if that
/// player has two or fewer cards in hand, it deals 2 damage to them.
#[test]
fn prickle_faeries_pings_an_opponent_with_few_cards_in_hand() {
    for (cards, damage) in [(2usize, 2), (3, 0)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::Untap)
            .battlefield_transformed(P0, &[INVASION_OF_ELDRAINE_PRICKLE_FAERIES])
            .unknown_hand(P1, cards)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && (!s.stack.is_empty() || s.priority.is_some())
        });
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).life, 20 - damage, "{cards} cards in hand");
    }
}

/// Invasion of Innistrad: flash; target creature an opponent controls gets
/// -13/-13 until end of turn.
#[test]
fn invasion_of_innistrad_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Deluge of the Dead: two Zombie tokens; "{2}{B}: Exile target card from a
/// graveyard. If it was a creature card, create a 2/2 black Zombie".
#[test]
fn deluge_of_the_dead_makes_zombies() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD])
        .graveyard(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let deluge = s
        .find_on_battlefield(P0, &INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD)
        .unwrap();
    let index = ability_index(&s, deluge, "Exile target card from a graveyard");
    let angel = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let forest = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let zombies = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Zombie Token")
            .count()
    };
    let s = resolve_top(
        &activate(
            &s,
            P0,
            deluge,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(zombies(&s), 0, "a land card makes no Zombie");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            deluge,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(zombies(&s), 1);
    assert!(s.player(P1).graveyard.is_empty());
}

/// A 5/5 vanilla attacker for defeating a battle.
fn giant() -> CardDefinition {
    CardDefinition::creature(
        OracleId::from_static("test-mom-giant"),
        "Test Giant",
        "{4}",
        &["Giant"],
        5,
        5,
    )
}

/// Invasion of Innistrad defeated: it's exiled and cast transformed, and
/// Deluge of the Dead creates two 2/2 Zombie tokens as it enters.
#[test]
fn invasion_of_innistrad_defeated_becomes_deluge_of_the_dead_with_two_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD])
        .permanent(P0, giant())
        .step(Step::DeclareAttackers)
        .build();
    let battle = s
        .find_on_battlefield(P0, &INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD)
        .unwrap();
    let attacker = s
        .find_on_battlefield(P0, &OracleId::from_static("test-mom-giant"))
        .unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Battle(battle),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let card = exiled(&s, &INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    let deluge = s
        .find_on_battlefield(P0, &INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD)
        .unwrap();
    assert_eq!(face_name(&s, deluge), "Deluge of the Dead");
    let s = resolve_top(&s);
    let zombies = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 2);
}

/// Invasion of Ulgrotha: 3 damage to any other target and 3 life.
#[test]
fn invasion_of_ulgrotha_deals_three_and_gains_three() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let siege = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR,
        vec![],
        Payment::from_pool(),
    ));
    let siege_id = siege
        .find_on_battlefield(P0, &INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR)
        .unwrap();
    // The Siege itself isn't a legal target ("any other target").
    assert!(
        apply(
            &siege,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(siege_id)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&siege, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 23);
}

/// Grandmother Ravi Sengir: whenever a creature an opponent controls dies, a
/// +1/+1 counter and 1 life.
#[test]
fn grandmother_ravi_sengir_grows_when_an_opponents_creature_dies() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ravi = s
        .find_on_battlefield(P0, &INVASION_OF_ULGROTHA_GRANDMOTHER_RAVI_SENGIR)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Your own creature dying: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, ravi), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, ravi), 1);
    assert_eq!(s.player(P0).life, 21);
}

/// Merciless Repurposing: exile target creature and incubate 3.
#[test]
fn merciless_repurposing_exiles_and_incubates() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MERCILESS_REPURPOSING])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCILESS_REPURPOSING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
}

/// Mirrodin Avenged: destroy target creature that was dealt damage this turn
/// (not an undamaged one), then draw.
#[test]
fn mirrodin_avenged_needs_a_creature_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, MIRRODIN_AVENGED])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIRRODIN_AVENGED,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Damage the Angel (survives), then destroy it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &MIRRODIN_AVENGED,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRRODIN_AVENGED,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Nezumi Freewheeler: menace; each player mills three when it enters.
#[test]
fn nezumi_freewheeler_mills_each_player_three() {
    let s = Scenario::new()
        .hand(P0, &[NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Hideous Fleshwheeler: when it transforms into it, put target permanent
/// card with mana value 2 or less from a graveyard onto the battlefield under
/// your control.
#[test]
fn nezumi_freewheeler_transforms_and_reanimates_a_cheap_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER])
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let wheeler = s
        .find_on_battlefield(P0, &NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER)
        .unwrap();
    let index = ability_index(&s, wheeler, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, wheeler, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, wheeler), "Hideous Fleshwheeler");
    let bears = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let angel = s
        .player(P1)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    // Mana value 5 is too much.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().controller, P0);
}

/// Nezumi Informant: each opponent discards a card.
#[test]
fn nezumi_informant_makes_the_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[NEZUMI_INFORMANT])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEZUMI_INFORMANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Pile On: destroy target creature or planeswalker, then surveil 2.
#[test]
fn pile_on_destroys_and_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PILE_ON])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let tappers: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILE_ON,
        vec![Target::Object(angel)],
        convoking(tappers),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Render Inert: remove up to five counters from target permanent, then draw.
#[test]
fn render_inert_removes_counters_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 7)
        .hand(P0, &[RENDER_INERT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENDER_INERT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // Remove five of the seven counters.
    let s = option(&s, P0, 5);
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Scorn-Blade Berserker: backup 1 grants "{1}, Sacrifice this creature: Draw
/// a card." until end of turn.
#[test]
fn scorn_blade_berserker_backup_grants_the_sacrifice_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SCORN_BLADE_BERSERKER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORN_BLADE_BERSERKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let index = ability_index(&s, bears, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, bears, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Traumatic Revelation: choose a creature or battle card from their hand and
/// they discard it; if you don't, incubate 3.
#[test]
fn traumatic_revelation_discards_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIC_REVELATION])
        .hand(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAUMATIC_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_none());
}

#[test]
fn traumatic_revelation_incubates_when_you_choose_nothing() {
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIC_REVELATION])
        .hand(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAUMATIC_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P1).hand.len(), 2);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
}

#[test]
fn traumatic_revelation_incubates_when_their_hand_has_no_creature_or_battle() {
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIC_REVELATION])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAUMATIC_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_some());
}

/// Unseal the Necropolis: each player mills three, then you return up to two
/// creature cards from your graveyard to your hand.
#[test]
fn unseal_the_necropolis_mills_and_returns_creatures() {
    let s = Scenario::new()
        .hand(P0, &[UNSEAL_THE_NECROPOLIS])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .library(P1, &[SAVANNAH_LIONS, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSEAL_THE_NECROPOLIS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let bears = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let angel = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![bears, angel]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_none());
}

/// Vanquish the Weak: destroy target creature with power 3 or less.
#[test]
fn vanquish_the_weak_needs_power_three_or_less() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[VANQUISH_THE_WEAK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VANQUISH_THE_WEAK,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VANQUISH_THE_WEAK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Injector Crocodile: incubate 3 when it dies; swampcycling {2}.
#[test]
fn injector_crocodile_incubates_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INJECTOR_CROCODILE])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let croc = s.find_on_battlefield(P0, &INJECTOR_CROCODILE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(croc)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
}

#[test]
fn injector_crocodile_swampcycling() {
    let s = Scenario::new()
        .hand(P0, &[INJECTOR_CROCODILE])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &INJECTOR_CROCODILE).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, card, index)
            .payment(Payment::from_pool())
            .build(),
    ));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Seer of Stolen Sight: surveil 1 when artifacts and/or creatures you
/// control are put into a graveyard, once for a group.
#[test]
fn seer_of_stolen_sight_surveils_when_your_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[SEER_OF_STOLEN_SIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Their creature: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Terror of Towashi: deathtouch; when it attacks you may pay {3}{B}; when you
/// do, return a creature card from your graveyard to the battlefield, which is
/// a Phyrexian in addition.
#[test]
fn terror_of_towashi_reanimates_a_phyrexian_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[TERROR_OF_TOWASHI])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let terror = s.find_on_battlefield(P0, &TERROR_OF_TOWASHI).unwrap();
    assert!(s.has_keyword(terror, Keyword::Deathtouch));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[terror], P1);
    s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let bears = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.characteristics(bears).unwrap().has_subtype("Phyrexian"));
}

#[test]
fn terror_of_towashi_does_nothing_when_you_dont_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[TERROR_OF_TOWASHI])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let terror = s.find_on_battlefield(P0, &TERROR_OF_TOWASHI).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[terror], P1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Tenured Oilcaster: +3/+0 with eight or more cards in an opponent's
/// graveyard; each player mills a card when it attacks or blocks.
#[test]
fn tenured_oilcaster_grows_with_a_full_opponent_graveyard() {
    let build = |cards: usize| {
        Scenario::new()
            .battlefield(P0, &[TENURED_OILCASTER])
            .graveyard(P1, &vec![FOREST; cards])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = build(7);
    let oilcaster = s.find_on_battlefield(P0, &TENURED_OILCASTER).unwrap();
    assert_eq!(s.power(oilcaster), Some(2));
    let s = build(8);
    let oilcaster = s.find_on_battlefield(P0, &TENURED_OILCASTER).unwrap();
    assert_eq!(s.power(oilcaster), Some(5));
    // Attacking: each player mills a card.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[oilcaster], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 9);
}

/// Sheoldred: "When Sheoldred enters, each opponent sacrifices a nontoken
/// creature or planeswalker of their choice."
#[test]
fn sheoldred_makes_the_opponent_sacrifice_a_nontoken_creature_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[SHEOLDRED_THE_TRUE_SCRIPTURES])
        .mana(P0, ManaType::Black, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHEOLDRED_THE_TRUE_SCRIPTURES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Sheoldred: "{4}{B}: Exile Sheoldred, then return it to the battlefield
/// transformed" only with eight or more cards in an opponent's graveyard.
#[test]
fn sheoldred_transforms_only_with_eight_cards_in_their_graveyard() {
    let build = |cards: usize| {
        Scenario::new()
            .battlefield(P0, &[SHEOLDRED_THE_TRUE_SCRIPTURES])
            .graveyard(P1, &vec![FOREST; cards])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build(7);
    let sheoldred = s
        .find_on_battlefield(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES)
        .unwrap();
    let index = ability_index(&s, sheoldred, "Exile Sheoldred");
    assert!(activate(&s, P0, sheoldred, index, vec![], Payment::from_pool()).is_err());
    let s = build(8);
    let sheoldred = s
        .find_on_battlefield(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, sheoldred, index, vec![], Payment::from_pool()).unwrap());
    let saga = s
        .find_on_battlefield(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES)
        .unwrap();
    assert_eq!(face_name(&s, saga), "The True Scriptures");
}

/// The True Scriptures I (as it enters): destroy up to one target creature or
/// planeswalker that each opponent controls.
#[test]
fn the_true_scriptures_chapter_one_destroys_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHEOLDRED_THE_TRUE_SCRIPTURES])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .graveyard(P1, &vec![FOREST; 8])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let sheoldred = s
        .find_on_battlefield(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES)
        .unwrap();
    let index = ability_index(&s, sheoldred, "Exile Sheoldred");
    let s = resolve_top(&activate(&s, P0, sheoldred, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// The True Scriptures II: each opponent discards three cards, then mills
/// three cards.
#[test]
fn the_true_scriptures_chapter_two_discards_and_mills() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[SHEOLDRED_THE_TRUE_SCRIPTURES])
        .hand(P1, &[FOREST, ISLAND, PLAINS, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let plains = s.find_in_hand(P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![forest, island, plains]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 6);
}

/// The True Scriptures III: put all creature cards from all graveyards onto
/// the battlefield under your control, then return it front face up.
#[test]
fn the_true_scriptures_chapter_three_reanimates_everything() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[SHEOLDRED_THE_TRUE_SCRIPTURES])
        .counters(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES, CounterKind::lore(), 1)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let sheoldred = s
        .find_on_battlefield(P0, &SHEOLDRED_THE_TRUE_SCRIPTURES)
        .unwrap();
    assert_eq!(face_name(&s, sheoldred), "Sheoldred");
}
