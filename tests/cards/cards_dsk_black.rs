//! Behaviour tests for the black Duskmourn: House of Horror (DSK) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts Grievous Wound on P1.
fn grievous_wound_on_p1(life: i32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[GRIEVOUS_WOUND, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .life(P1, life)
        .build();
    let card = s.find_in_hand(P0, &GRIEVOUS_WOUND).unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    resolve_top(&s)
}

/// Grievous Wound: "Enchanted player can't gain life."
#[test]
fn grievous_wound_stops_the_enchanted_players_life_gain() {
    let s = grievous_wound_on_p1(20);
    assert!(s.cant_gain_life(P1));
    assert!(!s.cant_gain_life(P0));
}

/// Grievous Wound: "Whenever enchanted player is dealt damage, they lose
/// half their life, rounded up." 15 after the Bolt: they lose 8.
#[test]
fn grievous_wound_halves_the_enchanted_players_life_when_damaged() {
    let s = grievous_wound_on_p1(18);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 7);
}

/// Grievous Wound's ruling: two creatures' combat damage dealt at the same
/// time triggers it once (rule 603.2c): 20 - 4 = 16, then half, to 8.
#[test]
fn grievous_wound_triggers_once_for_simultaneous_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[GRIEVOUS_WOUND])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIEVOUS_WOUND,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(BEAR_CUB))
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &bears, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.stack.len(), 1, "one trigger for both Bears");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 8);
}

/// Nowhere to Run on the battlefield for P0, P1 with Gladecover Scout
/// (hexproof) and Tolarian Terror (ward {2}), P0 with a Lightning Bolt.
fn nowhere_to_run_against(card: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[NOWHERE_TO_RUN])
        .battlefield(P1, &[GLADECOVER_SCOUT, TOLARIAN_TERROR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let target = s.find_on_battlefield(P1, card).unwrap();
    cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
}

/// Nowhere to Run: "Creatures your opponents control can be the targets of
/// spells and abilities as though they didn't have hexproof."
#[test]
fn nowhere_to_run_lets_you_target_hexproof_creatures() {
    let s = nowhere_to_run_against(&GLADECOVER_SCOUT);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GLADECOVER_SCOUT).is_some());
}

/// Nowhere to Run: "Ward abilities of those creatures don't trigger."
#[test]
fn nowhere_to_run_stops_their_ward() {
    let s = nowhere_to_run_against(&TOLARIAN_TERROR);
    assert_eq!(s.stack.len(), 1, "no ward trigger");
}

/// Nowhere to Run: "When this enchantment enters, target creature an
/// opponent controls gets -3/-3 until end of turn."
#[test]
fn nowhere_to_run_shrinks_a_creature_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[TOLARIAN_TERROR])
        .hand(P0, &[NOWHERE_TO_RUN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(&s, P0, &NOWHERE_TO_RUN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let terror = s.find_on_battlefield(P1, &TOLARIAN_TERROR).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(terror)]);
    assert_eq!(s.stack.len(), 1, "its ward doesn't trigger either");
    let s = resolve_top(&s);
    assert_eq!(s.toughness(terror), Some(2));
}

/// The card P1 owns exiled with Valgavoth, by oracle id.
fn exiled_with_valgavoth(s: &GameState, card: &OracleId) -> Option<ObjectId> {
    let valgavoth = s.find_on_battlefield(P0, &VALGAVOTH_TERROR_EATER).unwrap();
    s.object(valgavoth)
        .unwrap()
        .exiled_with
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
        })
}

/// Valgavoth, Terror Eater: "If a card you didn't control would be put
/// into an opponent's graveyard from anywhere, exile it instead. During
/// your turn, you may play cards exiled with Valgavoth. If you cast a spell
/// this way, pay life equal to its mana value rather than pay its mana
/// cost." An opponent's dying creature and the Bolt that killed it (P0's
/// own) part ways: the creature is exiled, P0's Bolt goes to P0's graveyard.
#[test]
fn valgavoth_exiles_the_opponents_dying_creature_and_lets_you_cast_it_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[VALGAVOTH_TERROR_EATER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let exiled = exiled_with_valgavoth(&s, &BEAR_CUB).expect("exiled with Valgavoth");
    assert!(cast_from(&s, P0, exiled, vec![], Payment::default()).is_err());
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    let s = cast_from(&s, P0, exiled, vec![], life).unwrap();
    assert_eq!(s.player(P0).life, 18, "Bear Cub's mana value is 2");
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(bear).unwrap().owner, P1);
}

/// Valgavoth: "from anywhere": a card the opponent discards and the spell
/// they cast are exiled too; only during your turn may you play them.
#[test]
fn valgavoth_exiles_the_opponents_cards_from_any_zone() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VALGAVOTH_TERROR_EATER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    let bolt = exiled_with_valgavoth(&s, &LIGHTNING_BOLT).expect("exiled with Valgavoth");
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], life).is_err(),
        "not during the opponent's turn"
    );
}

/// Damage to another player doesn't trigger it.
#[test]
fn grievous_wound_ignores_damage_to_other_players() {
    let s = grievous_wound_on_p1(18);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
}

/// Appendage Amalgam: "Whenever this creature attacks, surveil 1."
#[test]
fn appendage_amalgam_surveils_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APPENDAGE_AMALGAM])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let amalgam = s.find_on_battlefield(P0, &APPENDAGE_AMALGAM).unwrap();
    let s = attack(&s, P0, &[amalgam], P1);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Appendage Amalgam: "Flash": it can be cast at instant speed, here in the
/// beginning of combat step with a creature on the stack's worth of timing.
#[test]
fn appendage_amalgam_has_flash() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[APPENDAGE_AMALGAM])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(&s, P0, &APPENDAGE_AMALGAM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Cackling Slasher: "This creature enters with a +1/+1 counter on it if a
/// creature died this turn." A creature died: 4/4.
#[test]
fn cackling_slasher_enters_with_a_counter_after_a_creature_died() {
    let s = Scenario::new()
        .creature_died_this_turn(true)
        .hand(P0, &[CACKLING_SLASHER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CACKLING_SLASHER,
        vec![],
        Payment::from_pool(),
    ));
    let slasher = s.find_on_battlefield(P0, &CACKLING_SLASHER).unwrap();
    assert_eq!(s.power(slasher), Some(4));
    assert!(s.has_keyword(slasher, Keyword::Deathtouch));
}

/// Cackling Slasher: no creature died this turn: a plain 3/3.
#[test]
fn cackling_slasher_enters_plain_when_no_creature_died() {
    let s = Scenario::new()
        .hand(P0, &[CACKLING_SLASHER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CACKLING_SLASHER,
        vec![],
        Payment::from_pool(),
    ));
    let slasher = s.find_on_battlefield(P0, &CACKLING_SLASHER).unwrap();
    assert_eq!(s.power(slasher), Some(3));
}

/// Give In to Violence: "Target creature gets +2/+2 and gains lifelink
/// until end of turn."
#[test]
fn give_in_to_violence_pumps_and_grants_lifelink() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIVE_IN_TO_VIOLENCE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIVE_IN_TO_VIOLENCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

/// Winter's Intervention: "deals 2 damage to target creature. You gain 2
/// life."
#[test]
fn winters_intervention_damages_a_creature_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WINTERS_INTERVENTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &WINTERS_INTERVENTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Withering Torment: "Destroy target creature or enchantment. You lose 2
/// life." It destroys an enchantment that isn't a creature, and refuses an
/// artifact.
#[test]
fn withering_torment_destroys_a_creature_or_enchantment_and_costs_life() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, KILLERS_MASK])
        .hand(P0, &[WITHERING_TORMENT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mask = s.find_on_battlefield(P1, &KILLERS_MASK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WITHERING_TORMENT,
            vec![Target::Object(mask)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact isn't a creature or enchantment"
    );
    let s = cast(
        &s,
        P0,
        &WITHERING_TORMENT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Withering Torment on an enchantment.
#[test]
fn withering_torment_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIEVOUS_WOUND])
        .hand(P0, &[WITHERING_TORMENT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wound = s.find_on_battlefield(P1, &GRIEVOUS_WOUND).unwrap();
    let s = cast(
        &s,
        P0,
        &WITHERING_TORMENT,
        vec![Target::Object(wound)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIEVOUS_WOUND).is_some());
}

/// Fear of Lost Teeth: "When this creature dies, it deals 1 damage to any
/// target and you gain 1 life."
#[test]
fn fear_of_lost_teeth_pings_and_gains_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_LOST_TEETH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_LOST_TEETH).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(fear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Fear of the Dark: "Whenever this creature attacks, if defending player
/// controls no Glimmer creatures, it gains menace and deathtouch until end
/// of turn." No Glimmers: both.
#[test]
fn fear_of_the_dark_gains_menace_and_deathtouch_without_glimmers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FEAR_OF_THE_DARK])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_THE_DARK).unwrap();
    let s = attack(&s, P0, &[fear], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(fear, Keyword::Menace));
    assert!(s.has_keyword(fear, Keyword::Deathtouch));
}

/// Fear of the Dark with a Glimmer on the defending player's side: no
/// trigger at all (the intervening "if").
#[test]
fn fear_of_the_dark_does_nothing_against_a_glimmer() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FEAR_OF_THE_DARK])
        .battlefield(P1, &[ENDURING_COURAGE])
        .build();
    let fear = s.find_on_battlefield(P0, &FEAR_OF_THE_DARK).unwrap();
    let s = attack(&s, P0, &[fear], P1);
    assert!(s.stack.is_empty());
    assert!(!s.has_keyword(fear, Keyword::Menace));
}

/// Fanatic of the Harrowing: "When this creature enters, each player
/// discards a card. If you discarded a card this way, draw a card."
#[test]
fn fanatic_of_the_harrowing_makes_each_player_discard_and_draws_if_you_did() {
    let s = Scenario::new()
        .hand(P0, &[FANATIC_OF_THE_HARROWING, FOREST])
        .hand(P1, &[ISLAND])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANATIC_OF_THE_HARROWING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Both have exactly one card to discard: it happens at once.
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew the Swamp");
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Fanatic of the Harrowing with an empty hand: nothing discarded by you,
/// so no draw (the opponent still discards).
#[test]
fn fanatic_of_the_harrowing_doesnt_draw_if_you_discarded_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FANATIC_OF_THE_HARROWING])
        .hand(P1, &[ISLAND])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANATIC_OF_THE_HARROWING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Commune with Evil: "Look at the top four cards of your library. Put one
/// of them into your hand and the rest into your graveyard. You gain 3
/// life."
#[test]
fn commune_with_evil_takes_one_of_four_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_EVIL])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMUNE_WITH_EVIL,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 4);
    let pick = looked[1];
    let s = choose(&s, P0, vec![pick]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "three milled and the spell"
    );
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 23);
}

/// Final Vengeance: "As an additional cost to cast this spell, sacrifice a
/// creature or enchantment. Exile target creature." Sacrificing an
/// enchantment is as good; no sacrifice, or an artifact, is refused.
#[test]
fn final_vengeance_sacrifices_a_creature_or_enchantment_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LEYLINE_OF_THE_VOID, KILLERS_MASK])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_VENGEANCE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let leyline = s.find_on_battlefield(P0, &LEYLINE_OF_THE_VOID).unwrap();
    let mask = s.find_on_battlefield(P0, &KILLERS_MASK).unwrap();
    let with = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &FINAL_VENGEANCE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "the sacrifice is a cost"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &FINAL_VENGEANCE,
            vec![Target::Object(angel)],
            with(mask)
        )
        .is_err(),
        "an artifact isn't a creature or enchantment"
    );
    let s = cast(
        &s,
        P0,
        &FINAL_VENGEANCE,
        vec![Target::Object(angel)],
        with(leyline),
    );
    assert!(s.find_in_graveyard(P0, &LEYLINE_OF_THE_VOID).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
}

/// Vile Mutilator: "As an additional cost to cast this spell, sacrifice a
/// creature or enchantment. ... When this creature enters, each opponent
/// sacrifices a nontoken enchantment of their choice, then sacrifices a
/// nontoken creature of their choice." Lands and other permanents stay.
#[test]
fn vile_mutilator_makes_the_opponent_sacrifice_an_enchantment_then_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(
            P1,
            &[LEYLINE_OF_THE_VOID, SERRA_ANGEL, KILLERS_MASK, FOREST],
        )
        .hand(P0, &[VILE_MUTILATOR])
        .mana(P0, ManaType::Black, 7)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &VILE_MUTILATOR,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &LEYLINE_OF_THE_VOID).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &KILLERS_MASK).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    let mutilator = s.find_on_battlefield(P0, &VILE_MUTILATOR).unwrap();
    assert!(s.has_keyword(mutilator, Keyword::Flying));
    assert!(s.has_keyword(mutilator, Keyword::Trample));
}

/// Killer's Mask: "When this Equipment enters, manifest dread, then attach
/// this Equipment to that creature. Equipped creature has menace."
#[test]
fn killers_mask_manifests_dread_and_attaches_to_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[KILLERS_MASK])
        .library(P0, &[LIGHTNING_BOLT, ISLAND, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &KILLERS_MASK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, vec![looked[0]]);
    let mask = s.find_on_battlefield(P0, &KILLERS_MASK).unwrap();
    let manifested = s.object(mask).unwrap().attached_to.expect("attached");
    assert!(s.object(manifested).unwrap().face_down);
    assert!(s.has_keyword(manifested, Keyword::Menace));
    assert_eq!(s.player(P0).graveyard.len(), 1, "the other card");
}

/// Killer's Mask: Equip {2} moves it onto another creature.
#[test]
fn killers_mask_equips_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KILLERS_MASK, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mask = s.find_on_battlefield(P0, &KILLERS_MASK).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = s
        .abilities_of(mask)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .expect("an equip ability");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mask,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Menace));
}

/// Innocuous Rat: "When this creature dies, manifest dread."
#[test]
fn innocuous_rat_manifests_dread_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INNOCUOUS_RAT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SERRA_ANGEL, ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rat = s.find_on_battlefield(P0, &INNOCUOUS_RAT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(rat)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, vec![looked[0]]);
    let manifested = *s.battlefield.last().unwrap();
    assert!(s.object(manifested).unwrap().face_down);
    assert_eq!(
        (s.power(manifested), s.toughness(manifested)),
        (Some(2), Some(2))
    );
}

/// Valgavoth's Faithful: "{3}{B}, Sacrifice this creature: Return target
/// creature card from your graveyard to the battlefield. Activate only as a
/// sorcery." Not at instant speed.
#[test]
fn valgavoths_faithful_reanimates_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VALGAVOTHS_FAITHFUL])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let faithful = s.find_on_battlefield(P0, &VALGAVOTHS_FAITHFUL).unwrap();
    let bear = s.player(P0).graveyard[0];
    let index = ability_index(&s, faithful, "Return target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            faithful,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &VALGAVOTHS_FAITHFUL).is_some());
}

/// Valgavoth's Faithful can't be activated in the opponent's turn, and
/// can't target a creature card in the opponent's graveyard.
#[test]
fn valgavoths_faithful_is_sorcery_speed_and_targets_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VALGAVOTHS_FAITHFUL])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let faithful = s.find_on_battlefield(P0, &VALGAVOTHS_FAITHFUL).unwrap();
    let index = ability_index(&s, faithful, "Return target");
    let angel = s.player(P1).graveyard[0];
    assert!(
        activate(
            &s,
            P0,
            faithful,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[VALGAVOTHS_FAITHFUL])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let faithful = combat
        .find_on_battlefield(P0, &VALGAVOTHS_FAITHFUL)
        .unwrap();
    let bear = combat.player(P0).graveyard[0];
    assert!(
        activate(
            &combat,
            P0,
            faithful,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Spectral Snatcher: "Ward—Discard a card." The opponent targeting it
/// pays by discarding, or the spell is countered.
#[test]
fn spectral_snatcher_wards_with_a_discard() {
    let base = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPECTRAL_SNATCHER])
        .hand(P1, &[LIGHTNING_BOLT, FOREST, ISLAND])
        .mana(P1, ManaType::Red, 1)
        .build();
    let snatcher = base.find_on_battlefield(P0, &SPECTRAL_SNATCHER).unwrap();
    let s = cast(
        &base,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(snatcher)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let paid = choose(&s, P1, vec![forest]);
    assert!(paid.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(paid.stack.len(), 1, "the Bolt isn't countered");
    // Declining counters it.
    let declined = choose(&s, P1, vec![]);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_hand(P1, &FOREST).is_some());
}

/// Spectral Snatcher: "Swampcycling {2}".
#[test]
fn spectral_snatcher_swampcycles() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_SNATCHER])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &SPECTRAL_SNATCHER).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &SPECTRAL_SNATCHER).is_some());
}

/// Live or Die: "Choose one — Return target creature card from your
/// graveyard to the battlefield."
#[test]
fn live_or_die_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[LIVE_OR_DIE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIVE_OR_DIE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Live or Die: "Destroy target creature."
#[test]
fn live_or_die_destroys_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[LIVE_OR_DIE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIVE_OR_DIE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// A creature that survives "destroy": indestructible.
fn indestructible_creature() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-indestructible"),
        "Test Indestructible",
        "{1}",
        &["Golem"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Indestructible])
}

/// Come Back Wrong: "Destroy target creature. If a creature card is put
/// into a graveyard this way, return it to the battlefield under your
/// control. Sacrifice it at the beginning of your next end step."
#[test]
fn come_back_wrong_steals_the_creature_until_your_end_step() {
    let s = Scenario::new()
        .hand(P0, &[COME_BACK_WRONG])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COME_BACK_WRONG,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let returned = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("under your control");
    assert_eq!(s.object(returned).unwrap().owner, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Come Back Wrong: nothing returns if no creature card was put into a
/// graveyard (the creature is indestructible).
#[test]
fn come_back_wrong_does_nothing_more_if_the_creature_survives() {
    let s = Scenario::new()
        .hand(P0, &[COME_BACK_WRONG])
        .permanent(P1, indestructible_creature())
        .mana(P0, ManaType::Black, 3)
        .build();
    let golem = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Indestructible")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COME_BACK_WRONG,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    assert_eq!(s.battlefield.len(), 1);
    assert_eq!(s.object(golem).unwrap().controller, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty(), "no delayed sacrifice");
}

/// Demonic Counsel: "Search your library for a Demon card, reveal it, put
/// it into your hand, then shuffle." Only Demons are found without
/// delirium.
#[test]
fn demonic_counsel_finds_a_demon() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_COUNSEL])
        .library(P0, &[FOREST, VILE_MUTILATOR, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_COUNSEL,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an Angel isn't a Demon"
    );
    let demon = find_in_library(&s, P0, &VILE_MUTILATOR).unwrap();
    let s = choose(&s, P0, vec![demon]);
    assert!(s.find_in_hand(P0, &VILE_MUTILATOR).is_some());
}

/// Demonic Counsel with delirium (four card types among cards in your
/// graveyard): any card.
#[test]
fn demonic_counsel_with_delirium_finds_any_card() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_COUNSEL])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, LEYLINE_OF_THE_VOID, FOREST])
        .library(P0, &[FOREST, VILE_MUTILATOR, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_COUNSEL,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Dashing Bloodsucker: "Eerie — Whenever an enchantment you control
/// enters and whenever you fully unlock a Room, this creature gets +2/+0
/// and gains lifelink until end of turn." An enchantment entering.
#[test]
fn dashing_bloodsucker_eerie_on_an_enchantment_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[DASHING_BLOODSUCKER])
        .hand(P0, &[LEYLINE_OF_THE_VOID])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bloodsucker = s.find_on_battlefield(P0, &DASHING_BLOODSUCKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_OF_THE_VOID,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "eerie");
    let s = resolve_top(&s);
    assert_eq!(s.power(bloodsucker), Some(4));
    assert!(s.has_keyword(bloodsucker, Keyword::Lifelink));
}

/// Dashing Bloodsucker: fully unlocking a Room triggers it; an enchantment
/// entering under the opponent's control or a nonenchantment entering
/// doesn't.
#[test]
fn dashing_bloodsucker_eerie_on_a_full_unlock_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DASHING_BLOODSUCKER, UNHOLY_ANNEX_RITUAL_CHAMBER])
        .unlocked(P0, &UNHOLY_ANNEX_RITUAL_CHAMBER, &[SplitHalf::Left])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bloodsucker = s.find_on_battlefield(P0, &DASHING_BLOODSUCKER).unwrap();
    let after_bear = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(
        after_bear.stack.is_empty(),
        "a creature isn't an enchantment"
    );
    let room = s
        .find_on_battlefield(P0, &UNHOLY_ANNEX_RITUAL_CHAMBER)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    // Eerie and Ritual Chamber's own "when you unlock this door".
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(bloodsucker), Some(4));
}

/// Balemurk Leech: "Eerie — ... each opponent loses 1 life."
#[test]
fn balemurk_leech_drains_on_an_enchantment_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BALEMURK_LEECH])
        .hand(P0, &[LEYLINE_OF_THE_VOID])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_OF_THE_VOID,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Balemurk Leech: an enchantment entering under the opponent's control
/// doesn't trigger it.
#[test]
fn balemurk_leech_ignores_the_opponents_enchantments() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BALEMURK_LEECH])
        .hand(P1, &[LEYLINE_OF_THE_VOID])
        .mana(P1, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LEYLINE_OF_THE_VOID,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Defiled Crypt: "Whenever one or more cards leave your graveyard, create
/// a 2/2 black Horror enchantment creature token. This ability triggers
/// only once each turn." Two cards leaving one after the other: one token.
#[test]
fn defiled_crypt_makes_a_horror_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILED_CRYPT_CADAVER_LAB])
        .unlocked(P0, &DEFILED_CRYPT_CADAVER_LAB, &[SplitHalf::Left])
        .hand(P0, &[LIVE_OR_DIE, LIVE_OR_DIE])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Black, 10)
        .build();
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIVE_OR_DIE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.stack.len(), 1, "the Crypt triggers");
    let s = resolve_top(&s);
    let horrors = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Horror Token")
            .count()
    };
    assert_eq!(horrors(&s), 1);
    let horror = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Horror Token")
        .unwrap();
    assert_eq!((s.power(horror), s.toughness(horror)), (Some(2), Some(2)));
    let c = s.characteristics(horror).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIVE_OR_DIE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(horrors(&s), 1);
}

/// Defiled Crypt's ability exists only while its door is unlocked: with
/// only Cadaver Lab unlocked, cards leaving the graveyard make nothing.
#[test]
fn defiled_crypt_does_nothing_while_locked() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILED_CRYPT_CADAVER_LAB])
        .unlocked(P0, &DEFILED_CRYPT_CADAVER_LAB, &[SplitHalf::Right])
        .hand(P0, &[LIVE_OR_DIE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LIVE_OR_DIE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty());
}

/// Cadaver Lab: "When you unlock this door, return target creature card
/// from your graveyard to your hand." Cast as the Lab.
#[test]
fn cadaver_lab_returns_a_creature_card_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[DEFILED_CRYPT_CADAVER_LAB])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &DEFILED_CRYPT_CADAVER_LAB,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bolt = s.player(P0).graveyard[1];
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bolt)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant card isn't a creature card"
    );
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Cadaver Lab unlocked later with the special action ({B}) triggers too.
#[test]
fn cadaver_lab_triggers_when_unlocked_with_the_special_action() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILED_CRYPT_CADAVER_LAB])
        .unlocked(P0, &DEFILED_CRYPT_CADAVER_LAB, &[SplitHalf::Left])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let room = s
        .find_on_battlefield(P0, &DEFILED_CRYPT_CADAVER_LAB)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Derelict Attic: "When you unlock this door, you draw two cards and you
/// lose 2 life."
#[test]
fn derelict_attic_draws_two_and_loses_two() {
    let s = Scenario::new()
        .hand(P0, &[DERELICT_ATTIC_WIDOWS_WALK])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &DERELICT_ATTIC_WIDOWS_WALK,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Widow's Walk: "Whenever a creature you control attacks alone, it gets
/// +1/+0 and gains deathtouch until end of turn." Alone: pumped; with a
/// second attacker, nothing.
#[test]
fn widows_walk_pumps_a_lone_attacker() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DERELICT_ATTIC_WIDOWS_WALK, BEAR_CUB, SERRA_ANGEL])
        .unlocked(P0, &DERELICT_ATTIC_WIDOWS_WALK, &[SplitHalf::Right])
        .build();
    let bear = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = base.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack(&base, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    let two = attack(&base, P0, &[bear, angel], P1);
    assert!(two.stack.is_empty());
    assert_eq!(two.power(bear), Some(2));
}

/// Widow's Walk does nothing while its door is locked.
#[test]
fn widows_walk_does_nothing_while_locked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DERELICT_ATTIC_WIDOWS_WALK, BEAR_CUB])
        .unlocked(P0, &DERELICT_ATTIC_WIDOWS_WALK, &[SplitHalf::Left])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
}

/// Funeral Room: "Whenever a creature you control dies, each opponent loses
/// 1 life and you gain 1 life."
#[test]
fn funeral_room_drains_when_your_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNERAL_ROOM_AWAKENING_HALL, BEAR_CUB])
        .unlocked(P0, &FUNERAL_ROOM_AWAKENING_HALL, &[SplitHalf::Left])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Funeral Room doesn't trigger for the opponent's creatures, or while its
/// door is locked.
#[test]
fn funeral_room_ignores_the_opponents_creatures_and_a_locked_door() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNERAL_ROOM_AWAKENING_HALL])
        .unlocked(P0, &FUNERAL_ROOM_AWAKENING_HALL, &[SplitHalf::Left])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());

    let locked = Scenario::new()
        .battlefield(P0, &[FUNERAL_ROOM_AWAKENING_HALL, BEAR_CUB])
        .unlocked(P0, &FUNERAL_ROOM_AWAKENING_HALL, &[SplitHalf::Right])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = locked.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let locked = resolve_top(&cast(
        &locked,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(locked.stack.is_empty());
}

/// Awakening Hall: "When you unlock this door, return all creature cards
/// from your graveyard to the battlefield." Cast as the Hall.
#[test]
fn awakening_hall_returns_every_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[FUNERAL_ROOM_AWAKENING_HALL])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, LIGHTNING_BOLT])
        .graveyard(P1, &[VILE_MUTILATOR])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &FUNERAL_ROOM_AWAKENING_HALL,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P1, &VILE_MUTILATOR).is_some());
}

/// Unholy Annex: "At the beginning of your end step, draw a card. If you
/// control a Demon, each opponent loses 2 life and you gain 2 life.
/// Otherwise, you lose 2 life." No Demon.
#[test]
fn unholy_annex_without_a_demon_costs_you_life() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[UNHOLY_ANNEX_RITUAL_CHAMBER])
        .unlocked(P0, &UNHOLY_ANNEX_RITUAL_CHAMBER, &[SplitHalf::Left])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
}

/// Unholy Annex with a Demon: drain 2 instead.
#[test]
fn unholy_annex_with_a_demon_drains() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[UNHOLY_ANNEX_RITUAL_CHAMBER, VILE_MUTILATOR])
        .unlocked(P0, &UNHOLY_ANNEX_RITUAL_CHAMBER, &[SplitHalf::Left])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

/// Ritual Chamber: "When you unlock this door, create a 6/6 black Demon
/// creature token with flying." Cast as the Chamber; the Annex's end step
/// ability isn't there (its door is locked).
#[test]
fn ritual_chamber_creates_a_demon() {
    let s = Scenario::new()
        .hand(P0, &[UNHOLY_ANNEX_RITUAL_CHAMBER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &UNHOLY_ANNEX_RITUAL_CHAMBER,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let demon = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Demon Token")
        .expect("a Demon token");
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(6), Some(6)));
    assert!(s.has_keyword(demon, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(
        s.stack.is_empty(),
        "the locked Annex has no end step ability"
    );
}

/// Cynical Loner: "Survival — At the beginning of your second main phase,
/// if this creature is tapped, you may search your library for a card, put
/// it into your graveyard, then shuffle." Tapped, and the player says yes.
#[test]
fn cynical_loner_searches_into_the_graveyard_when_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[CYNICAL_LONER])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Cynical Loner: "you may": declining searches nothing; untapped, the
/// ability doesn't trigger.
#[test]
fn cynical_loner_may_decline_and_needs_to_be_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[CYNICAL_LONER])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 0);

    let untapped = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[CYNICAL_LONER])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let untapped = advance_until(&untapped, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(untapped.stack.is_empty());
}

/// Cynical Loner: "This creature can't be blocked by Glimmers." A Glimmer
/// can't block it; another creature can.
#[test]
fn cynical_loner_cant_be_blocked_by_glimmers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CYNICAL_LONER])
        .battlefield(P1, &[ENDURING_COURAGE, BEAR_CUB])
        .build();
    let loner = s.find_on_battlefield(P0, &CYNICAL_LONER).unwrap();
    let glimmer = s.find_on_battlefield(P1, &ENDURING_COURAGE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[loner], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked_by = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: loner,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked_by(glimmer).is_err());
    assert!(blocked_by(bear).is_ok());
}

/// Cracked Skull: "When this Aura enters, look at target player's hand. You
/// may choose a nonland card from it. That player discards that card."
#[test]
fn cracked_skull_makes_the_player_discard_a_nonland_card() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CRACKED_SKULL])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRACKED_SKULL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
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
        .is_err(),
        "a land can't be chosen"
    );
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Cracked Skull: "When enchanted creature is dealt damage, destroy it."
#[test]
fn cracked_skull_destroys_the_enchanted_creature_when_damaged() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &CRACKED_SKULL, P1, &SERRA_ANGEL)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "3 damage"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Sporogenic Infection: "When this Aura enters, target player sacrifices a
/// creature of their choice other than enchanted creature." Enchanting the
/// Angel makes the opponent sacrifice the Bear.
#[test]
fn sporogenic_infection_makes_the_player_sacrifice_another_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SPOROGENIC_INFECTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPOROGENIC_INFECTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Sporogenic Infection: the enchanted creature is never the one sacrificed:
/// when it's the player's only creature, nothing is sacrificed.
#[test]
fn sporogenic_infection_spares_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SPOROGENIC_INFECTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPOROGENIC_INFECTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Sporogenic Infection: "When enchanted creature is dealt damage, destroy
/// it."
#[test]
fn sporogenic_infection_destroys_the_enchanted_creature_when_damaged() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &SPOROGENIC_INFECTION, P1, &SERRA_ANGEL)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Enduring Tenacity: "Whenever you gain life, target opponent loses that
/// much life."
#[test]
fn enduring_tenacity_drains_for_the_life_you_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_TENACITY, BEAR_CUB])
        .hand(P0, &[WINTERS_INTERVENTION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINTERS_INTERVENTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

/// Enduring Tenacity: "When Enduring Tenacity dies, if it was a creature,
/// return it to the battlefield under its owner's control. It's an
/// enchantment." It returns as a noncreature enchantment, and doesn't
/// return a second time.
#[test]
fn enduring_tenacity_returns_as_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_TENACITY])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let tenacity = s.find_on_battlefield(P0, &ENDURING_TENACITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(tenacity)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s
        .find_on_battlefield(P0, &ENDURING_TENACITY)
        .expect("returned");
    let c = s.characteristics(back).unwrap();
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(!c.types.contains(&CardType::Creature));
    assert_eq!(s.power(back), None);
}

/// Meathook Massacre II: "When Meathook Massacre II enters, each player
/// sacrifices X creatures of their choice." X = 1 with {X}{X}{B}{B}{B}{B}.
#[test]
fn meathook_massacre_ii_sacrifices_x_creatures_each() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, VILE_MUTILATOR])
        .hand(P0, &[MEATHOOK_MASSACRE_II])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MEATHOOK_MASSACRE_II,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // P0 has one creature: sacrificed at once. P1 chooses two to sacrifice
    // of two: both go.
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &VILE_MUTILATOR).is_some());
    assert!(s.find_on_battlefield(P0, &MEATHOOK_MASSACRE_II).is_some());
}

/// Meathook Massacre II: "Whenever a creature you control dies, you may pay
/// 3 life. If you do, return that card under your control with a finality
/// counter on it." Paying.
#[test]
fn meathook_massacre_ii_returns_your_creature_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MEATHOOK_MASSACRE_II, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    let back = s.find_on_battlefield(P0, &BEAR_CUB).expect("returned");
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);
    assert_eq!(s.player(P0).life, 17);
}

/// Meathook Massacre II: declining to pay leaves the creature dead.
#[test]
fn meathook_massacre_ii_lets_you_decline_to_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[MEATHOOK_MASSACRE_II, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Meathook Massacre II: "Whenever a creature an opponent controls dies,
/// they may pay 3 life. If they don't, return that card under your
/// control with a finality counter on it." The opponent doesn't pay.
#[test]
fn meathook_massacre_ii_steals_the_opponents_creature_unless_they_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[MEATHOOK_MASSACRE_II])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1, "they decide");
    let declined = pay(&s, P1, None);
    let back = declined
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("returned under your control");
    assert_eq!(
        declined
            .object(back)
            .unwrap()
            .counter(&CounterKind::finality()),
        1
    );
    assert_eq!(declined.player(P1).life, 20);
    // Paying keeps it in the graveyard.
    let paid = pay(&s, P1, Some(Payment::default()));
    assert!(paid.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(paid.player(P1).life, 17);
}

/// Osseous Sticktwister: "Delirium — At the beginning of your end step, if
/// there are four or more card types among cards in your graveyard, each
/// opponent may sacrifice a nonland permanent of their choice or discard a
/// card. Then this creature deals damage equal to its power to each
/// opponent who didn't." The opponent declines both: 2 damage.
#[test]
fn osseous_sticktwister_damages_an_opponent_who_doesnt_pay() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[OSSEOUS_STICKTWISTER])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, LEYLINE_OF_THE_VOID, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "the opponent chooses: {:?}", s.pending);
    let declined = choose(&s, P1, vec![]);
    assert_eq!(declined.player(P1).life, 18);
    assert!(declined.find_in_hand(P1, &ISLAND).is_some());
    // Discarding a card avoids the damage.
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let discarded = choose(&s, P1, vec![island]);
    assert_eq!(discarded.player(P1).life, 20);
    assert!(discarded.find_in_graveyard(P1, &ISLAND).is_some());
    // So does sacrificing a nonland permanent.
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let sacrificed = choose(&s, P1, vec![bear]);
    assert_eq!(sacrificed.player(P1).life, 20);
    assert!(sacrificed.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Osseous Sticktwister: without delirium nothing happens at the end step.
#[test]
fn osseous_sticktwister_needs_delirium() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[OSSEOUS_STICKTWISTER])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
}

/// Popular Egotist: "{1}{B}, Sacrifice another creature or enchantment:
/// This creature gains indestructible until end of turn. Tap it." And
/// "Whenever you sacrifice a permanent, target opponent loses 1 life and
/// you gain 1 life."
#[test]
fn popular_egotist_sacrifices_for_indestructible_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[POPULAR_EGOTIST, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let egotist = s.find_on_battlefield(P0, &POPULAR_EGOTIST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, egotist, "Sacrifice another");
    let sacrificing_itself = activate(
        &s,
        P0,
        egotist,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(egotist)],
            ..Payment::from_pool()
        },
    );
    assert!(
        sacrificing_itself.is_err(),
        "another creature or enchantment"
    );
    let s = activate(
        &s,
        P0,
        egotist,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    // The sacrifice trigger sits above the ability.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&s);
    assert!(s.has_keyword(egotist, Keyword::Indestructible));
    assert!(s.object(egotist).unwrap().tapped);
}

/// Popular Egotist: the sacrifice may be an enchantment.
#[test]
fn popular_egotist_can_sacrifice_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[POPULAR_EGOTIST, LEYLINE_OF_THE_VOID])
        .mana(P0, ManaType::Black, 2)
        .build();
    let egotist = s.find_on_battlefield(P0, &POPULAR_EGOTIST).unwrap();
    let leyline = s.find_on_battlefield(P0, &LEYLINE_OF_THE_VOID).unwrap();
    let index = ability_index(&s, egotist, "Sacrifice another");
    let s = activate(
        &s,
        P0,
        egotist,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(leyline)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &LEYLINE_OF_THE_VOID).is_some());
}

/// Resurrected Cultist: "Delirium — {2}{B}{B}: Return this card from your
/// graveyard to the battlefield with a finality counter on it. Activate
/// only if there are four or more card types among cards in your graveyard
/// and only as a sorcery."
#[test]
fn resurrected_cultist_returns_with_delirium_at_sorcery_speed() {
    let base = Scenario::new()
        .graveyard(
            P0,
            &[
                RESURRECTED_CULTIST,
                LIGHTNING_BOLT,
                LEYLINE_OF_THE_VOID,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Black, 4);
    let s = base.clone().build();
    let cultist = s.find_in_graveyard(P0, &RESURRECTED_CULTIST).unwrap();
    let index = ability_index(&s, cultist, "Return this card");
    let s = resolve_top(&activate(&s, P0, cultist, index, vec![], Payment::from_pool()).unwrap());
    let back = s
        .find_on_battlefield(P0, &RESURRECTED_CULTIST)
        .expect("returned");
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);

    // Only three types: refused.
    let no_delirium = Scenario::new()
        .graveyard(
            P0,
            &[RESURRECTED_CULTIST, LIGHTNING_BOLT, LEYLINE_OF_THE_VOID],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let cultist = no_delirium
        .find_in_graveyard(P0, &RESURRECTED_CULTIST)
        .unwrap();
    assert!(
        activate(
            &no_delirium,
            P0,
            cultist,
            index,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );

    // Not as a sorcery.
    let combat = base.step(Step::BeginningOfCombat).build();
    let cultist = combat.find_in_graveyard(P0, &RESURRECTED_CULTIST).unwrap();
    assert!(activate(&combat, P0, cultist, index, vec![], Payment::from_pool()).is_err());
}

/// Unstoppable Slasher: "Whenever this creature deals combat damage to a
/// player, they lose half their life, rounded up." 18 life after 2 damage:
/// loses 9.
#[test]
fn unstoppable_slasher_halves_the_players_life() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSTOPPABLE_SLASHER])
        .build();
    let slasher = s.find_on_battlefield(P0, &UNSTOPPABLE_SLASHER).unwrap();
    let s = hit_unblocked(&s, slasher);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 9);
}

/// Unstoppable Slasher: "When this creature dies, if it had no counters on
/// it, return it to the battlefield tapped under its owner's control with
/// two stun counters on it." Without counters it returns; with a +1/+1
/// counter it stays dead.
#[test]
fn unstoppable_slasher_returns_only_without_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSTOPPABLE_SLASHER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let slasher = s.find_on_battlefield(P0, &UNSTOPPABLE_SLASHER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slasher)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s
        .find_on_battlefield(P0, &UNSTOPPABLE_SLASHER)
        .expect("returned");
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.object(back).unwrap().counter(&stun_counter()), 2);

    let with_counter = Scenario::new()
        .battlefield(P0, &[UNSTOPPABLE_SLASHER])
        .counters(P0, &UNSTOPPABLE_SLASHER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let slasher = with_counter
        .find_on_battlefield(P0, &UNSTOPPABLE_SLASHER)
        .unwrap();
    // A 3/4 now: two Bolts.
    let s = resolve_top(&cast(
        &with_counter,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slasher)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slasher)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &UNSTOPPABLE_SLASHER).is_none());
    assert!(s.find_in_graveyard(P0, &UNSTOPPABLE_SLASHER).is_some());
}

fn stun_counter() -> CounterKind {
    CounterKind::Named("stun".to_string())
}

/// Miasma Demon: "When this creature enters, you may discard any number of
/// cards. When you do, up to that many target creatures each get -2/-2
/// until end of turn."
#[test]
fn miasma_demon_shrinks_up_to_as_many_creatures_as_cards_discarded() {
    let s = Scenario::new()
        .hand(P0, &[MIASMA_DEMON, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let bears: Vec<ObjectId> = s.battlefield.clone();
    let s = resolve_top(&cast(&s, P0, &MIASMA_DEMON, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s.player(P0).hand.clone();
    assert_eq!(forests.len(), 2);
    let s = choose(&s, P0, forests);
    let all: Vec<Target> = bears.iter().map(|b| Target::Object(*b)).collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: all.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two cards discarded: up to two targets"
    );
    let s = resolve_top(&choose_targets(&s, P0, all[..2].to_vec()));
    assert!(s.object(bears[0]).is_none() && s.object(bears[1]).is_none());
    assert!(s.object(bears[2]).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Miasma Demon: discarding nothing doesn't trigger "when you do".
#[test]
fn miasma_demon_discarding_nothing_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MIASMA_DEMON, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(&s, P0, &MIASMA_DEMON, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Casts Let's Play a Game with these modes, P0's graveyard holding
/// `graveyard`, against P1 with a Bear Cub and two cards in hand.
fn lets_play_a_game(
    graveyard: &[OracleId],
    mode: Option<usize>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .hand(P0, &[LETS_PLAY_A_GAME])
        .graveyard(P0, graveyard)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[FOREST, FOREST])
        .build();
    let card = s.find_in_hand(P0, &LETS_PLAY_A_GAME).unwrap();
    apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .mode(mode)
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| resolve_top(&s))
}

/// Let's Play a Game: "Delirium — Choose one. If there are four or more
/// card types among cards in your graveyard, choose one or more instead."
#[test]
fn lets_play_a_game_chooses_one_without_delirium() {
    assert!(lets_play_a_game(&[FOREST, BEAR_CUB], None, vec![0, 2]).is_err());
    let s = lets_play_a_game(&[FOREST, BEAR_CUB], Some(2), vec![]).unwrap();
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    let s = lets_play_a_game(&[], Some(0), vec![]).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(1)));
}

/// Let's Play a Game with delirium: one, two or all three modes.
#[test]
fn lets_play_a_game_chooses_one_or_more_with_delirium() {
    let delirium = [FOREST, BEAR_CUB, LIGHTNING_BOLT, SEEKERS_FOLLY];
    let s = lets_play_a_game(&delirium, Some(1), vec![]).unwrap();
    assert!(
        s.player(P1).hand.is_empty(),
        "discarded two: {:?}",
        s.pending
    );
    let s = lets_play_a_game(&delirium, None, vec![0, 1, 2]).unwrap();
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).life, 17);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.toughness(bear), Some(1));
    let s = lets_play_a_game(&delirium, None, vec![1, 2]).unwrap();
    assert_eq!(s.player(P0).life, 23);
    assert!(lets_play_a_game(&delirium, None, vec![1, 1]).is_err());
}

/// Overlord of the Balemurk: "Impending 5—{1}{B}. Whenever this permanent
/// enters or attacks, mill four cards, then you may return a non-Avatar
/// creature card or a planeswalker card from your graveyard to your hand."
/// Cast for its impending cost: mills four, then returns a creature card
/// (an Avatar creature card and a noncreature card aren't offered).
#[test]
fn overlord_of_the_balemurk_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_BALEMURK])
        .graveyard(P0, &[OVERLORD_OF_THE_MISTMOORS])
        .library(
            P0,
            &[BEAR_CUB, ISLAND, LIGHTNING_BOLT, FOREST, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &OVERLORD_OF_THE_BALEMURK, vec![], paid));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BALEMURK)
        .unwrap();
    assert_eq!(
        s.object(overlord)
            .unwrap()
            .counter(&CounterKind::Named("time".into())),
        5
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the return choice, got {:?}", s.pending);
    };
    // An Avatar creature card and a noncreature card aren't legal picks.
    for illegal in [
        s.find_in_graveyard(P0, &OVERLORD_OF_THE_MISTMOORS).unwrap(),
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap(),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![illegal],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(looked.contains(&bear));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_in_graveyard(P0, &OVERLORD_OF_THE_MISTMOORS)
            .is_some()
    );
}

/// The return is optional: choosing nothing leaves the graveyard alone.
#[test]
fn overlord_of_the_balemurk_may_return_nothing() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_BALEMURK])
        .library(P0, &[BEAR_CUB, ISLAND, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERLORD_OF_THE_BALEMURK,
        vec![],
        Payment::from_pool(),
    ));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BALEMURK)
        .unwrap();
    assert_eq!(s.power(overlord), Some(5));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Attacking triggers it again (no creature among the milled cards, so
/// nothing to return).
#[test]
fn overlord_of_the_balemurk_mills_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OVERLORD_OF_THE_BALEMURK])
        .library(P0, &[ISLAND, FOREST, LIGHTNING_BOLT, ISLAND, FOREST])
        .build();
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_BALEMURK)
        .unwrap();
    let s = attack(&s, P0, &[overlord], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert!(s.player(P0).hand.is_empty());
}

/// Come Back Wrong on a melded creature: only its creature card returns.
#[test]
fn come_back_wrong_returns_the_creature_card_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(Scenario::new().hand(P0, &[COME_BACK_WRONG]));
    let s = play(&s, P0, &COME_BACK_WRONG, vec![Target::Object(melded)]);
    assert!(s.find_on_battlefield(P0, &HANWEIR_GARRISON).is_some());
    assert!(s.find_in_graveyard(P0, &HANWEIR_BATTLEMENTS).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HANWEIR_GARRISON).is_none());
}
