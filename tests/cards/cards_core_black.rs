//! Core sets (Alpha to Core Set 2021) black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

// ----- Helpers ----------------------------------------------------------------

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Casts `card` from player 0's hand paying from the pool.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Passes priority until player 0 is asked for attackers, then attacks
/// player 1 with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// The oracle id of the card an object is.
fn oracle(s: &GameState, id: ObjectId) -> OracleId {
    s.object(id).unwrap().card.oracle_id.clone().unwrap()
}

// ----- Abnormal Endurance -----------------------------------------------------

/// "Until end of turn, target creature gets +2/+0 and gains 'When this
/// creature dies, return it to the battlefield tapped under its owner's
/// control.'"
#[test]
fn abnormal_endurance_pumps_and_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ABNORMAL_ENDURANCE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABNORMAL_ENDURANCE,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    assert_eq!(pt(&s, bear), (4, 2));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.stack.len(), 1, "the granted dies trigger");
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped, "returned tapped");
    assert_eq!(pt(&s, bear), (2, 2), "a new object: the pump is gone");
}

// ----- Abyssal Horror ---------------------------------------------------------

/// "Flying. When this creature enters, target player discards two cards."
#[test]
fn abyssal_horror_makes_target_player_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[ABYSSAL_HORROR])
        .hand(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast_pool(&s, &ABYSSAL_HORROR, vec![]));
    let horror = bf(&s, P0, &ABYSSAL_HORROR);
    assert!(s.has_keyword(horror, Keyword::Flying));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

// ----- Abyssal Hunter ---------------------------------------------------------

/// "{B}, {T}: Tap target creature. This creature deals damage equal to its
/// power to that creature."
#[test]
fn abyssal_hunter_taps_and_deals_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_HUNTER, BAD_MOON])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let hunter = bf(&s, P0, &ABYSSAL_HUNTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, hunter, "Tap target creature");
    let s = activate(
        &s,
        P0,
        hunter,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(hunter).unwrap().tapped);
    let s = resolve_top(&s);
    // Bad Moon makes the Hunter 2/2: two damage kills the Bear.
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn abyssal_hunter_taps_a_survivor() {
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_HUNTER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let hunter = bf(&s, P0, &ABYSSAL_HUNTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, hunter, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunter,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let obj = s.object(bear).unwrap();
    assert!(obj.tapped);
    assert_eq!(obj.damage, 1);
}

// ----- Abyssal Specter --------------------------------------------------------

/// "Whenever this creature deals damage to a player, that player discards a
/// card."
#[test]
fn abyssal_specter_makes_the_damaged_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_SPECTER])
        .hand(P1, &[FOREST])
        .build();
    let specter = bf(&s, P0, &ABYSSAL_SPECTER);
    assert!(s.has_keyword(specter, Keyword::Flying));
    let s = attack_with(&s, &[specter]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert!(in_graveyard(&s, P1, &FOREST));
}

// ----- Accursed Spirit --------------------------------------------------------

/// Intimidate: only artifact creatures and creatures sharing a colour block
/// it.
#[test]
fn accursed_spirit_has_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCURSED_SPIRIT])
        .battlefield(P1, &[BEAR_CUB, BARONY_VAMPIRE])
        .build();
    let spirit = bf(&s, P0, &ACCURSED_SPIRIT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let vampire = bf(&s, P1, &BARONY_VAMPIRE);
    let s = attack_with(&s, &[spirit]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: spirit,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(bear).is_err(), "green can't block it");
    assert!(block_with(vampire).is_ok(), "black can");
}

// ----- Acolyte of Xathrid -----------------------------------------------------

/// "{1}{B}, {T}: Target player loses 1 life."
#[test]
fn acolyte_of_xathrid_makes_target_player_lose_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ACOLYTE_OF_XATHRID])
        .mana(P0, ManaType::Black, 2)
        .build();
    let acolyte = bf(&s, P0, &ACOLYTE_OF_XATHRID);
    let index = ability_index(&s, acolyte, "loses 1 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            acolyte,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(acolyte).unwrap().tapped);
}

// ----- Afflict ----------------------------------------------------------------

/// "Target creature gets -1/-1 until end of turn. Draw a card."
#[test]
fn afflict_shrinks_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[AFFLICT])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(&s, &AFFLICT, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

// ----- Agonizing Memories -----------------------------------------------------

/// "Look at target player's hand and choose two cards from it. Put them on
/// top of that player's library in any order."
#[test]
fn agonizing_memories_puts_two_cards_on_top_in_chosen_order() {
    let s = Scenario::new()
        .hand(P0, &[AGONIZING_MEMORIES])
        .hand(P1, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_pool(
        &s,
        &AGONIZING_MEMORIES,
        vec![Target::Player(P1)],
    ));
    // The caster chooses the two cards...
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let s = choose(&s, P0, vec![bear, lions]);
    // ...and orders them (the first chosen ends up on top).
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::OrderCards { .. },
            ..
        })
    ));
    let order: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => {
            let mut c = cards.clone();
            c.sort_by_key(|id| oracle(&s, *id) != SAVANNAH_LIONS);
            c
        }
        _ => unreachable!(),
    };
    let s = choose(&s, P0, order);
    assert_eq!(s.player(P1).hand.len(), 1, "only the Forest is left");
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(oracle(&s, library[0]), SAVANNAH_LIONS);
    assert_eq!(oracle(&s, library[1]), BEAR_CUB);
    assert_eq!(oracle(&s, library[2]), PLAINS);
}

/// With one card in hand, that card is the one put on top.
#[test]
fn agonizing_memories_with_one_card_takes_it() {
    let s = Scenario::new()
        .hand(P0, &[AGONIZING_MEMORIES])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let mut s = resolve_top(&cast_pool(
        &s,
        &AGONIZING_MEMORIES,
        vec![Target::Player(P1)],
    ));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bear]);
    }
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(oracle(&s, s.player(P1).library[0]), BEAR_CUB);
}

// ----- Agonizing Syphon -------------------------------------------------------

/// "Deals 3 damage to any target and you gain 3 life."
#[test]
fn agonizing_syphon_deals_three_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[AGONIZING_SYPHON])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &AGONIZING_SYPHON, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Alchemist's Gift -------------------------------------------------------

/// "Target creature gets +1/+1 and gains your choice of deathtouch or
/// lifelink until end of turn."
#[test]
fn alchemists_gift_pumps_and_grants_the_chosen_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ALCHEMISTS_GIFT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ALCHEMISTS_GIFT, vec![Target::Object(bear)]));
    let deathtouch = option(&s, P0, 0);
    assert_eq!(pt(&deathtouch, bear), (3, 3));
    assert!(deathtouch.has_keyword(bear, Keyword::Deathtouch));
    assert!(!deathtouch.has_keyword(bear, Keyword::Lifelink));
    let lifelink = option(&s, P0, 1);
    assert_eq!(pt(&lifelink, bear), (3, 3));
    assert!(lifelink.has_keyword(bear, Keyword::Lifelink));
    assert!(!lifelink.has_keyword(bear, Keyword::Deathtouch));
}

// ----- Altar's Reap -----------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Draw two
/// cards."
#[test]
fn altars_reap_sacrifices_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ALTARS_REAP])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &ALTARS_REAP, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &ALTARS_REAP,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Ambition's Cost --------------------------------------------------------

/// "You draw three cards and lose 3 life."
#[test]
fn ambitions_cost_draws_three_and_loses_three() {
    let s = Scenario::new()
        .hand(P0, &[AMBITIONS_COST])
        .library(P0, &[SWAMP; 3])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &AMBITIONS_COST, vec![]));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

// ----- Archfiend's Vessel -----------------------------------------------------

/// "When this creature enters, if it entered from your graveyard or you cast
/// it from your graveyard, exile it. If you do, create a 5/5 black Demon
/// creature token with flying."
#[test]
fn archfiends_vessel_from_your_graveyard_becomes_a_demon() {
    let s = Scenario::new()
        .graveyard(P0, &[ARCHFIENDS_VESSEL])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let vessel = s.find_in_graveyard(P0, &ARCHFIENDS_VESSEL).unwrap();
    let s = resolve_top(&cast_pool(&s, &ZOMBIFY, vec![Target::Object(vessel)]));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &ARCHFIENDS_VESSEL).is_none());
    assert_eq!(s.exile.len(), 1, "the Vessel is exiled");
    let demon = s
        .find_on_battlefield_named(P0, "Demon Token")
        .expect("a Demon token");
    assert_eq!(pt(&s, demon), (5, 5));
    assert!(s.has_keyword(demon, Keyword::Flying));
    let chars = s.characteristics(demon).unwrap();
    assert_eq!(chars.colors, vec![Color::Black]);
}

#[test]
fn archfiends_vessel_cast_from_hand_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ARCHFIENDS_VESSEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &ARCHFIENDS_VESSEL, vec![]));
    let vessel = bf(&s, P0, &ARCHFIENDS_VESSEL);
    assert!(s.stack.is_empty(), "no trigger");
    assert!(s.has_keyword(vessel, Keyword::Lifelink));
}

/// Another player's Vessel entering from its owner's graveyard didn't come
/// from "your" graveyard.
#[test]
fn archfiends_vessel_from_an_opponents_graveyard_does_nothing() {
    let s = Scenario::new()
        .graveyard(P1, &[ARCHFIENDS_VESSEL])
        .hand(P0, &[ASHEN_POWDER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let vessel = s.find_in_graveyard(P1, &ARCHFIENDS_VESSEL).unwrap();
    let s = resolve_top(&cast_pool(&s, &ASHEN_POWDER, vec![Target::Object(vessel)]));
    assert!(s.find_on_battlefield(P0, &ARCHFIENDS_VESSEL).is_some());
    assert!(s.stack.is_empty(), "no trigger");
}

/// "If you do": a Vessel gone by the time the trigger resolves isn't
/// exiled, and no Demon comes.
#[test]
fn archfiends_vessel_gone_makes_no_demon() {
    let s = Scenario::new()
        .graveyard(P0, &[ARCHFIENDS_VESSEL])
        .hand(P0, &[ZOMBIFY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let vessel = s.find_in_graveyard(P0, &ARCHFIENDS_VESSEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOMBIFY,
        vec![Target::Object(vessel)],
        Payment::from_pool().with_pool(vec![0, 1, 2, 3]),
    ));
    assert_eq!(s.stack.len(), 1);
    let vessel = bf(&s, P0, &ARCHFIENDS_VESSEL);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(vessel)],
    ));
    assert!(in_graveyard(&s, P0, &ARCHFIENDS_VESSEL));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &ARCHFIENDS_VESSEL), "not exiled");
    assert!(s.find_on_battlefield_named(P0, "Demon Token").is_none());
}

// ----- Arisen Gorgon ----------------------------------------------------------

/// "This creature has deathtouch as long as you control a Liliana
/// planeswalker."
#[test]
fn arisen_gorgon_has_deathtouch_with_a_liliana() {
    let without = Scenario::new().battlefield(P0, &[ARISEN_GORGON]).build();
    let gorgon = bf(&without, P0, &ARISEN_GORGON);
    assert!(!without.has_keyword(gorgon, Keyword::Deathtouch));
    let theirs = Scenario::new()
        .battlefield(P0, &[ARISEN_GORGON])
        .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL])
        .build();
    let gorgon = bf(&theirs, P0, &ARISEN_GORGON);
    assert!(!theirs.has_keyword(gorgon, Keyword::Deathtouch));
    let with = Scenario::new()
        .battlefield(P0, &[ARISEN_GORGON, LILIANA_DREADHORDE_GENERAL])
        .build();
    let gorgon = bf(&with, P0, &ARISEN_GORGON);
    assert!(with.has_keyword(gorgon, Keyword::Deathtouch));
}

// ----- Ascendant Evincar ------------------------------------------------------

/// "Flying. Other black creatures get +1/+1. Nonblack creatures get -1/-1."
/// Player 0's Artificer's Hex on player 1's Colossus Hammer (attached to
/// player 1's Bear Cub when `equipped`), from player 1's end step to player
/// 0's upkeep.
fn artificers_hex_upkeep(equipped: bool) -> GameState {
    let mut sc = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[BEAR_CUB, COLOSSUS_HAMMER])
        .battlefield(P0, &[ARTIFICERS_HEX])
        .attached(P0, &ARTIFICERS_HEX, P1, &COLOSSUS_HAMMER)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3);
    if equipped {
        sc = sc.attached(P1, &COLOSSUS_HAMMER, P1, &BEAR_CUB);
    }
    let s = sc.build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

/// "Enchant Equipment. At the beginning of your upkeep, if enchanted
/// Equipment is attached to a creature, destroy that creature."
#[test]
fn artificers_hex_destroys_the_equipped_creature() {
    let s = artificers_hex_upkeep(true);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.find_on_battlefield(P1, &COLOSSUS_HAMMER).is_some());
}

/// The intervening "if": nothing triggers while the Equipment is unattached.
#[test]
fn artificers_hex_does_nothing_with_an_unattached_equipment() {
    let s = artificers_hex_upkeep(false);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn ascendant_evincar_pumps_black_and_shrinks_nonblack() {
    let s = Scenario::new()
        .battlefield(P0, &[ASCENDANT_EVINCAR, BARONY_VAMPIRE, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, BARONY_VAMPIRE])
        .build();
    let evincar = bf(&s, P0, &ASCENDANT_EVINCAR);
    assert!(s.has_keyword(evincar, Keyword::Flying));
    assert_eq!(pt(&s, evincar), (3, 3), "not itself");
    assert_eq!(pt(&s, bf(&s, P0, &BARONY_VAMPIRE)), (4, 3));
    assert_eq!(
        pt(&s, bf(&s, P1, &BARONY_VAMPIRE)),
        (4, 3),
        "every player's"
    );
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (1, 0), "your own too");
}

// ----- Ashen Powder -----------------------------------------------------------

/// "Put target creature card from an opponent's graveyard onto the
/// battlefield under your control."
#[test]
fn ashen_powder_steals_a_creature_card_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[ASHEN_POWDER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let own = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ASHEN_POWDER,
            vec![Target::Object(own)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &ASHEN_POWDER, vec![Target::Object(bear)]));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.object(bear).unwrap().owner, P1);
}

// ----- Ashes to Ashes ---------------------------------------------------------

/// "Exile two target nonartifact creatures. Ashes to Ashes deals 5 damage
/// to you."
#[test]
fn ashes_to_ashes_exiles_two_and_deals_five_to_you() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[ASHES_TO_ASHES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    // Two different creatures.
    assert!(
        try_cast(
            &s,
            P0,
            &ASHES_TO_ASHES,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(
        &s,
        &ASHES_TO_ASHES,
        vec![Target::Object(bear), Target::Object(lions)],
    ));
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 15);
}

// ----- Assassinate ------------------------------------------------------------

/// "Destroy target tapped creature."
#[test]
fn assassinate_destroys_only_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ASSASSINATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &ASSASSINATE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ASSASSINATE, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Audacious Thief --------------------------------------------------------

/// "Whenever this creature attacks, you draw a card and you lose 1 life."
#[test]
fn audacious_thief_draws_and_loses_life_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[AUDACIOUS_THIEF])
        .library(P0, &[SWAMP])
        .build();
    let thief = bf(&s, P0, &AUDACIOUS_THIEF);
    let s = attack_with(&s, &[thief]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Bad Deal ---------------------------------------------------------------

/// "You draw two cards and each opponent discards two cards. Each player
/// loses 2 life."
#[test]
fn bad_deal_draws_discards_and_costs_everyone_two() {
    let s = Scenario::new()
        .hand(P0, &[BAD_DEAL])
        .library(P0, &[SWAMP, SWAMP])
        .hand(P1, &[FOREST, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &BAD_DEAL, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::Discard { count: 2, .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P1, vec![forest, bear]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Bad Moon ---------------------------------------------------------------

/// "Black creatures get +1/+1." (Every player's.)
#[test]
fn bad_moon_pumps_every_black_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BAD_MOON, BEAR_CUB])
        .battlefield(P1, &[BARONY_VAMPIRE])
        .build();
    assert_eq!(pt(&s, bf(&s, P1, &BARONY_VAMPIRE)), (4, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
}

// ----- Barony Vampire ---------------------------------------------------------

#[test]
fn barony_vampire_is_a_3_2_vampire() {
    let s = Scenario::new()
        .hand(P0, &[BARONY_VAMPIRE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &BARONY_VAMPIRE, vec![]));
    let vampire = bf(&s, P0, &BARONY_VAMPIRE);
    assert_eq!(pt(&s, vampire), (3, 2));
    assert!(s.characteristics(vampire).unwrap().has_subtype("Vampire"));
}

#[test]
fn corrupt_drains_one_per_swamp() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn syphon_soul_gains_the_damage_actually_dealt() {
    let s = Scenario::new()
        .hand(P0, &[SYPHON_SOUL])
        .battlefield(P1, &[URZAS_ARMOR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SYPHON_SOUL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21, "1 of the 2 was prevented");
}

/// Gravebane Zombie: dying, it goes on top of its owner's library instead.
#[test]
fn gravebane_zombie_goes_on_top_of_the_library_instead_of_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEBANE_ZOMBIE])
        .library(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let zombie = s.find_on_battlefield(P0, &GRAVEBANE_ZOMBIE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(zombie)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRAVEBANE_ZOMBIE).is_none());
    assert!(s.player(P0).graveyard.is_empty());
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Gravebane Zombie");
}

/// Initiates of the Ebon Hand: {1}: Add {B}; the fourth activation this
/// turn also sets up its sacrifice at the next end step.
#[test]
fn initiates_of_the_ebon_hand_burns_out_after_four_activations() {
    let s = Scenario::new()
        .battlefield(P0, &[INITIATES_OF_THE_EBON_HAND])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .build();
    let initiates = s
        .find_on_battlefield(P0, &INITIATES_OF_THE_EBON_HAND)
        .unwrap();
    let pump = |s: &GameState| {
        let colorless = s
            .player(P0)
            .mana_pool
            .units
            .iter()
            .position(|u| u.kind == ManaType::Colorless)
            .unwrap();
        activate(
            s,
            P0,
            initiates,
            0,
            vec![],
            Payment::from_pool().with_pool(vec![colorless]),
        )
        .unwrap()
    };
    let s = pump(&pump(&pump(&s)));
    assert!(s.delayed_triggers.is_empty(), "three times isn't enough");
    let s = pump(&s);
    assert_eq!(s.delayed_triggers.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 4, "four {{B}}");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &INITIATES_OF_THE_EBON_HAND)
            .is_none()
    );
}

#[test]
fn infinite_obliteration_exiles_every_card_with_the_chosen_creature_name() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[INFINITE_OBLITERATION])
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFINITE_OBLITERATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let try_name = |n: &str| {
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: n.into(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_name("Lightning Bolt").is_err(),
        "201.4a: a creature card name"
    );
    let s = name(&s, P0, "Bear Cub");
    let bears: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.owner == P1 && o.card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, bears);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Necromentia: not a basic land name; every card with the name is
/// exiled, and the opponent gets a 2/2 Zombie for each one from their hand.
#[test]
fn necromentia_exiles_the_name_and_pays_zombies_for_the_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[NECROMENTIA])
        .hand(P1, &[BEAR_CUB, BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROMENTIA,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let refused = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Forest".into(),
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not a basic land card name");
    let s = name(&s, P0, "Bear Cub");
    let bears: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.owner == P1 && o.card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, bears);
    assert_eq!(s.exile.len(), 4);
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 2, "two were exiled from the hand");
}

#[test]
fn necrotic_plague_makes_its_creature_sacrifice_itself_then_moves_on() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &NECROTIC_PLAGUE, P1, &BEAR_CUB)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "sacrificed");
    let s = choose_targets(&s, P1, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let plague = s.find_on_battlefield(P0, &NECROTIC_PLAGUE).unwrap();
    assert_eq!(s.object(plague).unwrap().attached_to, Some(angel));
}

#[test]
fn tavern_swindler_pays_three_life_and_may_win_six() {
    for seed in 0..6 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[TAVERN_SWINDLER])
            .build();
        let swindler = s.find_on_battlefield(P0, &TAVERN_SWINDLER).unwrap();
        let s = resolve_top(&act(&s, GameAction::activate(P0, swindler, 0).build()));
        let won = s
            .log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("wins the coin flip"));
        assert_eq!(s.player(P0).life, if won { 23 } else { 17 });
    }
}

fn bolt_player(s: &GameState, caster: PlayerId, player: PlayerId) -> GameState {
    resolve_top(&cast(
        s,
        caster,
        &LIGHTNING_BOLT,
        vec![Target::Player(player)],
        Payment::from_pool(),
    ))
}

/// Lich: "if you would gain life, draw that many cards instead" (Nutrient
/// Block's 3 life become 3 cards; its own trigger draws one more).
#[test]
fn lich_draws_instead_of_gaining_life() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH, NUTRIENT_BLOCK])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .life(P0, 5)
        .build();
    let block = s.find_on_battlefield(P0, &NUTRIENT_BLOCK).unwrap();
    let index = ability_index(&s, block, "You gain 3 life");
    let s = activate(&s, P0, block, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 5);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Lich: dealt 3 damage, its controller sacrifices three of their four
/// nontoken permanents (their choice) and stays in the game below 0 life.
#[test]
fn lich_sacrifices_that_many_nontoken_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .life(P0, 1)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&bolt_player(&s, P1, P0));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { count: 3, .. },
            ..
        })
    ));
    let s = choose(&s, P0, swamps);
    assert_eq!(s.player(P0).life, -2);
    assert!(s.find_on_battlefield(P0, &LICH).is_some());
    assert!(s.player(P0).in_game());
}

/// Lich: with fewer nontoken permanents than the damage, its controller
/// sacrifices what they have and loses the game.
#[test]
fn lich_loses_the_game_when_it_cant_sacrifice_enough() {
    let s = Scenario::new()
        .battlefield(P0, &[LICH, SWAMP])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&bolt_player(&s, P1, P0));
    assert!(!s.player(P0).in_game());
}

/// Phylactery Lich: as it enters, the chosen artifact gets a phylactery
/// counter; it stays while its controller has one.
#[test]
fn phylactery_lich_puts_a_counter_on_an_artifact_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[NUTRIENT_BLOCK, NUTRIENT_BLOCK])
        .hand(P0, &[PHYLACTERY_LICH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYLACTERY_LICH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChooseObject { .. })
    ));
    let blocks = s.find_all_on_battlefield(P0, &NUTRIENT_BLOCK);
    let s = choose(&s, P0, vec![blocks[0]]);
    let phylactery = CounterKind::Named("phylactery".into());
    assert_eq!(s.object(blocks[0]).unwrap().counter(&phylactery), 1);
    assert_eq!(s.object(blocks[1]).unwrap().counter(&phylactery), 0);
    assert!(s.find_on_battlefield(P0, &PHYLACTERY_LICH).is_some());
    assert!(s.stack.is_empty());
}

/// Phylactery Lich: with no artifact, nothing gets a counter, and "when
/// you control no permanents with phylactery counters" sacrifices it
/// (indestructible doesn't stop a sacrifice).
#[test]
fn phylactery_lich_without_an_artifact_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[PHYLACTERY_LICH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYLACTERY_LICH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &PHYLACTERY_LICH).is_some());
}

// ----- Bartizan Bats ----------------------------------------------------------

#[test]
fn bartizan_bats_is_a_3_1_flier() {
    let s = Scenario::new()
        .hand(P0, &[BARTIZAN_BATS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &BARTIZAN_BATS, vec![]));
    let bats = bf(&s, P0, &BARTIZAN_BATS);
    assert_eq!(pt(&s, bats), (3, 1));
    assert!(s.has_keyword(bats, Keyword::Flying));
}

// ----- Beacon of Unrest -------------------------------------------------------

/// "Put target artifact or creature card from a graveyard onto the
/// battlefield under your control. Shuffle Beacon of Unrest into its owner's
/// library."
#[test]
fn beacon_of_unrest_steals_a_creature_card_and_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[BEACON_OF_UNREST])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(
        &s,
        &BEACON_OF_UNREST,
        vec![Target::Object(bear)],
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(!in_graveyard(&s, P0, &BEACON_OF_UNREST));
    assert!(find_in_library(&s, P0, &BEACON_OF_UNREST).is_some());
}

#[test]
fn beacon_of_unrest_returns_an_artifact_card_but_not_a_land() {
    let s = Scenario::new()
        .hand(P0, &[BEACON_OF_UNREST])
        .graveyard(P0, &[ALCHEMISTS_VIAL, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let refused = try_cast(
        &s,
        P0,
        &BEACON_OF_UNREST,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "a land card isn't a legal target");
    let vial = s.find_in_graveyard(P0, &ALCHEMISTS_VIAL).unwrap();
    let s = resolve_top(&cast_pool(
        &s,
        &BEACON_OF_UNREST,
        vec![Target::Object(vial)],
    ));
    assert!(s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).is_some());
}

// ----- Befoul -----------------------------------------------------------------

/// "Destroy target land or nonblack creature. It can't be regenerated."
#[test]
fn befoul_destroys_a_land_or_a_nonblack_creature() {
    let s = Scenario::new()
        .hand(P0, &[BEFOUL])
        .battlefield(P1, &[FOREST, BEAR_CUB, DRUDGE_SKELETONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let refused = try_cast(
        &s,
        P0,
        &BEFOUL,
        vec![Target::Object(skeletons)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "a black creature isn't a legal target");
    let forest = bf(&s, P1, &FOREST);
    let after = resolve_top(&cast_pool(&s, &BEFOUL, vec![Target::Object(forest)]));
    assert!(in_graveyard(&after, P1, &FOREST));
    let bear = bf(&s, P1, &BEAR_CUB);
    let after = resolve_top(&cast_pool(&s, &BEFOUL, vec![Target::Object(bear)]));
    assert!(in_graveyard(&after, P1, &BEAR_CUB));
}

// ----- Bellowing Fiend --------------------------------------------------------

/// "Whenever this creature deals damage to a creature, this creature deals 3
/// damage to that creature's controller and 3 damage to you."
#[test]
fn bellowing_fiend_hurts_the_damaged_creatures_controller_and_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BELLOWING_FIEND])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let fiend = bf(&s, P0, &BELLOWING_FIEND);
    assert!(s.has_keyword(fiend, Keyword::Flying));
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, fiend, bear);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    // The Bear died in combat: its controller is known from last information.
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 17);
}

// ----- Bereavement ------------------------------------------------------------

/// "Whenever a green creature dies, its controller discards a card."
#[test]
fn bereavement_makes_a_dead_green_creatures_controller_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEREAVEMENT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "the Bereavement trigger");
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn bereavement_ignores_a_nongreen_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEREAVEMENT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Black Cat --------------------------------------------------------------

/// "When this creature dies, target opponent discards a card at random."
#[test]
fn black_cat_dying_makes_an_opponent_discard_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_CAT])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cat = bf(&s, P0, &BLACK_CAT);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(cat)]));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

// ----- Black Knight -----------------------------------------------------------

/// "First strike. Protection from white."
#[test]
fn black_knight_has_first_strike_and_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_KNIGHT])
        .hand(P1, &[PACIFISM])
        .mana(P1, ManaType::White, 2)
        .active_player(P1)
        .build();
    let knight = bf(&s, P0, &BLACK_KNIGHT);
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    let refused = try_cast(
        &s,
        P1,
        &PACIFISM,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "a white Aura can't target it");
}

// ----- Blackmail --------------------------------------------------------------

/// "Target player reveals three cards from their hand and you choose one of
/// them. That player discards that card."
#[test]
fn blackmail_discards_one_of_the_three_revealed_cards() {
    let s = Scenario::new()
        .hand(P0, &[BLACKMAIL])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let hand = |s: &GameState, card: &OracleId| s.find_in_hand(P1, card).unwrap();
    let s = resolve_top(&cast_pool(&s, &BLACKMAIL, vec![Target::Player(P1)]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = choose(
        &s,
        P1,
        vec![hand(&s, &FOREST), hand(&s, &ISLAND), hand(&s, &BEAR_CUB)],
    );
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let unrevealed = hand(&s, &SWAMP);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![unrevealed],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a revealed card can be chosen"
    );
    let s = choose(&s, P0, vec![hand(&s, &BEAR_CUB)]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).hand.len(), 3);
}

#[test]
fn blackmail_with_fewer_than_three_cards_reveals_them_all() {
    let s = Scenario::new()
        .hand(P0, &[BLACKMAIL])
        .hand(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &BLACKMAIL, vec![Target::Player(P1)]));
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P0, .. })),
        "P1 has nothing to choose: you choose at once"
    );
    let s = choose(&s, P0, vec![s.find_in_hand(P1, &FOREST).unwrap()]);
    assert!(in_graveyard(&s, P1, &FOREST));
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Bladebrand -------------------------------------------------------------

/// "Target creature gains deathtouch until end of turn. Draw a card."
#[test]
fn bladebrand_grants_deathtouch_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLADEBRAND])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &BLADEBRAND, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert!(
        !s.has_keyword(bear, Keyword::Deathtouch),
        "until end of turn"
    );
}

// ----- Blight -----------------------------------------------------------------

/// "Enchant land. When enchanted land becomes tapped, destroy it."
#[test]
fn blight_destroys_the_enchanted_land_when_it_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST])
        .attached(P0, &BLIGHT, P1, &FOREST)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "the Blight trigger");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &FOREST));
    assert!(in_graveyard(&s, P0, &BLIGHT), "the Aura goes with it");
}

// ----- Blightcaster -----------------------------------------------------------

/// "Whenever you cast an enchantment spell, you may have target creature get
/// -2/-2 until end of turn."
/// "Creatures your opponents control can't have +1/+1 counters put on
/// them": theirs get none, yours do, and other kinds still go on.
#[test]
fn blightbeetle_stops_plus_one_counters_on_opposing_creatures() {
    let grow = |name: &str, counter: CounterKind| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter,
                count: Amount::Fixed(1),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTBEETLE, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, grow("Test Grow", CounterKind::PlusOnePlusOne))
        .card_in_hand(P0, grow("Test Wither", CounterKind::MinusOneMinusOne))
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let card = s.find_in_hand_named(P0, "Test Grow").unwrap();
    let cast_at = |s: &GameState, card, target| {
        resolve_top(
            &cast_from(
                s,
                P0,
                card,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let on_bears = cast_at(&s, card, bears);
    assert_eq!(
        on_bears
            .object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let on_lions = cast_at(&s, card, lions);
    assert_eq!(
        on_lions
            .object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let wither = s.find_in_hand_named(P0, "Test Wither").unwrap();
    let withered = cast_at(&s, wither, bears);
    assert_eq!(
        withered
            .object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

/// "Protection from green": a green spell can't target it.
#[test]
fn blightbeetle_has_protection_from_green() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTBEETLE])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let beetle = bf(&s, P0, &BLIGHTBEETLE);
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(beetle)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn blightcaster_shrinks_a_creature_when_you_cast_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTCASTER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BAD_MOON])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &BAD_MOON, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(in_graveyard(&yes, P1, &BEAR_CUB));
    let no = option(&s, P0, 0);
    assert_eq!(pt(&no, bear), (2, 2));
}

#[test]
fn blightcaster_ignores_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTCASTER])
        .hand(P0, &[BARTIZAN_BATS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_pool(&s, &BARTIZAN_BATS, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

// ----- Blighted Shaman --------------------------------------------------------

/// "{T}, Sacrifice a Swamp: Target creature gets +1/+1 until end of turn.
/// {T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn."
#[test]
fn blighted_shaman_sacrifices_a_swamp_or_a_creature_to_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTED_SHAMAN, SWAMP, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let shaman = bf(&s, P0, &BLIGHTED_SHAMAN);
    let swamp = bf(&s, P0, &SWAMP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };

    let index = ability_index(&s, shaman, "Sacrifice a Swamp");
    assert!(
        activate(
            &s,
            P0,
            shaman,
            index,
            vec![Target::Object(bear)],
            sacrificing(lions)
        )
        .is_err(),
        "a creature isn't a Swamp"
    );
    let after = activate(
        &s,
        P0,
        shaman,
        index,
        vec![Target::Object(bear)],
        sacrificing(swamp),
    );
    let after = resolve_top(&after.unwrap());
    assert!(in_graveyard(&after, P0, &SWAMP));
    assert!(after.object(shaman).unwrap().tapped);
    assert_eq!(pt(&after, bear), (3, 3));

    let index = ability_index(&s, shaman, "Sacrifice a creature");
    let after = activate(
        &s,
        P0,
        shaman,
        index,
        vec![Target::Object(bear)],
        sacrificing(lions),
    );
    let after = resolve_top(&after.unwrap());
    assert!(in_graveyard(&after, P0, &SAVANNAH_LIONS));
    assert_eq!(pt(&after, bear), (4, 4));
}

// ----- Blood Bairn ------------------------------------------------------------

/// "Sacrifice another creature: This creature gets +2/+2 until end of turn."
#[test]
fn blood_bairn_sacrifices_another_creature_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_BAIRN, BEAR_CUB])
        .build();
    let bairn = bf(&s, P0, &BLOOD_BAIRN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, bairn, "Sacrifice another creature");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, bairn, index, vec![], pay(bairn)).is_err(),
        "not itself"
    );
    let s = resolve_top(&activate(&s, P0, bairn, index, vec![], pay(bear)).unwrap());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, bairn), (4, 4));
}

// ----- Blood Burglar ----------------------------------------------------------

/// "During your turn, this creature has lifelink."
#[test]
fn blood_burglar_has_lifelink_only_during_your_turn() {
    let mine = Scenario::new().battlefield(P0, &[BLOOD_BURGLAR]).build();
    let burglar = bf(&mine, P0, &BLOOD_BURGLAR);
    assert!(mine.has_keyword(burglar, Keyword::Lifelink));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOOD_BURGLAR])
        .build();
    let burglar = bf(&theirs, P0, &BLOOD_BURGLAR);
    assert!(!theirs.has_keyword(burglar, Keyword::Lifelink));
}

// ----- Blood Divination -------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Draw three
/// cards."
#[test]
fn blood_divination_sacrifices_and_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLOOD_DIVINATION])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &BLOOD_DIVINATION, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &BLOOD_DIVINATION,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Blood Glutton ----------------------------------------------------------

#[test]
fn blood_glutton_is_a_4_3_lifelinker() {
    let s = Scenario::new().battlefield(P0, &[BLOOD_GLUTTON]).build();
    let glutton = bf(&s, P0, &BLOOD_GLUTTON);
    assert_eq!(pt(&s, glutton), (4, 3));
    let s = attack_with(&s, &[glutton]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

// ----- Blood Host -------------------------------------------------------------

/// "{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature
/// and you gain 2 life."
#[test]
fn blood_host_sacrifices_for_a_counter_and_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_HOST, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let host = bf(&s, P0, &BLOOD_HOST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, host, "Sacrifice another creature");
    let s = activate(
        &s,
        P0,
        host,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, host), (4, 4));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Blood Pet --------------------------------------------------------------

/// "Sacrifice this creature: Add {B}."
#[test]
fn blood_pet_sacrifices_itself_for_black_mana() {
    let s = Scenario::new().battlefield(P0, &[BLOOD_PET]).build();
    let pet = bf(&s, P0, &BLOOD_PET);
    let s = activate(&s, P0, pet, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    assert!(in_graveyard(&s, P0, &BLOOD_PET));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

// ----- Blood Reckoning --------------------------------------------------------

/// "Whenever a creature attacks you or a planeswalker you control, that
/// creature's controller loses 1 life."
#[test]
fn blood_reckoning_charges_each_attacker_one_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOOD_RECKONING])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear, lions], P0);
    assert_eq!(s.stack.len(), 2, "one trigger per attacker");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn blood_reckoning_ignores_your_own_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_RECKONING, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[bear]);
    assert!(s.stack.is_empty());
}

// ----- Blood Seeker -----------------------------------------------------------

/// "Whenever a creature an opponent controls enters, you may have that
/// player lose 1 life."
#[test]
fn blood_seeker_may_drain_an_opponent_whose_creature_enters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOOD_SEEKER])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the Blood Seeker trigger");
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P1).life, 19);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P1).life, 20);
}

#[test]
fn blood_seeker_ignores_your_own_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_SEEKER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

// ----- Blood Tithe ------------------------------------------------------------

/// "Each opponent loses 3 life. You gain life equal to the life lost this
/// way."
#[test]
fn blood_tithe_drains_three() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_TITHE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &BLOOD_TITHE, vec![]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Blood for Bones --------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Return a
/// creature card from your graveyard to the battlefield, then return another
/// creature card from your graveyard to your hand."
#[test]
fn blood_for_bones_returns_one_creature_to_play_and_another_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BARTIZAN_BATS])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SWAMP])
        .hand(P0, &[BLOOD_FOR_BONES])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bats = bf(&s, P0, &BARTIZAN_BATS);
    assert!(try_cast(&s, P0, &BLOOD_FOR_BONES, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &BLOOD_FOR_BONES,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bats)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a creature card"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // The sacrificed Bats are a creature card in the graveyard too.
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(in_graveyard(&s, P0, &BARTIZAN_BATS));
}

#[test]
fn blood_for_bones_with_one_creature_card_returns_it_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[BARTIZAN_BATS])
        .hand(P0, &[BLOOD_FOR_BONES])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bats = bf(&s, P0, &BARTIZAN_BATS);
    let s = cast(
        &s,
        P0,
        &BLOOD_FOR_BONES,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bats)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let bats = s.find_in_graveyard(P0, &BARTIZAN_BATS).unwrap();
        choose(&s, P0, vec![bats])
    } else {
        s
    };
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &BARTIZAN_BATS).is_some());
    assert!(in_graveyard(&s, P0, &BLOOD_FOR_BONES));
}

// ----- Bloodhunter Bat --------------------------------------------------------

/// "Flying. When this creature enters, target player loses 2 life and you
/// gain 2 life."
#[test]
fn bloodhunter_bat_drains_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BLOODHUNTER_BAT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &BLOODHUNTER_BAT, vec![]));
    let bat = bf(&s, P0, &BLOODHUNTER_BAT);
    assert!(s.has_keyword(bat, Keyword::Flying));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Mole Worms: the land it taps stays tapped while the Worms do; its
/// controller may keep them tapped in the untap step.
#[test]
fn mole_worms_hold_a_land_while_they_stay_tapped() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[MOLE_WORMS])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let worms = s.find_on_battlefield(P0, &MOLE_WORMS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            worms,
            1,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(forest).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let kept = choose(&s, P0, vec![]);
    let kept = advance_until(&kept, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(kept.object(forest).unwrap().tapped);
    let freed = choose(&s, P0, vec![worms]);
    let freed = advance_until(&freed, |s| {
        s.turn.number == 4 && s.turn.step == Step::Upkeep
    });
    assert!(!freed.object(forest).unwrap().tapped);
}

// ----- Combat -----

/// Passes until the defending player is asked for blockers.
fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn blocks(s: &GameState, pairs: &[(ObjectId, ObjectId)]) -> GameState {
    act(
        s,
        GameAction::declare_blockers(
            P1,
            pairs
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
    )
}

/// Resolves the stack, passes to the end of combat step and resolves what
/// triggers there.
fn through_end_of_combat(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.pending.is_none()
    });
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// A green 1/4 that survives the combat damage these cards deal.
fn sturdy() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sturdy"),
        "Sturdy",
        "{1}{G}",
        &["Test"],
        1,
        4,
    )
}

fn named_in_graveyard(s: &GameState, player: PlayerId, name: &str) -> bool {
    s.player(player)
        .graveyard
        .iter()
        .any(|c| s.object(*c).is_some_and(|o| o.card.name == name))
}

#[test]
fn deathgazer_destroys_a_nonblack_creature_blocking_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEATHGAZER])
        .permanent(P1, sturdy())
        .build();
    let gazer = s.find_on_battlefield(P0, &DEATHGAZER).unwrap();
    let sturdy = s.find_on_battlefield_named(P1, "Sturdy").unwrap();
    let s = to_blockers(&attack(&s, P0, &[gazer], P1));
    let s = blocks(&s, &[(sturdy, gazer)]);
    // Rule 509.3d: "becomes blocked by a nonblack creature".
    assert_eq!(s.stack.len(), 1);
    let s = through_end_of_combat(&s);
    assert!(named_in_graveyard(&s, P1, "Sturdy"));
}

#[test]
fn abomination_ignores_a_creature_that_isnt_green_or_white() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ABOMINATION])
        .battlefield(P1, &[DEATHGAZER])
        .permanent(P1, sturdy())
        .build();
    let abomination = s.find_on_battlefield(P0, &ABOMINATION).unwrap();
    let gazer = s.find_on_battlefield(P1, &DEATHGAZER).unwrap();
    let sturdy = s.find_on_battlefield_named(P1, "Sturdy").unwrap();
    let s = to_blockers(&attack(&s, P0, &[abomination], P1));
    let s = blocks(&s, &[(gazer, abomination), (sturdy, abomination)]);
    // Abomination triggers for the green creature only (and Deathgazer
    // blocking a black creature triggers nothing).
    let from_abomination = s
        .stack
        .iter()
        .filter(|e| e.source_object() == abomination)
        .count();
    assert_eq!((from_abomination, s.stack.len()), (1, 1));
    let s = through_end_of_combat(&s);
    assert!(named_in_graveyard(&s, P1, "Sturdy"));
    // Nothing destroys the black Abomination.
    assert!(s.find_on_battlefield(P0, &ABOMINATION).is_some());
}

// ----- Duskmantle Prowler -------------------------------------------------------

/// "Haste. Exalted."
#[test]
fn duskmantle_prowler_attacks_at_once_and_exalts() {
    let s = Scenario::new()
        .hand(P0, &[DUSKMANTLE_PROWLER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUSKMANTLE_PROWLER,
        vec![],
        Payment::from_pool(),
    ));
    let prowler = s.find_on_battlefield(P0, &DUSKMANTLE_PROWLER).unwrap();
    let s = resolve_top(&attack_with(&s, &[prowler]));
    assert_eq!(s.power(prowler), Some(3));
}

/// Casts `card` (paid with `mana`), after a Lightning Bolt to the opponent
/// if `thirsty`; returns the permanent's +1/+1 counters.
fn bloodthirst_counters(card: &OracleId, mana: ManaType, n: u32, thirsty: bool) -> u32 {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, card.clone()])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, mana, n)
        .build();
    let s = if thirsty {
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    } else {
        s
    };
    let mut s = cast(&s, P0, card, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let id = s.find_on_battlefield(P0, card).unwrap();
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Bloodthirst creatures ------------------------------------------------------

/// "Bloodthirst N": N +1/+1 counters if an opponent was dealt damage this
/// turn.
#[test]
fn black_bloodthirst_creatures() {
    for (card, n) in [
        (BLOODRAGE_VAMPIRE, 1),
        (DUSKHUNTER_BAT, 1),
        (VAMPIRE_OUTCASTS, 2),
        (BLOODLORD_OF_VAASGOTH, 3),
    ] {
        assert_eq!(
            bloodthirst_counters(&card, ManaType::Black, 5, false),
            0,
            "{card}"
        );
        assert_eq!(
            bloodthirst_counters(&card, ManaType::Black, 5, true),
            n,
            "{card}"
        );
    }
}

// ----- Bloodlord of Vaasgoth -----------------------------------------------------

/// "Whenever you cast a Vampire creature spell, it gains bloodthirst 3":
/// not a non-Vampire.
#[test]
fn bloodlord_of_vaasgoth_gives_only_vampires_bloodthirst() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, DUSKHUNTER_BAT])
        .battlefield(P0, &[BLOODLORD_OF_VAASGOTH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &DUSKHUNTER_BAT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Bat isn't a Vampire");
    let s = resolve_top(&s);
    let bat = s.find_on_battlefield(P0, &DUSKHUNTER_BAT).unwrap();
    assert_eq!(
        s.object(bat).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Greater Werewolf ----------------------------------------------------------

/// "At end of combat, put a -0/-2 counter on each creature blocking or
/// blocked by this creature."
#[test]
fn greater_werewolf_shrinks_its_blockers_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATER_WEREWOLF, SAVANNAH_LIONS])
        .battlefield(P1, &[WOLVERINE_PACK, BEAR_CUB])
        .build();
    let wolf = s.find_on_battlefield(P0, &GREATER_WEREWOLF).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let pack = s.find_on_battlefield(P1, &WOLVERINE_PACK).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[wolf, lions]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: pack,
                attacker: wolf,
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let minus = CounterKind::power_toughness(0, -2);
    assert!(
        s.find_on_battlefield(P1, &WOLVERINE_PACK).is_none(),
        "2 damage and 2 toughness"
    );
    assert_eq!(s.object(bear).unwrap().counter(&minus), 0, "not blocking");
    assert_eq!(s.object(lions).unwrap().counter(&minus), 0, "unblocked");
}

// ----- Bloodsoaked Altar ------------------------------------------------------

/// "{T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black
/// Demon creature token with flying. Activate only as a sorcery."
#[test]
fn bloodsoaked_altar_makes_a_demon_for_its_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODSOAKED_ALTAR, BEAR_CUB])
        .hand(P0, &[SWAMP])
        .build();
    let altar = bf(&s, P0, &BLOODSOAKED_ALTAR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let index = ability_index(&s, altar, "Create a 5/5");
    let payment = Payment {
        additional: vec![
            AdditionalCost::Discard(swamp),
            AdditionalCost::Sacrifice(bear),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, altar, index, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let demon = s.find_on_battlefield_named(P0, "Demon Token").unwrap();
    assert_eq!(pt(&s, demon), (5, 5));
    assert!(s.has_keyword(demon, Keyword::Flying));
}

#[test]
fn bloodsoaked_altar_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOODSOAKED_ALTAR, BEAR_CUB])
        .hand(P0, &[SWAMP])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let altar = bf(&s, P0, &BLOODSOAKED_ALTAR);
    let payment = Payment {
        additional: vec![
            AdditionalCost::Discard(s.find_in_hand(P0, &SWAMP).unwrap()),
            AdditionalCost::Sacrifice(bf(&s, P0, &BEAR_CUB)),
        ],
        ..Payment::default()
    };
    let index = ability_index(&s, altar, "Create a 5/5");
    assert!(activate(&s, P0, altar, index, vec![], payment).is_err());
}

// ----- Bloodthirsty Aerialist -------------------------------------------------

fn gain_two() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain-two"), "Test Gain", "{0}")
        .spell(vec![], Effect::gain_life(2))
}

/// "Flying. Whenever you gain life, put a +1/+1 counter on this creature."
#[test]
fn bloodthirsty_aerialist_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHIRSTY_AERIALIST])
        .card_in_hand(P0, gain_two())
        .build();
    let aerialist = bf(&s, P0, &BLOODTHIRSTY_AERIALIST);
    assert!(s.has_keyword(aerialist, Keyword::Flying));
    let gain = s.find_in_hand_named(P0, "Test Gain").unwrap();
    let s = resolve_top(&cast_from(&s, P0, gain, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "the Aerialist trigger");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, aerialist), (3, 4));
}

// ----- Bloodthrone Vampire ----------------------------------------------------

/// "Sacrifice a creature: This creature gets +2/+2 until end of turn."
#[test]
fn bloodthrone_vampire_sacrifices_a_creature_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHRONE_VAMPIRE, BEAR_CUB])
        .build();
    let vampire = bf(&s, P0, &BLOODTHRONE_VAMPIRE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, vampire, "Sacrifice a creature");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, vampire, index, vec![], pay(bear)).unwrap());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, vampire), (3, 3));
    // It can sacrifice itself too.
    let s = activate(&s, P0, vampire, index, vec![], pay(vampire)).unwrap();
    assert!(in_graveyard(&s, P0, &BLOODTHRONE_VAMPIRE));
}

// ----- Bog Imp, Bog Raiders, Bogstomper, Catacomb Slug --------------------------

#[test]
fn bog_creatures_have_their_keywords_and_sizes() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_IMP, BOG_RAIDERS, BOGSTOMPER, CATACOMB_SLUG])
        .build();
    let imp = bf(&s, P0, &BOG_IMP);
    assert_eq!(pt(&s, imp), (1, 1));
    assert!(s.has_keyword(imp, Keyword::Flying));
    let raiders = bf(&s, P0, &BOG_RAIDERS);
    assert_eq!(pt(&s, raiders), (2, 2));
    assert!(s.has_keyword(raiders, Keyword::Swampwalk));
    assert_eq!(pt(&s, bf(&s, P0, &BOGSTOMPER)), (6, 5));
    assert_eq!(pt(&s, bf(&s, P0, &CATACOMB_SLUG)), (2, 6));
}

/// Bog Raiders: "Swampwalk": unblockable while the defender has a Swamp.
#[test]
fn bog_raiders_cant_be_blocked_by_a_player_with_a_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_RAIDERS])
        .battlefield(P1, &[BEAR_CUB, SWAMP])
        .build();
    let raiders = bf(&s, P0, &BOG_RAIDERS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_blockers(&attack_with(&s, &[raiders]));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: raiders,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Bog Rats ---------------------------------------------------------------

/// "This creature can't be blocked by Walls."
#[test]
fn bog_rats_cant_be_blocked_by_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_RATS])
        .battlefield(P1, &[ANGELIC_WALL, BEAR_CUB])
        .build();
    let rats = bf(&s, P0, &BOG_RATS);
    let wall = bf(&s, P1, &ANGELIC_WALL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_blockers(&attack_with(&s, &[rats]));
    let declare = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: rats,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(wall).is_err());
    assert!(declare(bear).is_ok());
}

// ----- Bogbrew Witch ----------------------------------------------------------

/// "{2}, {T}: Search your library for a card named Festering Newt or Bubbling
/// Cauldron, put it onto the battlefield tapped, then shuffle."
#[test]
fn bogbrew_witch_fetches_a_festering_newt_tapped() {
    let newt = CardDefinition::creature(
        OracleId::new("test-newt"),
        "Festering Newt",
        "{B}",
        &["Salamander"],
        1,
        1,
    );
    // Puts the graveyard's Newt on top of the library for the Witch to find.
    let stack_it = CardDefinition::instant(OracleId::new("test-stack"), "Test Stack", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BOGBREW_WITCH])
        .card_in_graveyard(P0, newt)
        .card_in_hand(P0, stack_it)
        .library(P0, &[SWAMP, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let newt = s.player(P0).graveyard[0];
    let spell = s.find_in_hand_named(P0, "Test Stack").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(newt)],
            Payment::default(),
        )
        .unwrap(),
    );
    let witch = bf(&s, P0, &BOGBREW_WITCH);
    let index = ability_index(&s, witch, "Search your library");
    let s = resolve_top(&activate(&s, P0, witch, index, vec![], Payment::from_pool()).unwrap());
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only the named cards"
    );
    let newt = find_in_library(&s, P0, &OracleId::new("test-newt")).unwrap();
    let s = choose(&s, P0, vec![newt]);
    let newt = s.find_on_battlefield_named(P0, "Festering Newt").unwrap();
    assert!(s.object(newt).unwrap().tapped);
    assert!(s.object(witch).unwrap().tapped);
}

// ----- Bone Dragon ------------------------------------------------------------

/// "Flying. {3}{B}{B}, Exile seven other cards from your graveyard: Return
/// this card from your graveyard to the battlefield tapped."
#[test]
fn bone_dragon_returns_by_exiling_seven_other_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[BONE_DRAGON])
        .graveyard(P0, &[SWAMP; 7])
        .mana(P0, ManaType::Black, 5)
        .build();
    let dragon = s.find_in_graveyard(P0, &BONE_DRAGON).unwrap();
    let swamps: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != dragon)
        .collect();
    let index = ability_index(&s, dragon, "Exile seven other cards");
    let exile = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::from_pool()
    };
    let mut with_itself = swamps[..6].to_vec();
    with_itself.push(dragon);
    assert!(
        activate(&s, P0, dragon, index, vec![], exile(with_itself)).is_err(),
        "other cards"
    );
    assert!(
        activate(&s, P0, dragon, index, vec![], exile(swamps[..6].to_vec())).is_err(),
        "seven of them"
    );
    let s = resolve_top(&activate(&s, P0, dragon, index, vec![], exile(swamps)).unwrap());
    let dragon = bf(&s, P0, &BONE_DRAGON);
    assert!(s.object(dragon).unwrap().tapped);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.player(P0).graveyard.is_empty());
}

// ----- Bone Splinters ---------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Destroy
/// target creature."
#[test]
fn bone_splinters_sacrifices_a_creature_and_destroys_another() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BONE_SPLINTERS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &BONE_SPLINTERS,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONE_SPLINTERS,
        vec![Target::Object(lions)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Boneclad Necromancer ---------------------------------------------------

/// "When this creature enters, you may exile target creature card from a
/// graveyard. If you do, create a 2/2 black Zombie creature token."
#[test]
fn boneclad_necromancer_may_exile_a_creature_card_for_a_zombie() {
    let s = Scenario::new()
        .graveyard(P1, &[BEAR_CUB, SWAMP])
        .hand(P0, &[BONECLAD_NECROMANCER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &BONECLAD_NECROMANCER, vec![]));
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let swamp = s.find_in_graveyard(P1, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(swamp)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a creature card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let zombie = yes.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!(pt(&yes, zombie), (2, 2));
    let no = option(&s, P0, 0);
    assert!(in_graveyard(&no, P1, &BEAR_CUB));
    assert!(no.find_on_battlefield_named(P0, "Zombie Token").is_none());
}

// ----- Breeding Pit -----------------------------------------------------------

/// "At the beginning of your upkeep, sacrifice this enchantment unless you pay
/// {B}{B}."
#[test]
fn breeding_pit_is_sacrificed_unless_you_pay_bb() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BREEDING_PIT, SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(paid.find_on_battlefield(P0, &BREEDING_PIT).is_some());
    let declined = pay(&s, P0, None);
    assert!(in_graveyard(&declined, P0, &BREEDING_PIT));
}

/// "At the beginning of your end step, create a 0/1 black Thrull creature
/// token."
#[test]
fn breeding_pit_makes_a_thrull_at_your_end_step() {
    let s = Scenario::new().battlefield(P0, &[BREEDING_PIT]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let thrull = s.find_on_battlefield_named(P0, "Thrull Token").unwrap();
    assert_eq!(pt(&s, thrull), (0, 1));
    assert!(
        s.characteristics(thrull)
            .unwrap()
            .colors
            .contains(&Color::Black)
    );
}

// ----- Brink of Disaster ------------------------------------------------------

/// "Enchant creature or land. When enchanted permanent becomes tapped,
/// destroy it."
#[test]
fn brink_of_disaster_destroys_the_enchanted_land_when_it_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST])
        .attached(P0, &BRINK_OF_DISASTER, P1, &FOREST)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "the Brink trigger");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn brink_of_disaster_destroys_the_enchanted_creature_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &BRINK_OF_DISASTER, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[bear]);
    assert_eq!(s.stack.len(), 1, "the Brink trigger");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

// ----- Broken Visage ----------------------------------------------------------

/// "Destroy target nonartifact attacking creature. It can't be regenerated.
/// Create a black Spirit creature token. Its power is equal to that
/// creature's power and its toughness is equal to that creature's toughness.
/// Sacrifice the token at the beginning of the next end step."
#[test]
fn broken_visage_trades_an_attacker_for_a_spirit_until_end_of_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BROKEN_VISAGE])
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[lions], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &BROKEN_VISAGE,
            vec![Target::Object(bear)],
            Payment::tap(&swamps)
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROKEN_VISAGE,
        vec![Target::Object(lions)],
        Payment::tap(&swamps),
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(pt(&s, spirit), (2, 1));
    let chars = s.characteristics(spirit).unwrap();
    assert!(chars.colors.contains(&Color::Black));
    assert!(chars.has_subtype("Spirit"));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_none());
}

// ----- Caged Zombie -----------------------------------------------------------

/// "{1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died
/// this turn."
#[test]
fn caged_zombie_drains_only_after_a_creature_died() {
    let build = |died: bool| {
        Scenario::new()
            .battlefield(P0, &[CAGED_ZOMBIE])
            .mana(P0, ManaType::Black, 2)
            .creature_died_this_turn(died)
            .build()
    };
    let s = build(false);
    let zombie = bf(&s, P0, &CAGED_ZOMBIE);
    let index = ability_index(&s, zombie, "Each opponent loses 2 life");
    assert!(activate(&s, P0, zombie, index, vec![], Payment::from_pool()).is_err());
    let s = build(true);
    let zombie = bf(&s, P0, &CAGED_ZOMBIE);
    let s = resolve_top(&activate(&s, P0, zombie, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Call to the Grave ------------------------------------------------------

/// "At the beginning of each player's upkeep, that player sacrifices a
/// non-Zombie creature of their choice."
#[test]
fn call_to_the_grave_makes_the_upkeep_player_sacrifice_a_non_zombie() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CALL_TO_THE_GRAVE, BEAR_CUB, BOG_RAIDERS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P0);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(
        s.find_on_battlefield(P0, &BOG_RAIDERS).is_some(),
        "a Zombie"
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// "At the beginning of the end step, if no creatures are on the battlefield,
/// sacrifice this enchantment."
#[test]
fn call_to_the_grave_leaves_when_no_creatures_remain() {
    let empty = Scenario::new()
        .battlefield(P0, &[CALL_TO_THE_GRAVE])
        .build();
    let s = advance_until(&empty, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &CALL_TO_THE_GRAVE));
    let occupied = Scenario::new()
        .battlefield(P0, &[CALL_TO_THE_GRAVE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = advance_until(&occupied, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

// ----- Captivating Vampire ----------------------------------------------------

/// "Other Vampire creatures you control get +1/+1. Tap five untapped Vampires
/// you control: Gain control of target creature. It becomes a Vampire in
/// addition to its other types."
#[test]
fn captivating_vampire_steals_a_creature_and_makes_it_a_vampire() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CAPTIVATING_VAMPIRE,
                BARONY_VAMPIRE,
                BARONY_VAMPIRE,
                BARONY_VAMPIRE,
                BARONY_VAMPIRE,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let captivating = bf(&s, P0, &CAPTIVATING_VAMPIRE);
    let mut vampires = s.find_all_on_battlefield(P0, &BARONY_VAMPIRE);
    assert_eq!(pt(&s, vampires[0]), (4, 3));
    assert_eq!(pt(&s, captivating), (2, 2), "only others");
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, captivating, "Gain control of target creature");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            captivating,
            index,
            vec![Target::Object(bear)],
            tap(vampires.clone())
        )
        .is_err(),
        "four aren't enough"
    );
    vampires.push(captivating);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            captivating,
            index,
            vec![Target::Object(bear)],
            tap(vampires),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(s.characteristics(bear).unwrap().has_subtype("Vampire"));
    assert_eq!(pt(&s, bear), (3, 3), "a Vampire it controls");
}

/// "Tap five untapped Vampires you control": a changeling Kindred artifact is
/// a Vampire permanent (rule 109.2), so it can help pay the cost.
#[test]
fn captivating_vampire_counts_noncreature_vampires() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CAPTIVATING_VAMPIRE,
                BARONY_VAMPIRE,
                BARONY_VAMPIRE,
                BARONY_VAMPIRE,
                FIRDOCH_CORE,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let captivating = bf(&s, P0, &CAPTIVATING_VAMPIRE);
    let mut tappers = s.find_all_on_battlefield(P0, &BARONY_VAMPIRE);
    tappers.push(bf(&s, P0, &FIRDOCH_CORE));
    tappers.push(captivating);
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, captivating, "Gain control of target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            captivating,
            index,
            vec![Target::Object(bear)],
            Payment {
                additional: vec![AdditionalCost::Tap(tappers)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
}

// ----- Carrion Ants -----------------------------------------------------------

/// "{1}: This creature gets +1/+1 until end of turn."
#[test]
fn carrion_ants_pump_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_ANTS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let ants = bf(&s, P0, &CARRION_ANTS);
    let index = ability_index(&s, ants, "+1/+1");
    let s = resolve_top(&activate(&s, P0, ants, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, ants, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, ants), (2, 3));
}

// ----- Carrion Crow -----------------------------------------------------------

/// "Flying. This creature enters tapped."
#[test]
fn carrion_crow_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[CARRION_CROW])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &CARRION_CROW, vec![]));
    let crow = bf(&s, P0, &CARRION_CROW);
    assert!(s.object(crow).unwrap().tapped);
    assert!(s.has_keyword(crow, Keyword::Flying));
}

// ----- Carrion Grub -----------------------------------------------------------

/// "This creature gets +X/+0, where X is the greatest power among creature
/// cards in your graveyard."
#[test]
fn carrion_grub_takes_the_greatest_power_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_GRUB])
        .graveyard(P0, &[BEAR_CUB, BOGSTOMPER, SWAMP])
        .graveyard(P1, &[CATACOMB_SLUG])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &CARRION_GRUB)), (6, 5));
    let bare = Scenario::new()
        .battlefield(P0, &[CARRION_GRUB])
        .graveyard(P1, &[BOGSTOMPER])
        .build();
    assert_eq!(pt(&bare, bf(&bare, P0, &CARRION_GRUB)), (0, 5));
}

/// "When this creature enters, mill four cards."
#[test]
fn carrion_grub_mills_four_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CARRION_GRUB])
        .library(P0, &[SWAMP, BEAR_CUB, SWAMP, SWAMP, BOGSTOMPER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &CARRION_GRUB, vec![]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &CARRION_GRUB)), (2, 5));
}

// ----- Carrion Wall -----------------------------------------------------------

/// "Defender. {1}{B}: Regenerate this creature."
#[test]
fn carrion_wall_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_WALL, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let wall = bf(&s, P0, &CARRION_WALL);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let index = ability_index(&s, wall, "Regenerate");
    let s = resolve_top(&activate(&s, P0, wall, index, vec![], Payment::tap(&swamps)).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wall)],
        Payment::tap(&[mountain]),
    ));
    let wall = bf(&s, P0, &CARRION_WALL);
    assert!(s.object(wall).unwrap().tapped, "regenerated");
}

// ----- Caustic Tar ------------------------------------------------------------

/// "Enchant land. Enchanted land has '{T}: Target player loses 3 life.'"
#[test]
fn caustic_tar_lets_the_land_drain_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .attached(P0, &CAUSTIC_TAR, P0, &SWAMP)
        .build();
    let swamp = bf(&s, P0, &SWAMP);
    let index = ability_index(&s, swamp, "Target player loses 3 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            swamp,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(swamp).unwrap().tapped);
}

// ----- Cavalier of Night ------------------------------------------------------

/// "Lifelink. When this creature enters, you may sacrifice another creature.
/// When you do, destroy target creature an opponent controls."
#[test]
fn cavalier_of_night_may_sacrifice_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CAVALIER_OF_NIGHT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &CAVALIER_OF_NIGHT, vec![]));
    let cavalier = bf(&s, P0, &CAVALIER_OF_NIGHT);
    assert!(s.has_keyword(cavalier, Keyword::Lifelink));
    let s = resolve_top(&s);
    // An optional sacrifice: choosing nothing declines.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(declined.stack.is_empty());
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cavalier],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "another creature"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

/// "When this creature dies, return target creature card with mana value 3
/// or less from your graveyard to the battlefield."
#[test]
fn cavalier_of_night_returns_a_small_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_NIGHT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[BEAR_CUB, BOGSTOMPER])
        .hand(P0, &[BONE_SPLINTERS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let cavalier = bf(&s, P0, &CAVALIER_OF_NIGHT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &BONE_SPLINTERS,
        vec![Target::Object(lions)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cavalier)],
            ..Payment::from_pool()
        },
    );
    let stomper = s.find_in_graveyard(P0, &BOGSTOMPER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(stomper)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "mana value 6"
    );
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Cemetery Reaper --------------------------------------------------------

/// "Other Zombie creatures you control get +1/+1. {2}{B}, {T}: Exile target
/// creature card from a graveyard. Create a 2/2 black Zombie creature
/// token."
#[test]
fn cemetery_reaper_pumps_other_zombies_and_makes_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[CEMETERY_REAPER, CYCLOPEAN_MUMMY, BEAR_CUB])
        .battlefield(P1, &[CYCLOPEAN_MUMMY])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let reaper = bf(&s, P0, &CEMETERY_REAPER);
    assert_eq!(pt(&s, reaper), (2, 2), "not itself");
    assert_eq!(pt(&s, bf(&s, P0, &CYCLOPEAN_MUMMY)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &CYCLOPEAN_MUMMY)), (2, 1));
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, reaper, "Exile target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            reaper,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &SAVANNAH_LIONS);
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!(pt(&s, zombie), (3, 3));
}

// ----- Child of Night ---------------------------------------------------------

/// "Lifelink"
#[test]
fn child_of_night_is_a_2_1_lifelinker() {
    let s = Scenario::new().battlefield(P0, &[CHILD_OF_NIGHT]).build();
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    assert_eq!(pt(&s, child), (2, 1));
    assert!(s.has_keyword(child, Keyword::Lifelink));
}

// ----- Cloak of Confusion -----------------------------------------------------

/// "Whenever enchanted creature attacks and isn't blocked, you may have it
/// assign no combat damage this turn. If you do, defending player discards
/// a card at random."
#[test]
fn cloak_of_confusion_trades_combat_damage_for_a_random_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CLOAK_OF_CONFUSION, P0, &BEAR_CUB)
        .hand(P1, &[SWAMP, FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[bear]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let accepted = option(&s, P0, 1);
    assert_eq!(accepted.player(P1).hand.len(), 1);
    assert_eq!(accepted.player(P1).graveyard.len(), 1);
    let accepted = advance_until(&accepted, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(accepted.player(P1).life, 20, "no combat damage");
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P1).hand.len(), 2);
    let declined = advance_until(&declined, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(declined.player(P1).life, 18);
}

// ----- Coercion ---------------------------------------------------------------

/// "Target opponent reveals their hand. You choose a card from it. That
/// player discards that card."
#[test]
fn coercion_discards_the_card_you_choose() {
    let s = Scenario::new()
        .hand(P0, &[COERCION])
        .hand(P1, &[BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &COERCION, vec![Target::Player(P1)]));
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(in_graveyard(&s, P1, &SWAMP));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

// ----- Consecrated by Blood ---------------------------------------------------

fn shielded(s: &GameState, id: ObjectId) -> bool {
    s.continuous_effects.iter().any(|e| {
        e.affected.contains(&id) && matches!(e.kind, ContinuousEffectKind::RegenerationShield)
    })
}

/// "Enchanted creature gets +2/+2 and has flying and 'Sacrifice two other
/// creatures: Regenerate this creature.'"
#[test]
fn consecrated_by_blood_pumps_and_regenerates_for_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .attached(P0, &CONSECRATED_BY_BLOOD, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let lions = s.find_all_on_battlefield(P0, &SAVANNAH_LIONS);
    let index = ability_index(&s, bear, "Regenerate this creature");
    let sacrifice = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, bear, index, vec![], sacrifice(&[lions[0], bear])).is_err(),
        "two other creatures"
    );
    let s = resolve_top(&activate(&s, P0, bear, index, vec![], sacrifice(&lions)).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(shielded(&s, bear));
}

// ----- Contaminated Bond ------------------------------------------------------

/// "Whenever enchanted creature attacks or blocks, its controller loses 3
/// life."
#[test]
fn contaminated_bond_costs_its_creatures_controller_three_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &CONTAMINATED_BOND, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&attack_with(&s, &[bear]));
    assert_eq!(s.player(P0).life, 17, "attacks");
    assert_eq!(s.player(P1).life, 20);

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &CONTAMINATED_BOND, P1, &SAVANNAH_LIONS)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = advance_until(&attack_with(&s, &[bear]), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, lions, bear));
    assert_eq!(s.player(P1).life, 17, "blocks");
    assert_eq!(s.player(P0).life, 20);
}

// ----- Corpse Hauler ----------------------------------------------------------

/// "{2}{B}, Sacrifice this creature: Return target creature card from your
/// graveyard to your hand."
#[test]
fn corpse_hauler_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_HAULER])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hauler = bf(&s, P0, &CORPSE_HAULER);
    let index = ability_index(&s, hauler, "Return target creature card");
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            hauler,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "your graveyard"
    );
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hauler,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(in_graveyard(&s, P0, &CORPSE_HAULER));
}

// ----- Cosmic Horror ----------------------------------------------------------

/// "At the beginning of your upkeep, destroy this creature unless you pay
/// {3}{B}{B}{B}. If this creature is destroyed this way, it deals 7 damage
/// to you."
#[test]
fn cosmic_horror_is_destroyed_and_hurts_you_unless_you_pay() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(
            P0,
            &[COSMIC_HORROR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let horror = bf(&s, P0, &COSMIC_HORROR);
    assert!(s.has_keyword(horror, Keyword::FirstStrike));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(paid.find_on_battlefield(P0, &COSMIC_HORROR).is_some());
    assert_eq!(paid.player(P0).life, 20);
    let declined = pay(&s, P0, None);
    assert!(in_graveyard(&declined, P0, &COSMIC_HORROR));
    assert_eq!(declined.player(P0).life, 13);
}

// ----- Covenant of Blood ------------------------------------------------------

/// "Convoke. Covenant of Blood deals 4 damage to any target and you gain 4
/// life."
#[test]
fn covenant_of_blood_convokes_deals_four_and_gains_four() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[COVENANT_OF_BLOOD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            bf(&s, P0, &BEAR_CUB),
            bf(&s, P0, &SAVANNAH_LIONS),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &COVENANT_OF_BLOOD,
        vec![Target::Player(P1)],
        convoked,
    ));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
    assert!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped);
}

// ----- Cower in Fear ----------------------------------------------------------

/// "Creatures your opponents control get -1/-1 until end of turn."
#[test]
fn cower_in_fear_shrinks_only_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[COWER_IN_FEAR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &COWER_IN_FEAR, vec![]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (2, 1));
}

// ----- Crippling Blight -------------------------------------------------------

/// "Enchanted creature gets -1/-1 and can't block."
#[test]
fn crippling_blight_shrinks_and_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &CRIPPLING_BLIGHT, P1, &BEAR_CUB)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (1, 1));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = advance_until(&attack_with(&s, &[lions]), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: lions,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Cruel Edict ------------------------------------------------------------

/// "Target opponent sacrifices a creature of their choice."
#[test]
fn cruel_edict_makes_the_opponent_sacrifice_their_choice() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[CRUEL_EDICT])
        .mana(P0, ManaType::Black, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &CRUEL_EDICT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "target opponent"
    );
    let s = resolve_top(&cast_pool(&s, &CRUEL_EDICT, vec![Target::Player(P1)]));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = choose(&s, P1, vec![lions]);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Cruel Revival ----------------------------------------------------------

/// "Destroy target non-Zombie creature. It can't be regenerated. Return up
/// to one target Zombie card from your graveyard to your hand."
#[test]
fn cruel_revival_destroys_a_non_zombie_and_returns_a_zombie() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, CYCLOPEAN_MUMMY])
        .graveyard(P0, &[CEMETERY_REAPER, BEAR_CUB])
        .hand(P0, &[CRUEL_REVIVAL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mummy = bf(&s, P1, &CYCLOPEAN_MUMMY);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let reaper = s.find_in_graveyard(P0, &CEMETERY_REAPER).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let try_with =
        |targets: Vec<Target>| try_cast(&s, P0, &CRUEL_REVIVAL, targets, Payment::from_pool());
    assert!(
        try_with(vec![Target::Object(mummy), Target::Unchosen]).is_err(),
        "a Zombie"
    );
    assert!(
        try_with(vec![Target::Object(lions), Target::Object(bear)]).is_err(),
        "not a Zombie card"
    );
    let s = resolve_top(&try_with(vec![Target::Object(lions), Target::Object(reaper)]).unwrap());
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_in_hand(P0, &CEMETERY_REAPER).is_some());
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CRUEL_REVIVAL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(
        &s,
        &CRUEL_REVIVAL,
        vec![Target::Object(lions), Target::Unchosen],
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS), "no Zombie needed");
}

// ----- Cruel Sadist -----------------------------------------------------------

/// "{B}, {T}, Pay 1 life: Put a +1/+1 counter on this creature."
#[test]
fn cruel_sadist_pays_life_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUEL_SADIST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let sadist = bf(&s, P0, &CRUEL_SADIST);
    let index = ability_index(&s, sadist, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, sadist, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(pt(&s, sadist), (2, 2));
}

/// "{2}{B}, {T}, Remove X +1/+1 counters from this creature: It deals X
/// damage to target creature."
#[test]
fn cruel_sadist_removes_x_counters_for_x_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUEL_SADIST])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &CRUEL_SADIST, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let sadist = bf(&s, P0, &CRUEL_SADIST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, sadist, "deals X damage");
    let target = vec![Target::Object(bear)];
    assert!(
        activate_x(
            &s,
            P0,
            sadist,
            index,
            target.clone(),
            Payment::from_pool(),
            4
        )
        .is_err()
    );
    let s =
        resolve_top(&activate_x(&s, P0, sadist, index, target, Payment::from_pool(), 2).unwrap());
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(
        s.object(sadist)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Crypt Lurker -----------------------------------------------------------

/// "When this creature enters, you may sacrifice a creature or discard a
/// creature card. If you do, draw a card."
#[test]
fn crypt_lurker_may_discard_a_creature_card_to_draw() {
    let s = Scenario::new()
        .hand(P0, &[CRYPT_LURKER, BEAR_CUB, SWAMP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &CRYPT_LURKER, vec![])));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::SacrificeOrDiscard { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let lurker = bf(&s, P0, &CRYPT_LURKER);
    assert!(candidates.contains(&bear) && candidates.contains(&lurker));
    assert!(!candidates.contains(&swamp), "a creature card");
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Crypt Rats -------------------------------------------------------------

/// "{X}: This creature deals X damage to each creature and each player.
/// Spend only black mana on X."
#[test]
fn crypt_rats_deal_x_to_everything_for_black_mana_only() {
    let board = |mana: ManaType| {
        Scenario::new()
            .battlefield(P0, &[CRYPT_RATS])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, mana, 2)
            .build()
    };
    let s = board(ManaType::Red);
    let rats = bf(&s, P0, &CRYPT_RATS);
    assert!(activate_x(&s, P0, rats, 0, vec![], Payment::from_pool(), 2).is_err());
    let s = board(ManaType::Black);
    let rats = bf(&s, P0, &CRYPT_RATS);
    let s = resolve_top(&activate_x(&s, P0, rats, 0, vec![], Payment::from_pool(), 2).unwrap());
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P0, &CRYPT_RATS));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Cursed Land ------------------------------------------------------------

/// "At the beginning of the upkeep of enchanted land's controller, this
/// Aura deals 1 damage to that player."
#[test]
fn cursed_land_hurts_the_lands_controller_in_their_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SWAMP])
        .attached(P0, &CURSED_LAND, P1, &SWAMP)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Cyclopean Mummy --------------------------------------------------------

/// "When this creature dies, exile it."
#[test]
fn cyclopean_mummy_is_exiled_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CYCLOPEAN_MUMMY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mummy = bf(&s, P0, &CYCLOPEAN_MUMMY);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(mummy)]));
    assert!(in_graveyard(&s, P0, &CYCLOPEAN_MUMMY));
    let s = resolve_top(&s);
    exiled(&s, &CYCLOPEAN_MUMMY);
    assert!(!in_graveyard(&s, P0, &CYCLOPEAN_MUMMY));
}

// ----- Dakmor Lancer ----------------------------------------------------------

/// "When this creature enters, destroy target nonblack creature."
#[test]
fn dakmor_lancer_destroys_a_nonblack_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, CYCLOPEAN_MUMMY])
        .hand(P0, &[DAKMOR_LANCER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast_pool(&s, &DAKMOR_LANCER, vec![]));
    let mummy = bf(&s, P1, &CYCLOPEAN_MUMMY);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mummy)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "nonblack"
    );
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Dark Banishing ---------------------------------------------------------

/// "Destroy target nonblack creature. It can't be regenerated."
#[test]
fn dark_banishing_destroys_a_nonblack_creature_for_good() {
    let s = Scenario::new()
        .battlefield(P1, &[CARRION_WALL, SAVANNAH_LIONS])
        .hand(P0, &[DARK_BANISHING])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wall = bf(&s, P1, &CARRION_WALL);
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_BANISHING,
            vec![Target::Object(wall)],
            Payment::from_pool()
        )
        .is_err()
    );
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(&s, &DARK_BANISHING, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Dark Dabbling ----------------------------------------------------------

/// "Regenerate target creature. Draw a card. Spell mastery — If there are
/// two or more instant and/or sorcery cards in your graveyard, also
/// regenerate each other creature you control."
#[test]
fn dark_dabbling_regenerates_and_with_spell_mastery_regenerates_the_rest() {
    let board = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .battlefield(P1, &[CARRION_WALL])
            .graveyard(P0, graveyard)
            .hand(P0, &[DARK_DABBLING])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let dabble = |s: &GameState| {
        let bear = bf(s, P0, &BEAR_CUB);
        resolve_top(&cast_pool(s, &DARK_DABBLING, vec![Target::Object(bear)]))
    };
    let s = dabble(&board(&[LIGHTNING_BOLT]));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(shielded(&s, bear));
    assert!(!shielded(&s, bf(&s, P0, &SAVANNAH_LIONS)));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = dabble(&board(&[LIGHTNING_BOLT, COERCION]));
    assert!(shielded(&s, bf(&s, P0, &SAVANNAH_LIONS)));
    assert!(!shielded(&s, bf(&s, P1, &CARRION_WALL)), "you control");
}

// ----- Dark Favor -------------------------------------------------------------

/// "When this Aura enters, you lose 1 life. Enchanted creature gets
/// +3/+1."
#[test]
fn dark_favor_pumps_and_costs_a_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DARK_FAVOR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &DARK_FAVOR, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (5, 3));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Dark Petition ----------------------------------------------------------

/// "Search your library for a card, put that card into your hand, then
/// shuffle. Spell mastery — If there are two or more instant and/or sorcery
/// cards in your graveyard, add {B}{B}{B}."
#[test]
fn dark_petition_tutors_and_adds_bbb_with_spell_mastery() {
    let board = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[DARK_PETITION])
            .library(P0, &[SWAMP, BEAR_CUB])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = board(&[LIGHTNING_BOLT, SHOCK]);
    let s = resolve_top(&cast_pool(&s, &DARK_PETITION, vec![]));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);

    let s = board(&[LIGHTNING_BOLT, BEAR_CUB]);
    let s = resolve_top(&cast_pool(&s, &DARK_PETITION, vec![]));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 0, "no mastery");
}

// ----- Dark Prophecy ----------------------------------------------------------

/// "Whenever a creature you control dies, you draw a card and you lose 1
/// life."
#[test]
fn dark_prophecy_draws_and_drains_you_when_your_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_PROPHECY, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Dark Remedy ------------------------------------------------------------

/// "Target creature gets +1/+3 until end of turn."
#[test]
fn dark_remedy_gives_plus_one_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DARK_REMEDY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &DARK_REMEDY, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (3, 5));
}

// ----- Dark Ritual ------------------------------------------------------------

/// "Add {B}{B}{B}."
#[test]
fn dark_ritual_adds_three_black() {
    let s = Scenario::new()
        .hand(P0, &[DARK_RITUAL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &DARK_RITUAL, vec![]));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
}

// ----- Dark Tutelage ----------------------------------------------------------

/// "At the beginning of your upkeep, reveal the top card of your library and
/// put that card into your hand. You lose life equal to its mana value."
#[test]
fn dark_tutelage_puts_the_top_card_in_hand_for_its_mana_value() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DARK_TUTELAGE])
        .library(P0, &[SERRA_ANGEL, SWAMP])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 15, "Serra Angel's mana value is 5");
}

// ----- Darkest Hour -----------------------------------------------------------

/// "All creatures are black."
#[test]
fn darkest_hour_makes_every_creature_black() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKEST_HOUR])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let forest = bf(&s, P1, &FOREST);
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Black]);
    assert!(s.characteristics(forest).unwrap().colors.is_empty());
}

// ----- Deadbridge Shaman ------------------------------------------------------

/// "When this creature dies, target opponent discards a card."
#[test]
fn deadbridge_shaman_makes_an_opponent_discard_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADBRIDGE_SHAMAN])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shaman = bf(&s, P0, &DEADBRIDGE_SHAMAN);
    assert_eq!(pt(&s, shaman), (3, 1));
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(shaman)],
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

// ----- Death Pit Offering -----------------------------------------------------

/// "When this enchantment enters, sacrifice all creatures you control.
/// Creatures you control get +2/+2."
#[test]
fn death_pit_offering_sacrifices_your_creatures_then_pumps_new_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEATH_PIT_OFFERING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &DEATH_PIT_OFFERING, vec![]));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, angel), (4, 4), "only your creatures");

    let s = Scenario::new()
        .battlefield(P0, &[DEATH_PIT_OFFERING, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
}

// ----- Death Pits of Rath -----------------------------------------------------

/// "Whenever a creature is dealt damage, destroy it. It can't be
/// regenerated."
#[test]
fn death_pits_of_rath_destroys_damaged_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_PITS_OF_RATH])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &SHOCK, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

/// Death Pits of Rath's destruction can't be regenerated: the Ghoul's
/// shields save it from Shock's lethal damage, not from the Pits.
#[test]
fn death_pits_of_rath_prevents_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_PITS_OF_RATH, DEEPWOOD_GHOUL])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ghoul = bf(&s, P0, &DEEPWOOD_GHOUL);
    let index = ability_index(&s, ghoul, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ghoul, index, vec![], Payment::default()).unwrap());
    let s = resolve_top(&activate(&s, P0, ghoul, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 16);
    let s = resolve_top(&cast_pool(&s, &SHOCK, vec![Target::Object(ghoul)]));
    assert!(
        s.find_on_battlefield(P0, &DEEPWOOD_GHOUL).is_some(),
        "regenerated from lethal damage"
    );
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &DEEPWOOD_GHOUL));
}

// ----- Deathbloom Thallid -----------------------------------------------------

/// "When this creature dies, create a 1/1 green Saproling creature token."
#[test]
fn deathbloom_thallid_leaves_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBLOOM_THALLID])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let thallid = bf(&s, P0, &DEATHBLOOM_THALLID);
    assert_eq!(pt(&s, thallid), (3, 2));
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(thallid)],
    ));
    let s = resolve_top(&s);
    let token = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!(pt(&s, token), (1, 1));
}

// ----- Deathgaze Cockatrice ---------------------------------------------------

/// "Flying. Deathtouch."
#[test]
fn deathgaze_cockatrice_has_flying_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHGAZE_COCKATRICE])
        .build();
    let cockatrice = bf(&s, P0, &DEATHGAZE_COCKATRICE);
    assert!(s.has_keyword(cockatrice, Keyword::Flying));
    assert!(s.has_keyword(cockatrice, Keyword::Deathtouch));
    assert_eq!(pt(&s, cockatrice), (2, 2));
}

// ----- Deathgrip --------------------------------------------------------------

/// "{B}{B}: Counter target green spell."
#[test]
fn deathgrip_counters_a_green_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHGRIP, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, DARK_REMEDY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let grip = bf(&s, P0, &DEATHGRIP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, grip, "Counter target green spell");
    let s = cast(
        &s,
        P0,
        &DARK_REMEDY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let remedy = spell_at(&s, 0);
    assert!(
        activate(
            &s,
            P0,
            grip,
            index,
            vec![Target::Object(remedy)],
            Payment::from_pool()
        )
        .is_err(),
        "a black spell"
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            grip,
            index,
            vec![Target::Object(growth)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    assert!(in_graveyard(&s, P0, &GIANT_GROWTH));
    assert_eq!(pt(&s, bear), (3, 5), "only Dark Remedy's +1/+3");
}

// ----- Deathlace --------------------------------------------------------------

/// "Target spell or permanent becomes black."
#[test]
fn deathlace_makes_a_permanent_black() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DEATHLACE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &DEATHLACE, vec![Target::Object(bear)]));
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Black]);
}

/// Deathlace on a creature spell: the permanent it becomes stays black
/// (rule 400.7a).
#[test]
fn deathlace_on_a_spell_carries_to_the_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, DEATHLACE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_pool(&s, &DEATHLACE, vec![Target::Object(spell)]));
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Black]);
}

// ----- Deepwood Ghoul ---------------------------------------------------------

/// "Pay 2 life: Regenerate this creature."
#[test]
fn deepwood_ghoul_regenerates_for_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPWOOD_GHOUL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ghoul = bf(&s, P0, &DEEPWOOD_GHOUL);
    let index = ability_index(&s, ghoul, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ghoul, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(ghoul)]));
    assert!(s.find_on_battlefield(P0, &DEEPWOOD_GHOUL).is_some());
    assert!(s.object(ghoul).unwrap().tapped);
}

// ----- Demon of Catastrophes --------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Flying,
/// trample."
#[test]
fn demon_of_catastrophes_needs_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DEMON_OF_CATASTROPHES])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &DEMON_OF_CATASTROPHES, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMON_OF_CATASTROPHES,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let demon = bf(&s, P0, &DEMON_OF_CATASTROPHES);
    assert_eq!(pt(&s, demon), (6, 6));
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert!(s.has_keyword(demon, Keyword::Trample));
}

// ----- Demonic Embrace --------------------------------------------------------

/// "Enchanted creature gets +3/+1, has flying, and is a Demon in addition to
/// its other types. You may cast this card from your graveyard by paying 3
/// life and discarding a card in addition to paying its other costs."
#[test]
fn demonic_embrace_is_cast_from_the_graveyard_for_life_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[DEMONIC_EMBRACE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let aura = s.find_in_graveyard(P0, &DEMONIC_EMBRACE).unwrap();
    let target = vec![Target::Object(bear)];
    assert!(
        cast_from(&s, P0, aura, target.clone(), Payment::from_pool()).is_err(),
        "a card must be discarded"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = cast_from(
        &s,
        P0,
        aura,
        target,
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (5, 3));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let bear_card = s.characteristics_arc(bear).unwrap();
    assert!(bear_card.subtypes.iter().any(|t| t == "Demon"));
    assert!(bear_card.subtypes.iter().any(|t| t == "Bear"));
}

// ----- Demonic Hordes ---------------------------------------------------------

/// "{T}: Destroy target land."
#[test]
fn demonic_hordes_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMONIC_HORDES])
        .battlefield(P1, &[FOREST])
        .build();
    let hordes = bf(&s, P0, &DEMONIC_HORDES);
    let forest = bf(&s, P1, &FOREST);
    let index = ability_index(&s, hordes, "Destroy target land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hordes,
            index,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &FOREST));
}

/// "At the beginning of your upkeep, unless you pay {B}{B}{B}, tap this
/// creature and sacrifice a land of an opponent's choice."
#[test]
fn demonic_hordes_upkeep_costs_a_land_the_opponent_picks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEMONIC_HORDES, SWAMP, SWAMP, SWAMP, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = bf(&s, P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&swamps)));
    let hordes = bf(&paid, P0, &DEMONIC_HORDES);
    assert!(!paid.object(hordes).unwrap().tapped);
    assert!(paid.find_on_battlefield(P0, &FOREST).is_some());

    let declined = pay(&s, P0, None);
    assert!(matches!(
        declined.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let declined = choose(&declined, P1, vec![forest]);
    assert!(in_graveyard(&declined, P0, &FOREST));
    assert_eq!(declined.find_all_on_battlefield(P0, &SWAMP).len(), 3);
    let hordes = bf(&declined, P0, &DEMONIC_HORDES);
    assert!(declined.object(hordes).unwrap().tapped);
}

// ----- Despoiler of Souls -----------------------------------------------------

/// "This creature can't block. {B}{B}, Exile two other creature cards from
/// your graveyard: Return this card from your graveyard to the battlefield."
#[test]
fn despoiler_of_souls_returns_by_exiling_two_other_creature_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[DESPOILER_OF_SOULS, BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let despoiler = s.find_in_graveyard(P0, &DESPOILER_OF_SOULS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let index = ability_index(&s, despoiler, "Exile two other creature cards");
    let exile = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, despoiler, index, vec![], exile(vec![bear, swamp])).is_err(),
        "creature cards"
    );
    assert!(
        activate(
            &s,
            P0,
            despoiler,
            index,
            vec![],
            exile(vec![bear, despoiler])
        )
        .is_err(),
        "other cards"
    );
    let s =
        resolve_top(&activate(&s, P0, despoiler, index, vec![], exile(vec![bear, angel])).unwrap());
    let despoiler = bf(&s, P0, &DESPOILER_OF_SOULS);
    assert!(!s.object(despoiler).unwrap().tapped);
    assert_eq!(s.player(P0).graveyard.len(), 1, "the Swamp");
}

/// Despoiler of Souls can't block.
#[test]
fn despoiler_of_souls_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DESPOILER_OF_SOULS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let despoiler = bf(&s, P0, &DESPOILER_OF_SOULS);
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
                    blocker: despoiler,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Devouring Swarm --------------------------------------------------------

/// "Flying. Sacrifice a creature: This creature gets +1/+1 until end of
/// turn."
#[test]
fn devouring_swarm_grows_by_sacrificing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOURING_SWARM, BEAR_CUB])
        .build();
    let swarm = bf(&s, P0, &DEVOURING_SWARM);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(swarm, Keyword::Flying));
    let index = ability_index(&s, swarm, "Sacrifice a creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            swarm,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, swarm), (3, 2));
}

// ----- Diabolic Revelation ----------------------------------------------------

/// "Search your library for up to X cards, put those cards into your hand,
/// then shuffle."
#[test]
fn diabolic_revelation_finds_up_to_x_cards() {
    let s = Scenario::new()
        .hand(P0, &[DIABOLIC_REVELATION])
        .library(P0, &[SWAMP, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DIABOLIC_REVELATION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp, bear, angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no more than X"
    );
    let s = choose(&s, P0, vec![bear, angel]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Derelor: "Black spells you cast cost {B} more to cast."
#[test]
fn derelor_makes_black_spells_cost_b_more() {
    let board = |swamps: usize| {
        Scenario::new()
            .battlefield(P0, &[DERELOR])
            .battlefield(P0, &vec![SWAMP; swamps])
            .hand(P0, &[DURESS])
            .build()
    };
    let s = board(1);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let duress = s.find_in_hand(P0, &DURESS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            duress,
            vec![Target::Player(P1)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    let s = board(2);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let duress = s.find_in_hand(P0, &DURESS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            duress,
            vec![Target::Player(P1)],
            Payment::tap(&swamps)
        )
        .is_ok()
    );
}

/// Gloom: "White spells cost {3} more to cast. Activated abilities of white
/// enchantments cost {3} more to activate."
#[test]
fn gloom_taxes_white_spells_and_white_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[GLOOM])
        .battlefield(P0, &[PLAINS; 3])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        cast_from(&s, P0, lions, vec![], Payment::tap(&plains)).is_err(),
        "{{W}} + {{3}}"
    );
    let s = Scenario::new()
        .battlefield(P1, &[GLOOM])
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(cast_from(&s, P0, lions, vec![], Payment::tap(&plains)).is_ok());
    // The circle's {1} costs {4}.
    let s = Scenario::new()
        .battlefield(P1, &[GLOOM])
        .battlefield(P0, &[CIRCLE_OF_PROTECTION_RED])
        .battlefield(P0, &[PLAINS; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let circle = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    assert!(activate(&s, P0, circle, 0, vec![], Payment::tap(&plains)).is_err());
    let s = Scenario::new()
        .battlefield(P1, &[GLOOM])
        .battlefield(P0, &[CIRCLE_OF_PROTECTION_RED])
        .battlefield(P0, &[PLAINS; 4])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let circle = s
        .find_on_battlefield(P0, &CIRCLE_OF_PROTECTION_RED)
        .unwrap();
    assert!(activate(&s, P0, circle, 0, vec![], Payment::tap(&plains)).is_ok());
}

/// Xathrid Gorgon: "{2}{B}, {T}: Put a petrification counter on target
/// creature. It gains defender and becomes a colorless artifact in addition
/// to its other types. Its activated abilities can't be activated."
#[test]
fn xathrid_gorgon_petrifies_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[XATHRID_GORGON, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[LLANOWAR_ELVES, FOREST])
        .build();
    let gorgon = s.find_on_battlefield(P0, &XATHRID_GORGON).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gorgon,
            1,
            vec![Target::Object(elves)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    let c = s.characteristics(elves).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.colors.is_empty());
    assert!(s.has_keyword(elves, Keyword::Defender));
    assert_eq!(
        s.object(elves)
            .unwrap()
            .counters
            .get(&CounterKind::Named("petrification".into())),
        Some(&1)
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(activate(&s, P1, elves, 0, vec![], Payment::from_pool()).is_err());
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(activate(&s, P1, forest, 0, vec![], Payment::from_pool()).is_ok());
}

/// Murderous Betrayal: "{B}{B}, Pay half your life, rounded up: Destroy
/// target nonblack creature. It can't be regenerated."
#[test]
fn murderous_betrayal_costs_half_your_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MURDEROUS_BETRAYAL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .life(P0, 15)
        .build();
    let betrayal = s.find_on_battlefield(P0, &MURDEROUS_BETRAYAL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = activate(
        &s,
        P0,
        betrayal,
        0,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 7, "8 of 15 paid");
    assert!(
        resolve_top(&s)
            .find_on_battlefield(P1, &SAVANNAH_LIONS)
            .is_none()
    );
}

/// Demon of Death's Gate: "You may pay 6 life and sacrifice three black
/// creatures rather than pay this spell's mana cost."
#[test]
fn demon_of_deaths_gate_for_life_and_three_black_creatures() {
    let rats = CardDefinition::creature(OracleId::new("test-rat"), "Rat", "{B}", &[], 1, 1);
    let s = Scenario::new()
        .hand(P0, &[DEMON_OF_DEATHS_GATE])
        .permanent(P0, rats.clone())
        .permanent(P0, rats.clone())
        .permanent(P0, rats)
        .build();
    let rats: Vec<ObjectId> = s.battlefield.clone();
    let demon = s.find_in_hand(P0, &DEMON_OF_DEATHS_GATE).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: rats
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, demon, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 14);
    assert!(s.find_on_battlefield(P0, &DEMON_OF_DEATHS_GATE).is_some());
}

/// Hidden Horror: "When this creature enters, sacrifice it unless you
/// discard a creature card."
#[test]
fn hidden_horror_asks_for_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_HORROR, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HIDDEN_HORROR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SacrificeOrDiscard { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![cub], "the Forest can't pay"),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P0, &HIDDEN_HORROR).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Diabolic Tutor ---------------------------------------------------------

/// "Search your library for a card, put that card into your hand, then
/// shuffle."
#[test]
fn diabolic_tutor_finds_any_card() {
    let s = Scenario::new()
        .hand(P0, &[DIABOLIC_TUTOR])
        .library(P0, &[SWAMP, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &DIABOLIC_TUTOR, vec![]));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Disciple of Bolas ------------------------------------------------------

/// "When this creature enters, sacrifice another creature. You gain X life
/// and draw X cards, where X is that creature's power."
#[test]
fn disciple_of_bolas_cashes_in_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[DISCIPLE_OF_BOLAS])
        .battlefield(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &DISCIPLE_OF_BOLAS, vec![]));
    let s = resolve_top(&s);
    assert!(
        in_graveyard(&s, P0, &SERRA_ANGEL),
        "the only other creature"
    );
    assert!(s.find_on_battlefield(P0, &DISCIPLE_OF_BOLAS).is_some());
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// With no other creature, nothing is sacrificed: X is 0.
#[test]
fn disciple_of_bolas_alone_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DISCIPLE_OF_BOLAS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &DISCIPLE_OF_BOLAS, vec![])));
    assert!(s.find_on_battlefield(P0, &DISCIPLE_OF_BOLAS).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Disentomb --------------------------------------------------------------

/// "Return target creature card from your graveyard to your hand."
#[test]
fn disentomb_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[DISENTOMB])
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISENTOMB,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(&s, &DISENTOMB, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

// ----- Disfigure --------------------------------------------------------------

/// "Target creature gets -2/-2 until end of turn."
#[test]
fn disfigure_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[DISFIGURE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &DISFIGURE, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (2, 2));
}

// ----- Distress ---------------------------------------------------------------

/// "Target player reveals their hand. You choose a nonland card from it.
/// That player discards that card."
#[test]
fn distress_takes_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[DISTRESS])
        .hand(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &DISTRESS, vec![Target::Player(P1)]));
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
        "not a land"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

// ----- Doom Blade -------------------------------------------------------------

/// "Destroy target nonblack creature."
#[test]
fn doom_blade_destroys_a_nonblack_creature() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P1, &[SERRA_ANGEL, DUSK_IMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let imp = bf(&s, P1, &DUSK_IMP);
    assert!(
        try_cast(
            &s,
            P0,
            &DOOM_BLADE,
            vec![Target::Object(imp)],
            Payment::from_pool()
        )
        .is_err(),
        "black"
    );
    let s = resolve_top(&cast_pool(&s, &DOOM_BLADE, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Doomed Dissenter -------------------------------------------------------

/// "When this creature dies, create a 2/2 black Zombie creature token."
#[test]
fn doomed_dissenter_leaves_a_zombie() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[DOOMED_DISSENTER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let dissenter = bf(&s, P0, &DOOMED_DISSENTER);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(dissenter)],
    ));
    let s = resolve_top(&s);
    let zombie = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Zombie Token")
        .expect("a Zombie token");
    assert_eq!(pt(&s, zombie), (2, 2));
    assert_eq!(s.object(zombie).unwrap().controller, P0);
}

// ----- Doomed Necromancer -----------------------------------------------------

/// "{B}, {T}, Sacrifice this creature: Return target creature card from your
/// graveyard to the battlefield."
#[test]
fn doomed_necromancer_reanimates_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_NECROMANCER, SWAMP])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let necro = bf(&s, P0, &DOOMED_NECROMANCER);
    let swamp = bf(&s, P0, &SWAMP);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, necro, "Return target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            necro,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&[swamp]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &DOOMED_NECROMANCER));
}

// ----- Doomsday ---------------------------------------------------------------

/// "Search your library and graveyard for five cards and exile the rest.
/// Put the chosen cards on top of your library in any order. You lose half
/// your life, rounded up."
#[test]
fn doomsday_builds_a_five_card_library() {
    let s = Scenario::new()
        .hand(P0, &[DOOMSDAY])
        .library(
            P0,
            &[FOREST, ISLAND, PLAINS, SWAMP, BEAR_CUB, SAVANNAH_LIONS],
        )
        .graveyard(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .life(P0, 15)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &DOOMSDAY, vec![]));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![angel, bolt, swamp, bear, lions]);
    let order: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => {
            let mut c = cards.clone();
            c.sort_by_key(|id| oracle(&s, *id) != SERRA_ANGEL);
            c
        }
        other => panic!("expected the order, got {other:?}"),
    };
    let s = choose(&s, P0, order);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(oracle(&s, s.player(P0).library[0]), SERRA_ANGEL);
    assert_eq!(s.exile.len(), 3, "Forest, Island and Plains");
    assert_eq!(s.player(P0).graveyard.len(), 1, "only Doomsday");
    assert_eq!(s.player(P0).life, 7, "half of 15, rounded up");
}

// ----- Drain Life -------------------------------------------------------------

/// "Spend only black mana on X. Drain Life deals X damage to any target.
/// You gain life equal to the damage dealt, but not more life than the
/// player's life total before the damage was dealt, the planeswalker's
/// loyalty before the damage was dealt, or the creature's toughness."
#[test]
fn drain_life_gains_the_damage_up_to_what_the_target_had() {
    let drain = |scenario: Scenario, target: &dyn Fn(&GameState) -> Target| {
        let s = scenario
            .hand(P0, &[DRAIN_LIFE])
            .mana(P0, ManaType::Black, 7)
            .build();
        let t = target(&s);
        resolve_top(&cast_x(
            &s,
            P0,
            &DRAIN_LIFE,
            vec![t],
            5,
            Payment::from_pool(),
        ))
    };
    // A player at 20: all 5.
    let s = drain(Scenario::new(), &|_| Target::Player(P1));
    assert_eq!((s.player(P1).life, s.player(P0).life), (15, 25));
    // A player at 3: 3.
    let s = drain(Scenario::new().life(P1, 3), &|_| Target::Player(P1));
    assert_eq!((s.player(P1).life, s.player(P0).life), (-2, 23));
    // A 2/2: its toughness.
    let s = drain(Scenario::new().battlefield(P1, &[BEAR_CUB]), &|s| {
        Target::Object(bf(s, P1, &BEAR_CUB))
    });
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 22);
    // A planeswalker with 3 loyalty: 3.
    let s = drain(Scenario::new().permanent(P1, test_jace()), &|s| {
        Target::Object(s.battlefield[0])
    });
    assert!(s.battlefield.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

/// X is paid with black mana only.
#[test]
fn drain_life_spends_only_black_mana_on_x() {
    let s = Scenario::new()
        .hand(P0, &[DRAIN_LIFE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &DRAIN_LIFE).unwrap();
    let action = |x| {
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(Payment::from_pool())
            .build()
    };
    assert!(apply(&s, action(5), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, action(1)));
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
}

// ----- Dread Presence ---------------------------------------------------------

/// "Whenever a Swamp you control enters, choose one — • You draw a card and
/// you lose 1 life. • This creature deals 2 damage to any target and you
/// gain 2 life."
#[test]
fn dread_presence_draws_or_drains_for_each_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_PRESENCE])
        .hand(P0, &[SWAMP, FOREST])
        .unknown_library(P0, 2)
        .build();
    let forest = play_land(&s, P0, &FOREST);
    assert!(forest.pending.is_none() && forest.stack.is_empty());

    let s = play_land(&s, P0, &SWAMP);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let draw = resolve_top(&option(&s, P0, 0));
    assert_eq!(draw.player(P0).hand.len(), 2);
    assert_eq!(draw.player(P0).life, 19);

    let drain = option(&s, P0, 1);
    let drain = resolve_top(&choose_targets(&drain, P0, vec![Target::Player(P1)]));
    assert_eq!(drain.player(P1).life, 18);
    assert_eq!(drain.player(P0).life, 22);
}

// ----- Dread Warlock ----------------------------------------------------------

/// "This creature can't be blocked except by black creatures."
#[test]
fn dread_warlock_is_blocked_only_by_black_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_WARLOCK])
        .battlefield(P1, &[BEAR_CUB, DUSK_IMP])
        .build();
    let warlock = bf(&s, P0, &DREAD_WARLOCK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let imp = bf(&s, P1, &DUSK_IMP);
    let s = to_blockers(&attack_with(&s, &[warlock]));
    let declare = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: warlock,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(bear).is_err());
    assert!(declare(imp).is_ok());
}

// ----- Dread of Night ---------------------------------------------------------

/// "White creatures get -1/-1."
#[test]
fn dread_of_night_shrinks_white_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_OF_NIGHT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
}

// ----- Dregs of Sorrow --------------------------------------------------------

/// "Destroy X target nonblack creatures. Draw X cards."
#[test]
fn dregs_of_sorrow_destroys_x_and_draws_x() {
    let s = Scenario::new()
        .hand(P0, &[DREGS_OF_SORROW])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, DUSK_IMP])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 7)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let imp = bf(&s, P1, &DUSK_IMP);
    let card = s.find_in_hand(P0, &DREGS_OF_SORROW).unwrap();
    let action = |targets: Vec<ObjectId>| {
        GameAction::cast(P0, card)
            .targets(targets.into_iter().map(Target::Object).collect())
            .x(2)
            .payment(Payment::from_pool())
            .build()
    };
    assert!(
        apply(&s, action(vec![bear, imp]), &ApplyFlags::NONE).is_err(),
        "black"
    );
    assert!(
        apply(&s, action(vec![bear]), &ApplyFlags::NONE).is_err(),
        "exactly X"
    );
    let s = resolve_top(&act(&s, action(vec![bear, lions])));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_on_battlefield(P1, &DUSK_IMP).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Drifting Shade ---------------------------------------------------------

/// "Flying. {B}: This creature gets +1/+1 until end of turn."
#[test]
fn drifting_shade_flies_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[DRIFTING_SHADE, SWAMP])
        .build();
    let shade = bf(&s, P0, &DRIFTING_SHADE);
    let swamp = bf(&s, P0, &SWAMP);
    assert!(s.has_keyword(shade, Keyword::Flying));
    let index = ability_index(&s, shade, "+1/+1");
    let s = resolve_top(&activate(&s, P0, shade, index, vec![], Payment::tap(&[swamp])).unwrap());
    assert_eq!(pt(&s, shade), (2, 2));
}

// ----- Dross Crocodile, Dusk Imp ----------------------------------------------

/// Dross Crocodile, a vanilla 5/1; Dusk Imp, a 2/1 flier.
#[test]
fn dross_crocodile_and_dusk_imp() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_CROCODILE, DUSK_IMP])
        .build();
    let croc = bf(&s, P0, &DROSS_CROCODILE);
    let imp = bf(&s, P0, &DUSK_IMP);
    assert_eq!(pt(&s, croc), (5, 1));
    assert_eq!(pt(&s, imp), (2, 1));
    assert!(s.has_keyword(imp, Keyword::Flying));
    assert!(!s.has_keyword(croc, Keyword::Flying));
}

// ----- Dry Spell --------------------------------------------------------------

/// "Dry Spell deals 1 damage to each creature and each player."
#[test]
fn dry_spell_pings_everything() {
    let s = Scenario::new()
        .hand(P0, &[DRY_SPELL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &DRY_SPELL, vec![]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

// ----- Duty-Bound Dead --------------------------------------------------------

/// "Exalted"; "{3}{B}: Regenerate this creature."
#[test]
fn duty_bound_dead_exalts_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[DUTY_BOUND_DEAD, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[bear]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (3, 3));
}

#[test]
fn duty_bound_dead_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[DUTY_BOUND_DEAD, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let dead = bf(&s, P0, &DUTY_BOUND_DEAD);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let index = ability_index(&s, dead, "Regenerate");
    let s = resolve_top(&activate(&s, P0, dead, index, vec![], Payment::tap(&swamps)).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(dead)],
        Payment::tap(&[mountain]),
    ));
    let dead = bf(&s, P0, &DUTY_BOUND_DEAD);
    assert!(s.object(dead).unwrap().tapped, "regenerated");
}

// ----- Eastern Paladin --------------------------------------------------------

/// "{B}{B}, {T}: Destroy target green creature."
#[test]
fn eastern_paladin_destroys_a_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EASTERN_PALADIN, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let paladin = bf(&s, P0, &EASTERN_PALADIN);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let index = ability_index(&s, paladin, "Destroy");
    let go = |target| {
        activate(
            &s,
            P0,
            paladin,
            index,
            vec![Target::Object(target)],
            Payment::tap(&swamps),
        )
    };
    assert!(go(lions).is_err(), "white");
    let s = resolve_top(&go(bear).unwrap());
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.object(paladin).unwrap().tapped);
}

// ----- El-Hajjâj --------------------------------------------------------------

/// "Whenever this creature deals damage, you gain that much life."
#[test]
fn el_hajjaj_gains_the_damage_it_deals() {
    let s = Scenario::new().battlefield(P0, &[EL_HAJJAJ]).build();
    let hajjaj = bf(&s, P0, &EL_HAJJAJ);
    let s = hit_unblocked(&s, hajjaj);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Eliminate --------------------------------------------------------------

/// "Destroy target creature or planeswalker with mana value 3 or less."
#[test]
fn eliminate_destroys_a_cheap_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[ELIMINATE])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let jace = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Test Jace")
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ELIMINATE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast_pool(&s, &ELIMINATE, vec![Target::Object(jace)]));
    assert!(s.object(jace).is_none_or(|o| !o.is_on_battlefield()));
    assert_eq!(s.battlefield.len(), 1, "only the Angel");
}

// ----- Embodiment of Agonies --------------------------------------------------

/// "Flying, deathtouch. This creature enters with a +1/+1 counter on it for
/// each different mana cost among nonland cards in your graveyard."
#[test]
fn embodiment_of_agonies_counts_different_mana_costs() {
    let s = Scenario::new()
        .hand(P0, &[EMBODIMENT_OF_AGONIES])
        // {2}{B}, {1}{B}{B}, {1}{G} twice, and a land.
        .graveyard(P0, &[DUSK_IMP, DREAD_WARLOCK, BEAR_CUB, BEAR_CUB, FOREST])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &EMBODIMENT_OF_AGONIES, vec![]));
    let demon = bf(&s, P0, &EMBODIMENT_OF_AGONIES);
    assert_eq!(pt(&s, demon), (3, 3));
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert!(s.has_keyword(demon, Keyword::Deathtouch));
}

/// Answers a trigger's target choice when the engine asks for it.
fn trigger_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

// ----- Endless Obedience, Erebos's Titan --------------------------------------

/// Endless Obedience: "Convoke. Put target creature card from a graveyard
/// onto the battlefield under your control." Erebos's Titan: "Whenever a
/// creature card leaves an opponent's graveyard, you may discard a card. If
/// you do, return this card from your graveyard to your hand."
#[test]
fn endless_obedience_steals_a_creature_card_and_wakes_erebos_titan() {
    let s = Scenario::new()
        .hand(P0, &[ENDLESS_OBEDIENCE, FOREST])
        .battlefield(P0, &[DUSK_IMP, BEAR_CUB])
        .graveyard(P0, &[EREBOSS_TITAN])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let imp = bf(&s, P0, &DUSK_IMP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    // Convoke: the black Imp pays {B}, the Bear {1}.
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![imp, bear])],
        ..Payment::from_pool()
    };
    let s = cast(
        &s,
        P0,
        &ENDLESS_OBEDIENCE,
        vec![Target::Object(angel)],
        convoke,
    );
    assert!(s.object(imp).unwrap().tapped && s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // The Titan's trigger, from P0's graveyard.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_hand(P0, &EREBOSS_TITAN).is_some());
    assert!(in_graveyard(&yes, P0, &FOREST));
    let no = choose(&s, P0, vec![]);
    assert!(in_graveyard(&no, P0, &EREBOSS_TITAN));
    assert!(no.find_in_hand(P0, &FOREST).is_some());
}

/// A creature card leaving your own graveyard doesn't wake the Titan.
#[test]
fn erebos_titan_ignores_your_own_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ENDLESS_OBEDIENCE, FOREST])
        .graveyard(P0, &[EREBOSS_TITAN, BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(
        &s,
        &ENDLESS_OBEDIENCE,
        vec![Target::Object(bear)],
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// "As long as your opponents control no creatures, this creature has
/// indestructible."
#[test]
fn erebos_titan_is_indestructible_while_opponents_have_no_creatures() {
    let alone = Scenario::new().battlefield(P0, &[EREBOSS_TITAN]).build();
    assert!(alone.has_keyword(bf(&alone, P0, &EREBOSS_TITAN), Keyword::Indestructible));
    let s = Scenario::new()
        .battlefield(P0, &[EREBOSS_TITAN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &EREBOSS_TITAN), Keyword::Indestructible));
}

// ----- Enfeeblement -----------------------------------------------------------

/// "Enchanted creature gets -2/-2."
#[test]
fn enfeeblement_shrinks_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[ENFEEBLEMENT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &ENFEEBLEMENT, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (2, 2));
}

// ----- Engineered Plague ------------------------------------------------------

/// "As this enchantment enters, choose a creature type. All creatures of the
/// chosen type get -1/-1."
#[test]
fn engineered_plague_shrinks_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[ENGINEERED_PLAGUE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, DUSK_IMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &ENGINEERED_PLAGUE, vec![]));
    let s = name(&s, P0, "Bear");
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P1, &DUSK_IMP)), (2, 1));
}

// ----- Epicure of Blood, Essence Drain ----------------------------------------

/// Essence Drain: "deals 3 damage to any target and you gain 3 life."
/// Epicure of Blood: "Whenever you gain life, each opponent loses 1 life."
#[test]
fn essence_drain_feeds_epicure_of_blood() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_DRAIN])
        .battlefield(P0, &[EPICURE_OF_BLOOD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &ESSENCE_DRAIN, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert_eq!(s.stack.len(), 1, "Epicure's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Essence Drain on a creature.
#[test]
fn essence_drain_kills_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_DRAIN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ESSENCE_DRAIN, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 23);
}

// ----- Erg Raiders ------------------------------------------------------------

/// "At the beginning of your end step, if this creature didn't attack this
/// turn, it deals 2 damage to you unless it came under your control this
/// turn."
#[test]
fn erg_raiders_hurts_you_when_it_stays_home() {
    let s = Scenario::new().battlefield(P0, &[ERG_RAIDERS]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn erg_raiders_is_quiet_after_attacking() {
    let s = Scenario::new().battlefield(P0, &[ERG_RAIDERS]).build();
    let raiders = bf(&s, P0, &ERG_RAIDERS);
    let s = attack_with(&s, &[raiders]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

#[test]
fn erg_raiders_is_quiet_the_turn_it_arrives() {
    let s = Scenario::new()
        .hand(P0, &[ERG_RAIDERS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &ERG_RAIDERS, vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.player(P0).life, 20);
}

// ----- Eternal Thirst ---------------------------------------------------------

/// "Enchanted creature has lifelink and 'Whenever a creature an opponent
/// controls dies, put a +1/+1 counter on this creature.'"
#[test]
fn eternal_thirst_grows_on_opposing_deaths() {
    let s = Scenario::new()
        .hand(P0, &[ETERNAL_THIRST, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETERNAL_THIRST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (3, 3));
}

// ----- Evil Eye of Orms-by-Gore -----------------------------------------------

/// "Non-Eye creatures you control can't attack. This creature can't be
/// blocked except by Walls."
#[test]
fn evil_eye_attacks_alone_and_only_walls_block_it() {
    let s = Scenario::new()
        .battlefield(P0, &[EVIL_EYE_OF_ORMS_BY_GORE, BEAR_CUB])
        .battlefield(P1, &[WALL_OF_FROST, SAVANNAH_LIONS])
        .build();
    let eye = bf(&s, P0, &EVIL_EYE_OF_ORMS_BY_GORE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let at_attackers = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declare = |attackers: Vec<ObjectId>| {
        apply(
            &at_attackers,
            GameAction::declare_attackers(
                P0,
                attackers
                    .into_iter()
                    .map(|attacker| AttackDeclaration {
                        attacker,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(vec![bear]).is_err(), "not an Eye");
    let s = advance_until(&declare(vec![eye]).unwrap(), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: eye,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(lions).is_err());
    assert!(block_with(wall).is_ok());
}

// ----- Evil Presence ----------------------------------------------------------

/// "Enchanted land is a Swamp."
#[test]
fn evil_presence_makes_a_land_a_swamp() {
    let s = Scenario::new()
        .hand(P0, &[EVIL_PRESENCE])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast_pool(&s, &EVIL_PRESENCE, vec![Target::Object(forest)]));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Swamp"));
    assert!(!c.has_subtype("Forest"));
}

// ----- Execute ----------------------------------------------------------------

/// "Destroy target white creature. It can't be regenerated. Draw a card."
#[test]
fn execute_destroys_a_white_creature_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[EXECUTE])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .unknown_library(P0, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &EXECUTE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "green"
    );
    let s = resolve_top(&cast_pool(&s, &EXECUTE, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Eyeblight Assassin, Eyeblight Massacre ---------------------------------

/// "When this creature enters, target creature an opponent controls gets
/// -1/-1 until end of turn."
#[test]
fn eyeblight_assassin_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[EYEBLIGHT_ASSASSIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(&s, &EYEBLIGHT_ASSASSIN, vec![]));
    let s = trigger_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

/// "Non-Elf creatures get -2/-2 until end of turn."
#[test]
fn eyeblight_massacre_spares_elves() {
    let s = Scenario::new()
        .hand(P0, &[EYEBLIGHT_MASSACRE])
        .battlefield(P0, &[EYEBLIGHT_ASSASSIN])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &EYEBLIGHT_MASSACRE, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &EYEBLIGHT_ASSASSIN)), (2, 2));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (2, 2));
}

// ----- Fallen Angel -----------------------------------------------------------

/// "Flying. Sacrifice a creature: This creature gets +2/+1 until end of turn."
#[test]
fn fallen_angel_eats_a_creature_for_two_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FALLEN_ANGEL, BEAR_CUB])
        .build();
    let angel = bf(&s, P0, &FALLEN_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(angel, Keyword::Flying));
    let index = ability_index(&s, angel, "Sacrifice a creature");
    let s = activate(
        &s,
        P0,
        angel,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, angel), (5, 4));
}

// ----- Fatal Blow, Fathom Fleet Cutthroat -------------------------------------

/// "Destroy target creature that was dealt damage this turn. It can't be
/// regenerated."
#[test]
fn fatal_blow_finishes_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_BLOW, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]));
    assert!(
        try_cast(
            &s,
            P0,
            &FATAL_BLOW,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not damaged"
    );
    let s = resolve_top(&cast_pool(&s, &FATAL_BLOW, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

/// "When this creature enters, destroy target creature an opponent controls
/// that was dealt damage this turn."
#[test]
fn fathom_fleet_cutthroat_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[FATHOM_FLEET_CUTTHROAT, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]));
    let s = resolve_top(&cast_pool(&s, &FATHOM_FLEET_CUTTHROAT, vec![]));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not damaged"
    );
    let s = trigger_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Fear, Feast of the Unicorn, Enfeeblement --------------------------------

/// Fear: "Enchanted creature has fear."
#[test]
fn fear_grants_fear() {
    let s = Scenario::new()
        .hand(P0, &[FEAR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &FEAR, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Fear));
}

/// Feast of the Unicorn: "Enchanted creature gets +4/+0."
#[test]
fn feast_of_the_unicorn_adds_four_power() {
    let s = Scenario::new()
        .hand(P0, &[FEAST_OF_THE_UNICORN])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(
        &s,
        &FEAST_OF_THE_UNICORN,
        vec![Target::Object(bear)],
    ));
    assert_eq!(pt(&s, bear), (6, 2));
}

// ----- Feast on the Fallen ----------------------------------------------------

/// "At the beginning of each upkeep, if an opponent lost life last turn, put
/// a +1/+1 counter on target creature you control."
#[test]
fn feast_on_the_fallen_feeds_after_an_opponent_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAST_ON_THE_FALLEN, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || !s.stack.is_empty()
                || (s.turn.active_player == P1 && s.turn.step == Step::Draw)
        })
    };
    // Nobody lost life on turn 1: no trigger in P1's upkeep.
    let quiet = at_upkeep(&s);
    assert!(quiet.stack.is_empty() && quiet.pending.is_none());

    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let s = at_upkeep(&s);
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = trigger_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (3, 3));
}

// ----- Fell Specter -----------------------------------------------------------

/// "When this creature enters, target opponent discards a card. Whenever an
/// opponent discards a card, that player loses 2 life."
#[test]
fn fell_specter_makes_the_discard_hurt() {
    let s = Scenario::new()
        .hand(P0, &[FELL_SPECTER])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &FELL_SPECTER, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &FELL_SPECTER), Keyword::Flying));
    let s = trigger_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &FOREST));
    assert_eq!(s.stack.len(), 1, "the discard trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Feral Abomination, Feral Shadow ----------------------------------------

/// Feral Abomination, a 5/5 with deathtouch; Feral Shadow, a 2/1 flier.
#[test]
fn feral_abomination_and_feral_shadow() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_ABOMINATION, FERAL_SHADOW])
        .build();
    let abomination = bf(&s, P0, &FERAL_ABOMINATION);
    let shadow = bf(&s, P0, &FERAL_SHADOW);
    assert_eq!(pt(&s, abomination), (5, 5));
    assert!(s.has_keyword(abomination, Keyword::Deathtouch));
    assert_eq!(pt(&s, shadow), (2, 1));
    assert!(s.has_keyword(shadow, Keyword::Flying));
}

// ----- Festergloom ------------------------------------------------------------

/// "Nonblack creatures get -1/-1 until end of turn."
#[test]
fn festergloom_shrinks_nonblack_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FESTERGLOOM])
        .battlefield(P0, &[DUSK_IMP])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &FESTERGLOOM, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &DUSK_IMP)), (2, 1));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
}

// ----- Festering Goblin, Festering Newt ---------------------------------------

/// "When this creature dies, target creature gets -1/-1 until end of turn."
#[test]
fn festering_goblin_shrinks_a_creature_as_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FESTERING_GOBLIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = bf(&s, P0, &FESTERING_GOBLIN);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(goblin)],
    ));
    let s = trigger_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

/// "When this creature dies, target creature an opponent controls gets
/// -1/-1 until end of turn. That creature gets -4/-4 instead if you control
/// a creature named Bogbrew Witch."
#[test]
fn festering_newt_hits_harder_with_bogbrew_witch() {
    let newt_dies = |scenario: Scenario| {
        let s = scenario
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[FESTERING_NEWT])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 1)
            .build();
        let newt = bf(&s, P0, &FESTERING_NEWT);
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(newt)]));
        let s = trigger_targets(&s, P0, vec![Target::Object(angel)]);
        (resolve_top(&s), angel)
    };
    let (s, angel) = newt_dies(Scenario::new());
    assert_eq!(pt(&s, angel), (3, 3));
    let witch = CardDefinition::creature(
        OracleId::new("test-bogbrew-witch"),
        "Bogbrew Witch",
        "{3}{B}",
        &["Human", "Wizard"],
        1,
        3,
    );
    let (s, _) = newt_dies(Scenario::new().permanent(P0, witch));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Fetid Imp, Frozen Shade -------------------------------------------------

/// Fetid Imp: "Flying. {B}: This creature gains deathtouch until end of turn."
#[test]
fn fetid_imp_gains_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[FETID_IMP, SWAMP]).build();
    let imp = bf(&s, P0, &FETID_IMP);
    let swamp = bf(&s, P0, &SWAMP);
    assert!(s.has_keyword(imp, Keyword::Flying));
    assert!(!s.has_keyword(imp, Keyword::Deathtouch));
    let index = ability_index(&s, imp, "deathtouch");
    let s = resolve_top(&activate(&s, P0, imp, index, vec![], Payment::tap(&[swamp])).unwrap());
    assert!(s.has_keyword(imp, Keyword::Deathtouch));
}

/// Frozen Shade: "{B}: This creature gets +1/+1 until end of turn."
#[test]
fn frozen_shade_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FROZEN_SHADE, SWAMP, SWAMP])
        .build();
    let shade = bf(&s, P0, &FROZEN_SHADE);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let index = ability_index(&s, shade, "+1/+1");
    let s =
        resolve_top(&activate(&s, P0, shade, index, vec![], Payment::tap(&swamps[..1])).unwrap());
    let s =
        resolve_top(&activate(&s, P0, shade, index, vec![], Payment::tap(&swamps[1..])).unwrap());
    assert_eq!(pt(&s, shade), (2, 3));
}

// ----- Final Punishment -------------------------------------------------------

/// "Target player loses life equal to the damage already dealt to that
/// player this turn."
#[test]
fn final_punishment_repeats_the_damage_dealt_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, FINAL_PUNISHMENT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let hit = resolve_top(&cast_pool(&s, &FINAL_PUNISHMENT, vec![Target::Player(P1)]));
    assert_eq!(hit.player(P1).life, 14);
    let unhurt = resolve_top(&cast_pool(&s, &FINAL_PUNISHMENT, vec![Target::Player(P0)]));
    assert_eq!(unhurt.player(P0).life, 20);
}

// ----- Finishing Blow, Flesh to Dust, Grasp of Darkness ------------------------

/// Finishing Blow: "Destroy target creature or planeswalker."
#[test]
fn finishing_blow_destroys_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[FINISHING_BLOW])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Black, 5)
        .build();
    let jace = s.battlefield[0];
    let s = resolve_top(&cast_pool(&s, &FINISHING_BLOW, vec![Target::Object(jace)]));
    assert!(s.battlefield.is_empty());
}

/// Flesh to Dust: "Destroy target creature. It can't be regenerated."
#[test]
fn flesh_to_dust_destroys_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FLESH_TO_DUST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &FLESH_TO_DUST, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

/// Grasp of Darkness: "Target creature gets -4/-4 until end of turn."
#[test]
fn grasp_of_darkness_kills_a_four_four() {
    let s = Scenario::new()
        .hand(P0, &[GRASP_OF_DARKNESS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &GRASP_OF_DARKNESS,
        vec![Target::Object(angel)],
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Fleshbag Marauder ------------------------------------------------------

/// "When this creature enters, each player sacrifices a creature of their
/// choice."
#[test]
fn fleshbag_marauder_makes_each_player_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[FLESHBAG_MARAUDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &FLESHBAG_MARAUDER, vec![]));
    let s = resolve_top(&s);
    // P0 chooses between the Bear and the Marauder; P1 has only the Lions.
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(s.find_on_battlefield(P0, &FLESHBAG_MARAUDER).is_some());
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Forbidden Crypt --------------------------------------------------------

/// "If you would draw a card, return a card from your graveyard to your
/// hand instead. If you can't, you lose the game. If a card would be put
/// into your graveyard from anywhere, exile that card instead."
#[test]
fn forbidden_crypt_draws_from_the_graveyard_and_exiles_the_rest() {
    let s = Scenario::new()
        .battlefield(P0, &[FORBIDDEN_CRYPT])
        .hand(P0, &[AMBITIONS_COST])
        .graveyard(P0, &[BEAR_CUB, FOREST, SAVANNAH_LIONS])
        .library(P0, &[ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let picks = [
        s.find_in_graveyard(P0, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P0, &FOREST).unwrap(),
        s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap(),
    ];
    let mut s = resolve_top(&cast_pool(&s, &AMBITIONS_COST, vec![]));
    for pick in picks {
        if s.pending.is_some() {
            s = choose(&s, P0, vec![pick]);
        }
    }
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "nothing drawn");
    assert!(s.player(P0).graveyard.is_empty());
    assert!(
        s.exile.iter().any(|id| oracle(&s, *id) == AMBITIONS_COST),
        "the spell was exiled instead"
    );
    assert!(s.player(P0).in_game());
}

/// With an empty graveyard, a draw loses the game.
#[test]
fn forbidden_crypt_loses_with_an_empty_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FORBIDDEN_CRYPT])
        .hand(P0, &[AMBITIONS_COST])
        .library(P0, &[ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &AMBITIONS_COST, vec![]));
    assert!(!s.player(P0).in_game());
}

// ----- Foul Imp ---------------------------------------------------------------

/// "Flying. When this creature enters, you lose 2 life."
#[test]
fn foul_imp_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[FOUL_IMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &FOUL_IMP, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &FOUL_IMP), Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Fraying Omnipotence ----------------------------------------------------

/// "Each player loses half their life, then discards half the cards in
/// their hand, then sacrifices half the creatures they control of their
/// choice. Round up each time." Each part is every player's at once
/// (rule 101.4): P0's creature waits for P1's choice.
#[test]
fn fraying_omnipotence_halves_everything_rounding_up() {
    let s = Scenario::new()
        .hand(P0, &[FRAYING_OMNIPOTENCE])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[FOREST, ISLAND, PLAINS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, DUSK_IMP])
        .life(P1, 15)
        .mana(P0, ManaType::Black, 5)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let imp = bf(&s, P1, &DUSK_IMP);
    let s = resolve_top(&cast_pool(&s, &FRAYING_OMNIPOTENCE, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (10, 7));
    let s = choose(&s, P1, vec![forest, island]);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "sacrificed together with P1's"
    );
    let s = choose(&s, P1, vec![lions, imp]);
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS) && in_graveyard(&s, P1, &DUSK_IMP));
    assert!(in_graveyard(&s, P0, &BEAR_CUB), "half of one, rounded up");
}

// ----- Fugue ------------------------------------------------------------------

/// "Target player discards three cards."
#[test]
fn fugue_discards_three() {
    let s = Scenario::new()
        .hand(P0, &[FUGUE])
        .hand(P1, &[FOREST, ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let keep = s.find_in_hand(P1, &SWAMP).unwrap();
    let toss: Vec<ObjectId> = s
        .player(P1)
        .hand
        .iter()
        .copied()
        .filter(|id| *id != keep)
        .collect();
    let s = resolve_top(&cast_pool(&s, &FUGUE, vec![Target::Player(P1)]));
    let s = choose(&s, P1, toss);
    assert_eq!(s.player(P1).hand, vec![keep]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

// ----- Funeral March ----------------------------------------------------------

/// "When enchanted creature leaves the battlefield, its controller
/// sacrifices a creature of their choice."
#[test]
fn funeral_march_makes_the_controller_sacrifice_another() {
    let s = Scenario::new()
        .hand(P0, &[FUNERAL_MARCH, LIGHTNING_BOLT])
        .battlefield(P0, &[DUSK_IMP])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &FUNERAL_MARCH, vec![Target::Object(bear)]));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_on_battlefield(P0, &DUSK_IMP).is_some());
}

// ----- Giant Cockroach, Giant Scorpion, Gluttonous Zombie ---------------------

/// Giant Cockroach, a vanilla 4/2; Giant Scorpion, a 1/3 with deathtouch;
/// Gluttonous Zombie, a 3/3 with fear.
#[test]
fn giant_cockroach_giant_scorpion_and_gluttonous_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_COCKROACH, GIANT_SCORPION, GLUTTONOUS_ZOMBIE])
        .build();
    let roach = bf(&s, P0, &GIANT_COCKROACH);
    let scorpion = bf(&s, P0, &GIANT_SCORPION);
    let zombie = bf(&s, P0, &GLUTTONOUS_ZOMBIE);
    assert_eq!(pt(&s, roach), (4, 2));
    assert_eq!(pt(&s, scorpion), (1, 3));
    assert!(s.has_keyword(scorpion, Keyword::Deathtouch));
    assert_eq!(pt(&s, zombie), (3, 3));
    assert!(s.has_keyword(zombie, Keyword::Fear));
}

// ----- Gilt-Leaf Winnower -----------------------------------------------------

/// "Menace. When this creature enters, you may destroy target non-Elf
/// creature whose power and toughness aren't equal."
#[test]
fn gilt_leaf_winnower_destroys_a_lopsided_non_elf() {
    let s = Scenario::new()
        .hand(P0, &[GILT_LEAF_WINNOWER])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, GILT_LEAF_WINNOWER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let elf = bf(&s, P1, &GILT_LEAF_WINNOWER);
    let s = resolve_top(&cast_pool(&s, &GILT_LEAF_WINNOWER, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &GILT_LEAF_WINNOWER), Keyword::Menace));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let target = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(bear).is_err(), "2/2");
    assert!(target(elf).is_err(), "an Elf");
    let s = resolve_top(&target(lions).unwrap());
    let yes = option(&s, P0, 1);
    assert!(in_graveyard(&yes, P1, &SAVANNAH_LIONS));
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

// ----- Gloom Sower ------------------------------------------------------------

/// "Whenever this creature becomes blocked by a creature, that creature's
/// controller loses 2 life and you gain 2 life."
#[test]
fn gloom_sower_drains_for_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[GLOOM_SOWER])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let sower = bf(&s, P0, &GLOOM_SOWER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = to_blockers(&attack_with(&s, &[sower]));
    let s = blocks(&s, &[(bear, sower), (lions, sower)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}

// ----- Gnarlroot Trapper ------------------------------------------------------

/// "{T}, Pay 1 life: Add {G}. Spend this mana only to cast an Elf creature
/// spell."
#[test]
fn gnarlroot_trapper_mana_casts_only_elf_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GNARLROOT_TRAPPER])
        .hand(P0, &[BEAR_CUB, EYEBLIGHT_ASSASSIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let trapper = bf(&s, P0, &GNARLROOT_TRAPPER);
    let s = activate(&s, P0, trapper, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not an Elf"
    );
    let s = resolve_top(&cast_pool(&s, &EYEBLIGHT_ASSASSIN, vec![]));
    assert!(s.find_on_battlefield(P0, &EYEBLIGHT_ASSASSIN).is_some());
}

/// "{T}: Target attacking Elf you control gains deathtouch until end of
/// turn."
#[test]
fn gnarlroot_trapper_gives_an_attacking_elf_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[GNARLROOT_TRAPPER, EYEBLIGHT_ASSASSIN, FETID_IMP])
        .build();
    let trapper = bf(&s, P0, &GNARLROOT_TRAPPER);
    let elf = bf(&s, P0, &EYEBLIGHT_ASSASSIN);
    let imp = bf(&s, P0, &FETID_IMP);
    let index = ability_index(&s, trapper, "attacking Elf");
    assert!(
        activate(
            &s,
            P0,
            trapper,
            index,
            vec![Target::Object(elf)],
            Payment::default()
        )
        .is_err(),
        "not attacking"
    );
    let s = attack_with(&s, &[elf, imp]);
    let go = |t| {
        activate(
            &s,
            P0,
            trapper,
            index,
            vec![Target::Object(t)],
            Payment::default(),
        )
    };
    assert!(go(imp).is_err(), "not an Elf");
    let s = resolve_top(&go(elf).unwrap());
    assert!(s.has_keyword(elf, Keyword::Deathtouch));
}

// ----- Gnawing Zombie ---------------------------------------------------------

/// "{1}{B}, Sacrifice a creature: Target player loses 1 life and you gain 1
/// life."
#[test]
fn gnawing_zombie_drains_one_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GNAWING_ZOMBIE, BEAR_CUB, SWAMP, SWAMP])
        .build();
    let zombie = bf(&s, P0, &GNAWING_ZOMBIE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let index = ability_index(&s, zombie, "Target player loses 1 life");
    let s = activate(
        &s,
        P0,
        zombie,
        index,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::tap(&swamps)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

// ----- Goremand ---------------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Flying,
/// trample. When this creature enters, each opponent sacrifices a
/// creature."
#[test]
fn goremand_trades_a_creature_for_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[GOREMAND])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(&s, P0, &GOREMAND, vec![], Payment::from_pool()).is_err(),
        "the sacrifice is required"
    );
    let s = cast(
        &s,
        P0,
        &GOREMAND,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    let demon = bf(&s, P0, &GOREMAND);
    assert!(s.has_keyword(demon, Keyword::Flying) && s.has_keyword(demon, Keyword::Trample));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Gorging Vulture --------------------------------------------------------

/// "When this creature enters, mill four cards. You gain 1 life for each
/// creature card milled this way."
#[test]
fn gorging_vulture_gains_for_milled_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GORGING_VULTURE])
        .graveyard(P0, &[SERRA_ANGEL])
        .library(P0, &[BEAR_CUB, FOREST, SAVANNAH_LIONS, ISLAND, DUSK_IMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &GORGING_VULTURE, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &GORGING_VULTURE), Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 22, "Bear and Lions, not the Angel");
}

// ----- Grasping Scoundrel -----------------------------------------------------

/// "This creature gets +1/+0 as long as it's attacking."
#[test]
fn grasping_scoundrel_hits_harder_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRASPING_SCOUNDREL])
        .build();
    let pirate = bf(&s, P0, &GRASPING_SCOUNDREL);
    assert_eq!(pt(&s, pirate), (1, 1));
    let s = attack_with(&s, &[pirate]);
    assert_eq!(pt(&s, pirate), (2, 1));
}

// ----- Grave Pact -------------------------------------------------------------

/// "Whenever a creature you control dies, each other player sacrifices a
/// creature of their choice."
#[test]
fn grave_pact_makes_opponents_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRAVE_PACT, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

// ----- Grave Titan ------------------------------------------------------------

fn zombies(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Zombie Token")
        .count()
}

/// "Deathtouch. Whenever this creature enters or attacks, create two 2/2
/// black Zombie creature tokens."
#[test]
fn grave_titan_makes_zombies_entering_and_attacking() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_TITAN])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &GRAVE_TITAN, vec![])));
    assert_eq!(zombies(&s), 2);
    assert!(s.has_keyword(bf(&s, P0, &GRAVE_TITAN), Keyword::Deathtouch));

    let s = Scenario::new().battlefield(P0, &[GRAVE_TITAN]).build();
    let titan = bf(&s, P0, &GRAVE_TITAN);
    let s = attack_with(&s, &[titan]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(zombies(&s), 2);
}

// ----- Graveblade Marauder ----------------------------------------------------

/// "Deathtouch. Whenever this creature deals combat damage to a player, that
/// player loses life equal to the number of creature cards in your
/// graveyard."
#[test]
fn graveblade_marauder_drains_by_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEBLADE_MARAUDER])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let marauder = bf(&s, P0, &GRAVEBLADE_MARAUDER);
    assert!(s.has_keyword(marauder, Keyword::Deathtouch));
    let s = hit_unblocked(&s, marauder);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "1 combat damage, then 2 life");
}

// ----- Graveborn Muse ---------------------------------------------------------

/// "At the beginning of your upkeep, you draw X cards and lose X life, where
/// X is the number of Zombies you control."
#[test]
fn graveborn_muse_draws_and_loses_per_zombie() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GRAVEBORN_MUSE, GRAVEDIGGER, BEAR_CUB])
        .battlefield(P1, &[GRAVEDIGGER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "the Muse and the Gravedigger");
    assert_eq!(s.player(P0).life, 18);
}

// ----- Gravedigger ------------------------------------------------------------

/// "When this creature enters, you may return target creature card from
/// your graveyard to your hand."
#[test]
fn gravedigger_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEDIGGER])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_pool(&s, &GRAVEDIGGER, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let no = option(&s, P0, 0);
    assert!(in_graveyard(&no, P0, &SERRA_ANGEL));
}

// ----- Gravewaker -------------------------------------------------------------

/// "Flying. {5}{B}{B}: Return target creature card from your graveyard to
/// the battlefield tapped."
#[test]
fn gravewaker_reanimates_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEWAKER])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 7)
        .build();
    let waker = bf(&s, P0, &GRAVEWAKER);
    assert!(s.has_keyword(waker, Keyword::Flying));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, waker, "Return target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            waker,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.object(angel).unwrap().tapped);
}

// ----- Graveyard Marshal ------------------------------------------------------

/// "{2}{B}, Exile a creature card from your graveyard: Create a tapped 2/2
/// black Zombie creature token."
#[test]
fn graveyard_marshal_exiles_a_creature_card_for_a_tapped_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVEYARD_MARSHAL])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let marshal = bf(&s, P0, &GRAVEYARD_MARSHAL);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let index = ability_index(&s, marshal, "Exile a creature card");
    let exile = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, marshal, index, vec![], exile(forest)).is_err(),
        "a creature card"
    );
    let s = resolve_top(&activate(&s, P0, marshal, index, vec![], exile(bear)).unwrap());
    assert_eq!(s.exile.len(), 1);
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.object(zombie).unwrap().tapped);
    assert_eq!(pt(&s, zombie), (2, 2));
}

// ----- Greed ------------------------------------------------------------------

/// "{B}, Pay 2 life: Draw a card."
#[test]
fn greed_pays_life_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GREED])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let greed = bf(&s, P0, &GREED);
    let index = ability_index(&s, greed, "Draw a card");
    let s = resolve_top(&activate(&s, P0, greed, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Grim Return ------------------------------------------------------------

/// "Choose target creature card in a graveyard that was put there from the
/// battlefield this turn. Put that card onto the battlefield under your
/// control."
#[test]
fn grim_return_steals_a_creature_that_died_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIM_RETURN])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRIM_RETURN,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "the Lions weren't put there this turn"
    );
    let s = resolve_top(&cast_pool(&s, &GRIM_RETURN, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Grim Tutor -------------------------------------------------------------

/// "Search your library for a card, put that card into your hand, then
/// shuffle. You lose 3 life."
#[test]
fn grim_tutor_finds_any_card_for_three_life() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_TUTOR])
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &GRIM_TUTOR, vec![]));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Gruesome Scourger ------------------------------------------------------

/// "When this creature enters, it deals damage to target opponent or
/// planeswalker equal to the number of creatures you control."
#[test]
fn gruesome_scourger_hits_an_opponent_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[GRUESOME_SCOURGER])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE, GRAVEDIGGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let s = resolve_top(&cast_pool(&s, &GRUESOME_SCOURGER, vec![]));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P0)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not yourself"
    );
    let hit_player = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(hit_player.player(P1).life, 16, "four creatures");
    let hit_ajani = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ajani)]));
    assert!(
        hit_ajani
            .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
            .is_none()
    );
}

// ----- Harbor Bandit ----------------------------------------------------------

/// "This creature gets +1/+1 as long as you control an Island. {1}{U}: This
/// creature can't be blocked this turn."
#[test]
fn harbor_bandit_grows_with_an_island_and_slips_past_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HARBOR_BANDIT])
        .battlefield(P1, &[ISLAND])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &HARBOR_BANDIT)), (2, 2), "not theirs");
    let s = Scenario::new()
        .battlefield(P0, &[HARBOR_BANDIT, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bandit = bf(&s, P0, &HARBOR_BANDIT);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(pt(&s, bandit), (3, 3));
    let index = ability_index(&s, bandit, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, bandit, index, vec![], Payment::from_pool()).unwrap());
    let s = attack_with(&s, &[bandit]);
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
                    attacker: bandit
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Hate Weaver ------------------------------------------------------------

/// "{2}: Target blue or red creature gets +1/+0 until end of turn."
#[test]
fn hate_weaver_pumps_only_blue_or_red_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HATE_WEAVER, CORAL_MERFOLK, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let weaver = bf(&s, P0, &HATE_WEAVER);
    let merfolk = bf(&s, P0, &CORAL_MERFOLK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, weaver, "blue or red");
    assert!(
        activate(
            &s,
            P0,
            weaver,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            index,
            vec![Target::Object(merfolk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, merfolk), (3, 1));
}

// ----- Haunting Echoes --------------------------------------------------------

fn search_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// "Exile all cards from target player's graveyard other than basic land
/// cards. For each card exiled this way, search that player's library for
/// all cards with the same name as that card and exile them. Then that
/// player shuffles."
#[test]
fn haunting_echoes_exiles_the_graveyard_and_its_namesakes() {
    let s = Scenario::new()
        .hand(P0, &[HAUNTING_ECHOES])
        .graveyard(P1, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .library(
            P1,
            &[BEAR_CUB, FOREST, LIGHTNING_BOLT, SERRA_ANGEL, BEAR_CUB],
        )
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &HAUNTING_ECHOES, vec![Target::Player(P1)]));
    assert!(in_graveyard(&s, P1, &FOREST), "a basic land card stays");
    assert_eq!(s.exile.len(), 2);
    let found = search_candidates(&s);
    assert_eq!(found.len(), 3, "two Bear Cubs and the Bolt");
    let s = choose(&s, P0, found);
    assert_eq!(s.exile.len(), 5);
    assert_eq!(s.player(P1).library.len(), 2, "the Forest and the Angel");
}

// ----- Head Games -------------------------------------------------------------

/// "Target opponent puts the cards from their hand on top of their library.
/// Search that player's library for that many cards. The player puts those
/// cards into their hand, then shuffles."
#[test]
fn head_games_swaps_the_opponents_hand() {
    let s = Scenario::new()
        .hand(P0, &[HEAD_GAMES])
        .hand(P1, &[FOREST, ISLAND])
        .library(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &HEAD_GAMES, vec![Target::Player(P1)]));
    assert!(s.player(P1).hand.is_empty());
    let found = search_candidates(&s);
    assert_eq!(found.len(), 5);
    let bear = find_in_library(&s, P1, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P1, &SERRA_ANGEL).unwrap();
    let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear, angel, swamp]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "exactly two"
    );
    let s = choose(&s, P0, vec![bear, angel]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).library.len(), 3);
}

// ----- Hecatomb ---------------------------------------------------------------

/// "When this enchantment enters, sacrifice this enchantment unless you
/// sacrifice four creatures."
#[test]
fn hecatomb_demands_four_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HECATOMB])
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                BEAR_CUB,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &HECATOMB, vec![])));
    let four = [
        s.find_all_on_battlefield(P0, &BEAR_CUB),
        s.find_all_on_battlefield(P0, &SAVANNAH_LIONS),
    ]
    .concat();
    let paid = choose(&s, P0, four);
    assert!(paid.find_on_battlefield(P0, &HECATOMB).is_some());
    assert_eq!(paid.player(P0).graveyard.len(), 4);
    let declined = choose(&s, P0, vec![]);
    assert!(in_graveyard(&declined, P0, &HECATOMB));
    assert!(declined.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// "Tap an untapped Swamp you control: This enchantment deals 1 damage to
/// any target."
#[test]
fn hecatomb_pings_by_tapping_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[HECATOMB, SWAMP, FOREST])
        .build();
    let hecatomb = bf(&s, P0, &HECATOMB);
    let swamp = bf(&s, P0, &SWAMP);
    let forest = bf(&s, P0, &FOREST);
    let index = ability_index(&s, hecatomb, "1 damage");
    let tap = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            hecatomb,
            index,
            vec![Target::Player(P1)],
            tap(forest)
        )
        .is_err(),
        "a Swamp"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hecatomb,
            index,
            vec![Target::Player(P1)],
            tap(swamp),
        )
        .unwrap(),
    );
    assert!(s.object(swamp).unwrap().tapped);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Hell's Caretaker -------------------------------------------------------

/// "{T}, Sacrifice a creature: Return target creature card from your
/// graveyard to the battlefield. Activate only during your upkeep."
#[test]
fn hells_caretaker_trades_a_creature_during_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLS_CARETAKER, BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let caretaker = bf(&s, P0, &HELLS_CARETAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, caretaker, "Return target creature card");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            caretaker,
            index,
            vec![Target::Object(angel)],
            payment.clone()
        )
        .is_err(),
        "not in the main phase"
    );
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HELLS_CARETAKER, BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let caretaker = bf(&s, P0, &HELLS_CARETAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caretaker,
            index,
            vec![Target::Object(angel)],
            payment,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

// ----- Hideous Visage ---------------------------------------------------------

/// "Creatures you control gain intimidate until end of turn."
#[test]
fn hideous_visage_gives_your_creatures_intimidate() {
    let s = Scenario::new()
        .hand(P0, &[HIDEOUS_VISAGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_pool(&s, &HIDEOUS_VISAGE, vec![]));
    assert!(s.has_keyword(bear, Keyword::Intimidate));
    assert!(!s.has_keyword(lions, Keyword::Intimidate));
}

// ----- Highway Robber ---------------------------------------------------------

/// "When this creature enters, target opponent loses 2 life and you gain 2
/// life."
#[test]
fn highway_robber_drains_two() {
    let s = Scenario::new()
        .hand(P0, &[HIGHWAY_ROBBER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &HIGHWAY_ROBBER, vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Hired Blade ------------------------------------------------------------

/// "Flash."
#[test]
fn hired_blade_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .hand(P0, &[HIRED_BLADE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = resolve_top(&cast_pool(&s, &HIRED_BLADE, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &HIRED_BLADE)), (3, 2));
}

// ----- Hollow Dogs ------------------------------------------------------------

/// "Whenever this creature attacks, it gets +2/+0 until end of turn."
#[test]
fn hollow_dogs_pump_when_attacking() {
    let s = Scenario::new().battlefield(P0, &[HOLLOW_DOGS]).build();
    let dogs = bf(&s, P0, &HOLLOW_DOGS);
    let s = resolve_top(&attack_with(&s, &[dogs]));
    assert_eq!(pt(&s, dogs), (5, 3));
}

// ----- Hooded Blightfang ------------------------------------------------------

/// "Deathtouch. Whenever a creature you control with deathtouch attacks,
/// each opponent loses 1 life and you gain 1 life. Whenever a creature you
/// control with deathtouch deals damage to a planeswalker, destroy that
/// planeswalker."
#[test]
fn hooded_blightfang_drains_on_attack_and_kills_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[HOODED_BLIGHTFANG, BEAR_CUB])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let fang = bf(&s, P0, &HOODED_BLIGHTFANG);
    let bear = bf(&s, P0, &BEAR_CUB);
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attackers = vec![
        AttackDeclaration {
            attacker: fang,
            target: AttackTarget::Planeswalker(ajani),
        },
        AttackDeclaration {
            attacker: bear,
            target: AttackTarget::Player(P1),
        },
    ];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert_eq!(s.stack.len(), 1, "only the deathtouch creature's attack");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(
        s.stack.len(),
        1,
        "the Bear dealt damage too, not deathtouch"
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
            .is_none()
    );
}

// ----- Horror of Horrors ------------------------------------------------------

/// "Sacrifice a Swamp: Regenerate target black creature."
#[test]
fn horror_of_horrors_regenerates_black_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HORROR_OF_HORRORS, SWAMP, DUSK_IMP, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let horror = bf(&s, P0, &HORROR_OF_HORRORS);
    let swamp = bf(&s, P0, &SWAMP);
    let imp = bf(&s, P0, &DUSK_IMP);
    let bear = bf(&s, P0, &BEAR_CUB);
    let index = ability_index(&s, horror, "Regenerate");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(swamp)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            horror,
            index,
            vec![Target::Object(bear)],
            payment.clone()
        )
        .is_err(),
        "a black creature"
    );
    let s =
        resolve_top(&activate(&s, P0, horror, index, vec![Target::Object(imp)], payment).unwrap());
    assert!(in_graveyard(&s, P0, &SWAMP));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(imp)]));
    assert!(s.object(imp).unwrap().tapped, "regenerated");
}

// ----- Howl from Beyond -------------------------------------------------------

/// "Target creature gets +X/+0 until end of turn."
#[test]
fn howl_from_beyond_pumps_by_x() {
    let s = Scenario::new()
        .hand(P0, &[HOWL_FROM_BEYOND])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HOWL_FROM_BEYOND,
        vec![Target::Object(bear)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bear), (5, 2));
}

// ----- Howling Banshee --------------------------------------------------------

/// "Flying. When this creature enters, each player loses 3 life."
#[test]
fn howling_banshee_makes_each_player_lose_three() {
    let s = Scenario::new()
        .hand(P0, &[HOWLING_BANSHEE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &HOWLING_BANSHEE, vec![])));
    assert!(s.has_keyword(bf(&s, P0, &HOWLING_BANSHEE), Keyword::Flying));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

// ----- Hypnotic Specter -------------------------------------------------------

/// "Flying. Whenever this creature deals damage to an opponent, that player
/// discards a card at random."
#[test]
fn hypnotic_specter_makes_the_opponent_discard_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[HYPNOTIC_SPECTER])
        .hand(P1, &[FOREST, ISLAND])
        .build();
    let specter = bf(&s, P0, &HYPNOTIC_SPECTER);
    assert!(s.has_keyword(specter, Keyword::Flying));
    let s = hit_unblocked(&s, specter);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

// ----- In Garruk's Wake -------------------------------------------------------

/// "Destroy all creatures you don't control and all planeswalkers you don't
/// control."
#[test]
fn in_garruks_wake_destroys_only_the_opponents_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[IN_GARRUKS_WAKE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, AJANI_CALLER_OF_THE_PRIDE, FOREST])
        .mana(P0, ManaType::Black, 9)
        .build();
    let s = resolve_top(&cast_pool(&s, &IN_GARRUKS_WAKE, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(in_graveyard(&s, P1, &AJANI_CALLER_OF_THE_PRIDE));
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

// ----- Indulgent Tormentor ----------------------------------------------------

/// "Flying. At the beginning of your upkeep, draw a card unless target
/// opponent sacrifices a creature of their choice or pays 3 life."
#[test]
fn indulgent_tormentor_draws_unless_the_opponent_pays() {
    let setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[INDULGENT_TORMENTOR])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.pending.is_some());
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        resolve_top(&s)
    };
    // Options: sacrifice, 3 life, or neither (2).
    let s = option(&setup(), P1, 2);
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    // Choosing the life is paying it (rule 118.12).
    let s = option(&setup(), P1, 1);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P0).hand.is_empty());
    let s = option(&setup(), P1, 0);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = choose(&s, P1, vec![bear]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.player(P0).hand.is_empty());
}

// ----- Infectious Horror ------------------------------------------------------

/// "Whenever this creature attacks, each opponent loses 2 life."
#[test]
fn infectious_horror_drains_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[INFECTIOUS_HORROR])
        .build();
    let horror = bf(&s, P0, &INFECTIOUS_HORROR);
    let s = resolve_top(&attack_with(&s, &[horror]));
    assert_eq!(s.player(P1).life, 18);
}

// ----- Infernal Contract ------------------------------------------------------

/// "Draw four cards. You lose half your life, rounded up."
#[test]
fn infernal_contract_draws_four_for_half_your_life() {
    let s = Scenario::new()
        .hand(P0, &[INFERNAL_CONTRACT])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .life(P0, 15)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &INFERNAL_CONTRACT, vec![]));
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).life, 7, "15 - 8");
}

// ----- Infernal Reckoning -----------------------------------------------------

/// "Exile target colorless creature. You gain life equal to its power."
#[test]
fn infernal_reckoning_exiles_a_colorless_creature_for_its_power() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH, INFERNAL_RECKONING])
        .battlefield(P1, &[JUGGERNAUT, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let juggernaut = bf(&s, P1, &JUGGERNAUT);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &INFERNAL_RECKONING,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a colorless creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(juggernaut)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&cast_pool(
        &s,
        &INFERNAL_RECKONING,
        vec![Target::Object(juggernaut)],
    ));
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).life, 28, "its power as it last existed");
}

// ----- Infernal Scarring ------------------------------------------------------

/// "Enchanted creature gets +2/+0 and has 'When this creature dies, draw a
/// card.'"
#[test]
fn infernal_scarring_pumps_and_draws_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[INFERNAL_SCARRING, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFERNAL_SCARRING,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    assert_eq!(pt(&s, bear), (4, 2));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "the granted dies trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Junún Efreet -----------------------------------------------------------

/// "Flying. At the beginning of your upkeep, sacrifice this creature unless
/// you pay {B}{B}."
#[test]
fn junun_efreet_is_sacrificed_unless_you_pay_bb() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[JUNUN_EFREET, SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &JUNUN_EFREET), Keyword::Flying));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(paid.find_on_battlefield(P0, &JUNUN_EFREET).is_some());
    let declined = pay(&s, P0, None);
    assert!(in_graveyard(&declined, P0, &JUNUN_EFREET));
}

// ----- Kaervek, the Spiteful --------------------------------------------------

/// "Other creatures get -1/-1."
#[test]
fn kaervek_shrinks_every_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KAERVEK_THE_SPITEFUL, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &KAERVEK_THE_SPITEFUL)), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
}

// ----- Kelinore Bat -----------------------------------------------------------

/// "Flying."
#[test]
fn kelinore_bat_flies() {
    let s = Scenario::new().battlefield(P0, &[KELINORE_BAT]).build();
    let bat = bf(&s, P0, &KELINORE_BAT);
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert_eq!(pt(&s, bat), (2, 1));
}

// ----- Kitesail Freebooter ----------------------------------------------------

/// "Flying. When this creature enters, target opponent reveals their hand.
/// You choose a noncreature, nonland card from it. Exile that card until
/// this creature leaves the battlefield."
#[test]
fn kitesail_freebooter_holds_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[KITESAIL_FREEBOOTER, LIGHTNING_BOLT])
        .hand(P1, &[GIANT_GROWTH, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITESAIL_FREEBOOTER,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    let freebooter = bf(&s, P0, &KITESAIL_FREEBOOTER);
    assert!(s.has_keyword(freebooter, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let growth = s.find_in_hand(P1, &GIANT_GROWTH).unwrap();
    assert_eq!(search_candidates(&s), vec![growth]);
    let s = choose(&s, P0, vec![growth]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.exile.len(), 1);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(freebooter)],
    ));
    assert!(
        s.find_in_hand(P1, &GIANT_GROWTH).is_some(),
        "back to its owner"
    );
}

// ----- Kjeldoran Dead ---------------------------------------------------------

/// "When this creature enters, sacrifice a creature. {B}: Regenerate this
/// creature."
#[test]
fn kjeldoran_dead_eats_a_creature_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[KJELDORAN_DEAD, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KJELDORAN_DEAD,
        vec![],
        Payment::from_pool().with_pool(vec![0]),
    )));
    let bear = bf(&s, P0, &BEAR_CUB);
    let dead = bf(&s, P0, &KJELDORAN_DEAD);
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let index = ability_index(&s, dead, "Regenerate");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dead,
            index,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(dead)]));
    assert!(s.object(dead).unwrap().tapped, "regenerated");
}

// ----- Knight of Dusk ---------------------------------------------------------

/// "{B}{B}: Destroy target creature blocking this creature."
#[test]
fn knight_of_dusk_destroys_its_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_DUSK, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_DUSK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let index = ability_index(&s, knight, "Destroy target creature");
    let s = attack_with(&s, &[knight]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, knight);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    assert!(
        activate(
            &s,
            P0,
            knight,
            index,
            vec![Target::Object(lions)],
            Payment::tap(&swamps)
        )
        .is_err(),
        "not blocking"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            knight,
            index,
            vec![Target::Object(bear)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

/// The creature a blocking Knight of Dusk blocks isn't blocking it.
#[test]
fn knight_of_dusk_cant_destroy_the_creature_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KNIGHT_OF_DUSK, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_DUSK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let index = ability_index(&s, knight, "Destroy target creature");
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, knight, bear);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    assert!(
        activate(
            &s,
            P0,
            knight,
            index,
            vec![Target::Object(bear)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
}

// ----- Knight of Infamy -------------------------------------------------------

/// "Protection from white. Exalted."
#[test]
fn knight_of_infamy_is_exalted_and_protected_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_INFAMY])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_INFAMY);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack_with(&s, &[knight]);
    assert_eq!(s.stack.len(), 1, "exalted");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, knight), (3, 2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: knight
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a white creature can't block it"
    );
}

// ----- Knight of Stromgald ----------------------------------------------------

/// "Protection from white. {B}: This creature gains first strike until end
/// of turn. {B}{B}: This creature gets +1/+0 until end of turn."
#[test]
fn knight_of_stromgald_gains_first_strike_and_power() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_STROMGALD])
        .mana(P0, ManaType::Black, 3)
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_STROMGALD);
    let strike = ability_index(&s, knight, "first strike");
    let pump = ability_index(&s, knight, "+1/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            knight,
            strike,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    let s = resolve_top(&activate(&s, P0, knight, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, knight), (3, 1));
}

// ----- Knight of the Ebon Legion ----------------------------------------------

/// "{2}{B}: This creature gets +3/+3 and gains deathtouch until end of
/// turn."
#[test]
fn knight_of_the_ebon_legion_pumps_with_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_EBON_LEGION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_THE_EBON_LEGION);
    let index = ability_index(&s, knight, "+3/+3");
    let s = resolve_top(&activate(&s, P0, knight, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, knight), (4, 5));
    assert!(s.has_keyword(knight, Keyword::Deathtouch));
}

/// "At the beginning of your end step, if a player lost 4 or more life this
/// turn, put a +1/+1 counter on this creature."
#[test]
fn knight_of_the_ebon_legion_grows_after_a_big_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_EBON_LEGION])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_THE_EBON_LEGION);
    let quiet = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty(), "nobody lost life");
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, knight), (2, 3));
}

// ----- Kothophed, Soul Hoarder ------------------------------------------------

/// "Flying. Whenever a permanent owned by another player is put into a
/// graveyard from the battlefield, you draw a card and you lose 1 life."
#[test]
fn kothophed_draws_when_an_opponents_permanent_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTHOPHED_SOUL_HOARDER, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &KOTHOPHED_SOUL_HOARDER), Keyword::Flying));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]));
    assert!(s.stack.is_empty(), "your own permanent");
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Krovikan Fetish --------------------------------------------------------

/// "When this Aura enters, draw a card at the beginning of the next turn's
/// upkeep. Enchanted creature gets +1/+1."
#[test]
fn krovikan_fetish_pumps_and_draws_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[KROVIKAN_FETISH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &KROVIKAN_FETISH, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, bear), (3, 3));
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1, "the next turn's upkeep");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Languish ---------------------------------------------------------------

/// "All creatures get -4/-4 until end of turn."
#[test]
fn languish_shrinks_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[LANGUISH])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, GRAVE_TITAN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &LANGUISH, vec![]));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(pt(&s, bf(&s, P1, &GRAVE_TITAN)), (2, 2));
}

// ----- Larceny ----------------------------------------------------------------

/// "Whenever a creature you control deals combat damage to a player, that
/// player discards a card."
#[test]
fn larceny_makes_the_damaged_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[LARCENY, BEAR_CUB])
        .hand(P1, &[FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &FOREST));
}

// ----- Leeching Sliver --------------------------------------------------------

/// "Whenever a Sliver you control attacks, defending player loses 1 life."
#[test]
fn leeching_sliver_drains_the_defending_player() {
    let s = Scenario::new()
        .battlefield(P0, &[LEECHING_SLIVER, BEAR_CUB])
        .build();
    let sliver = bf(&s, P0, &LEECHING_SLIVER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[sliver, bear]);
    assert_eq!(s.stack.len(), 1, "only the Sliver");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Liliana helpers --------------------------------------------------------

/// Activates player 0's planeswalker's loyalty ability whose text starts
/// with `cost`.
fn liliana_ability(
    s: &GameState,
    walker: &OracleId,
    cost: &str,
    targets: Vec<Target>,
) -> GameState {
    let id = bf(s, P0, walker);
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

fn liliana_loyalty(s: &GameState, walker: &OracleId) -> u32 {
    s.object(bf(s, P0, walker))
        .unwrap()
        .counter(&CounterKind::Loyalty)
}

/// The candidates of a pending card choice.
fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

// ----- Legion's End -----------------------------------------------------------

/// "Exile target creature an opponent controls with mana value 2 or less
/// and all other creatures that player controls with the same name as that
/// creature. Then that player reveals their hand and exiles all cards with
/// that name from their hand and graveyard."
#[test]
fn legions_end_exiles_every_copy_on_the_battlefield_in_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LEGIONS_END])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .hand(P1, &[BEAR_CUB, SWAMP])
        .graveyard(P1, &[BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &LEGIONS_END,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let target = s.find_all_on_battlefield(P1, &BEAR_CUB)[0];
    let s = resolve_top(&cast_pool(&s, &LEGIONS_END, vec![Target::Object(target)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not that player's"
    );
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none());
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P1).hand.len(), 1, "the Swamp stays");
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// "Then that player reveals their hand": the cards that stay are shown too.
#[test]
fn legions_end_reveals_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[LEGIONS_END])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let target = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LEGIONS_END, vec![Target::Object(target)]));
    assert!(
        queries::log_text(&s)
            .iter()
            .any(|l| l.contains("Swamp") && l.to_lowercase().contains("reveal")),
        "the Swamp in hand was revealed"
    );
}

// ----- Leshrac's Rite ---------------------------------------------------------

/// "Enchanted creature has swampwalk."
#[test]
fn leshracs_rite_grants_swampwalk() {
    let s = Scenario::new()
        .hand(P0, &[LESHRACS_RITE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::Swampwalk));
    let s = resolve_top(&cast_pool(&s, &LESHRACS_RITE, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Swampwalk));
}

// ----- Leyline of the Void ----------------------------------------------------

/// "If a card would be put into an opponent's graveyard from anywhere,
/// exile it instead."
#[test]
fn leyline_of_the_void_exiles_what_would_go_to_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LICHS_CARESS])
        .battlefield(P0, &[LEYLINE_OF_THE_VOID])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LICHS_CARESS, vec![Target::Object(bear)]));
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.exile.len(), 1);
    assert!(
        in_graveyard(&s, P0, &LICHS_CARESS),
        "its controller's own cards still go to the graveyard"
    );
}

// ----- Lich's Caress ----------------------------------------------------------

/// "Destroy target creature. You gain 3 life."
#[test]
fn lichs_caress_destroys_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[LICHS_CARESS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &LICHS_CARESS, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 23);
}

// ----- Lifebane Zombie --------------------------------------------------------

/// "Intimidate. When this creature enters, target opponent reveals their
/// hand. You choose a green or white creature card from it and exile that
/// card."
#[test]
fn lifebane_zombie_exiles_a_green_or_white_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[LIFEBANE_ZOMBIE])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, LIGHTNING_BOLT, GIANT_GROWTH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &LIFEBANE_ZOMBIE, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &LIFEBANE_ZOMBIE), Keyword::Intimidate));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let mut offered = offered_cards(&s);
    offered.sort();
    let mut expected = vec![bear, angel];
    expected.sort();
    assert_eq!(offered, expected, "not the instants");
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 3);
}

// ----- Liliana, Heretical Healer // Liliana, Defiant Necromancer --------------

const HEALER: OracleId = LILIANA_HERETICAL_HEALER_LILIANA_DEFIANT_NECROMANCER;

/// "Whenever another nontoken creature you control dies, exile Liliana,
/// then return her to the battlefield transformed under her owner's
/// control. If you do, create a 2/2 black Zombie creature token."
#[test]
fn liliana_heretical_healer_transforms_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HEALER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bf(&s, P0, &HEALER), Keyword::Lifelink));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "Liliana triggers");
    let s = resolve_top(&s);
    let liliana = bf(&s, P0, &HEALER);
    assert_eq!(face_name(&s, liliana), "Liliana, Defiant Necromancer");
    assert_eq!(liliana_loyalty(&s, &HEALER), 3);
    let zombies = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 1);
}

/// A token dying, or Liliana gone before her trigger resolves: no
/// transformation and no Zombie ("if you do").
#[test]
fn liliana_heretical_healer_gone_makes_no_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[HEALER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let liliana = bf(&s, P0, &HEALER);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    // In response to her trigger, bolt her.
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(liliana)],
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HEALER).is_none());
    assert!(in_graveyard(&s, P0, &HEALER));
    assert!(!s.permanents().any(|o| o.card.name == "Zombie Token"));
}

/// "+2: Each player discards a card."
#[test]
fn liliana_defiant_necromancer_makes_each_player_discard() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HEALER])
        .hand(P0, &[SWAMP])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&liliana_ability(&s, &HEALER, "+2:", vec![]));
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(liliana_loyalty(&s, &HEALER), 5);
}

/// "−X: Return target nonlegendary creature card with mana value X from
/// your graveyard to the battlefield."
#[test]
fn liliana_defiant_necromancer_returns_a_creature_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HEALER])
        .counters(P0, &HEALER, CounterKind::Loyalty, 2)
        .graveyard(P0, &[BEAR_CUB, HILL_GIANT, ISARETH_THE_AWAKENER])
        .build();
    let liliana = bf(&s, P0, &HEALER);
    let i = ability_index(&s, liliana, "−X:");
    let target = |card: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())];
    // The wrong mana value, or a legendary one, isn't a legal target.
    assert!(activate_x(&s, P0, liliana, i, target(&BEAR_CUB), Payment::default(), 4).is_err());
    assert!(
        activate_x(
            &s,
            P0,
            liliana,
            i,
            target(&ISARETH_THE_AWAKENER),
            Payment::default(),
            3
        )
        .is_err()
    );
    let s = activate_x(
        &s,
        P0,
        liliana,
        i,
        target(&HILL_GIANT),
        Payment::default(),
        4,
    )
    .unwrap();
    assert_eq!(liliana_loyalty(&s, &HEALER), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// "−8: You get an emblem with 'Whenever a creature dies, return it to the
/// battlefield under your control at the beginning of the next end step.'"
#[test]
fn liliana_defiant_necromancer_emblem_steals_the_dead() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HEALER])
        .counters(P0, &HEALER, CounterKind::Loyalty, 5)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&liliana_ability(&s, &HEALER, "−8:", vec![]));
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "the emblem triggers");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Liliana Vess -----------------------------------------------------------

/// "+1: Target player discards a card."
#[test]
fn liliana_vess_makes_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_VESS,
        "+1:",
        vec![Target::Player(P1)],
    ));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(liliana_loyalty(&s, &LILIANA_VESS), 6);
}

/// "−2: Search your library for a card, then shuffle and put that card on
/// top."
#[test]
fn liliana_vess_tutors_a_card_to_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .library(P0, &[SWAMP, SWAMP, SERRA_ANGEL, SWAMP])
        .build();
    let s = resolve_top(&liliana_ability(&s, &LILIANA_VESS, "−2:", vec![]));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P0).library[0], angel);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(liliana_loyalty(&s, &LILIANA_VESS), 3);
}

/// "−8: Put all creature cards from all graveyards onto the battlefield
/// under your control."
#[test]
fn liliana_vess_raises_every_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_VESS])
        .counters(P0, &LILIANA_VESS, CounterKind::Loyalty, 4)
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .graveyard(P1, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&liliana_ability(&s, &LILIANA_VESS, "−8:", vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(in_graveyard(&s, P1, &LIGHTNING_BOLT));
}

// ----- Liliana of the Dark Realms ---------------------------------------------

/// "+1: Search your library for a Swamp card, reveal it, put it into your
/// hand, then shuffle."
#[test]
fn liliana_of_the_dark_realms_fetches_a_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_OF_THE_DARK_REALMS])
        .library(P0, &[BEAR_CUB, FOREST, SWAMP])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_OF_THE_DARK_REALMS,
        "+1:",
        vec![],
    ));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert_eq!(offered_cards(&s), vec![swamp]);
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(liliana_loyalty(&s, &LILIANA_OF_THE_DARK_REALMS), 4);
}

/// "−3: Target creature gets +X/+X or -X/-X until end of turn, where X is
/// the number of Swamps you control."
#[test]
fn liliana_of_the_dark_realms_pumps_or_shrinks_by_swamps() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[LILIANA_OF_THE_DARK_REALMS, SWAMP, SWAMP, FOREST])
            .battlefield(P1, &[SWAMP, SERRA_ANGEL])
            .build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = resolve_top(&liliana_ability(
            &s,
            &LILIANA_OF_THE_DARK_REALMS,
            "−3:",
            vec![Target::Object(angel)],
        ));
        (s, angel)
    };
    let (s, angel) = setup();
    let s = option(&s, P0, 0);
    assert_eq!(pt(&s, angel), (6, 6));
    let (s, angel) = setup();
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, angel), (2, 2));
}

/// "−6: You get an emblem with 'Swamps you control have "{T}: Add
/// {B}{B}{B}{B}."'"
#[test]
fn liliana_of_the_dark_realms_emblem_makes_swamps_tap_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_OF_THE_DARK_REALMS, SWAMP])
        .counters(P0, &LILIANA_OF_THE_DARK_REALMS, CounterKind::Loyalty, 3)
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_OF_THE_DARK_REALMS,
        "−6:",
        vec![],
    ));
    assert_eq!(s.command.len(), 1);
    let swamp = bf(&s, P0, &SWAMP);
    // The Swamp's own ability is 0; the granted one follows.
    let s = activate(&s, P0, swamp, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 4);
}

// ----- Liliana's Caress -------------------------------------------------------

/// "Whenever an opponent discards a card, that player loses 2 life."
#[test]
fn lilianas_caress_drains_each_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANAS_CARESS, LILIANA_VESS])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_VESS,
        "+1:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Liliana's Contract -----------------------------------------------------

/// "When this enchantment enters, you draw four cards and you lose 4 life."
#[test]
fn lilianas_contract_draws_four_for_four_life() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_CONTRACT])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &LILIANAS_CONTRACT, vec![]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).life, 16);
}

/// "At the beginning of your upkeep, if you control four or more Demons
/// with different names, you win the game."
#[test]
fn lilianas_contract_wins_with_four_differently_named_demons() {
    let upkeep = |demons: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[LILIANAS_CONTRACT])
            .battlefield(P0, demons)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some())
    };
    let s = upkeep(&[RUNE_SCARRED_DEMON, GOREMAND, ARBITER_OF_WOE, ARBITER_OF_WOE]);
    assert!(s.stack.is_empty(), "three names");
    let s = upkeep(&[
        RUNE_SCARRED_DEMON,
        GOREMAND,
        ARBITER_OF_WOE,
        ABYSSAL_HARVESTER,
    ]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

// ----- Liliana's Devotee ------------------------------------------------------

/// "Zombies you control get +1/+0."
#[test]
fn lilianas_devotee_pumps_your_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANAS_DEVOTEE, LIFEBANE_ZOMBIE, BEAR_CUB])
        .battlefield(P1, &[LIFEBANE_ZOMBIE])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &LIFEBANE_ZOMBIE)), (4, 1));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &LIFEBANE_ZOMBIE)), (3, 1));
}

/// "At the beginning of your end step, if a creature died this turn, you
/// may pay {1}{B}. If you do, create a 2/2 black Zombie creature token."
#[test]
fn lilianas_devotee_makes_a_zombie_after_a_death() {
    let at_end = |died: bool| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[LILIANAS_DEVOTEE, SWAMP, SWAMP])
            .creature_died_this_turn(died)
            .build();
        advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
    };
    assert!(at_end(false).stack.is_empty());
    let s = at_end(true);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.battlefield.len(), 3);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert_eq!(s.battlefield.len(), 4);
    let zombie = *s.battlefield.last().unwrap();
    assert_eq!(pt(&s, zombie), (3, 2), "a Zombie, pumped");
}

// ----- Liliana's Reaver -------------------------------------------------------

/// "Deathtouch. Whenever this creature deals combat damage to a player,
/// that player discards a card and you create a tapped 2/2 black Zombie
/// creature token."
#[test]
fn lilianas_reaver_makes_the_player_discard_and_a_tapped_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANAS_REAVER])
        .hand(P1, &[BEAR_CUB])
        .build();
    let reaver = bf(&s, P0, &LILIANAS_REAVER);
    assert!(s.has_keyword(reaver, Keyword::Deathtouch));
    let s = advance_until(&attack_with(&s, &[reaver]), |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    let zombie = *s.battlefield.last().unwrap();
    assert!(s.object(zombie).unwrap().tapped);
    assert_eq!(pt(&s, zombie), (2, 2));
}

// ----- Liliana's Scorn --------------------------------------------------------

/// "Destroy target creature. You may search your library and/or graveyard
/// for a card named Liliana, Death Mage, reveal it, and put it into your
/// hand."
#[test]
fn lilianas_scorn_destroys_and_finds_liliana_death_mage() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[LILIANAS_SCORN])
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, &[LILIANA_DEATH_MAGE])
            .library(P0, &[SWAMP, SWAMP])
            .mana(P0, ManaType::Black, 5)
            .build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        resolve_top(&cast_pool(&s, &LILIANAS_SCORN, vec![Target::Object(angel)]))
    };
    let declined = option(&setup(), P0, 0);
    assert!(in_graveyard(&declined, P1, &SERRA_ANGEL));
    assert!(declined.pending.is_none());
    assert!(in_graveyard(&declined, P0, &LILIANA_DEATH_MAGE));
    // Yes, then the graveyard (the second zone).
    let s = option(&option(&setup(), P0, 1), P0, 1);
    let liliana = s.find_in_graveyard(P0, &LILIANA_DEATH_MAGE).unwrap();
    assert_eq!(offered_cards(&s), vec![liliana]);
    let s = choose(&s, P0, vec![liliana]);
    assert!(s.find_in_hand(P0, &LILIANA_DEATH_MAGE).is_some());
}

// ----- Liliana's Scrounger ----------------------------------------------------

/// "At the beginning of each end step, if a creature died this turn, you
/// may put a loyalty counter on a Liliana planeswalker you control."
#[test]
fn lilianas_scrounger_adds_loyalty_after_a_death() {
    let at_end = |died: bool| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[LILIANAS_SCROUNGER, LILIANA_VESS])
            .creature_died_this_turn(died)
            .build();
        advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
    };
    assert!(at_end(false).stack.is_empty());
    let s = resolve_top(&at_end(true));
    let liliana = bf(&s, P0, &LILIANA_VESS);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(liliana_loyalty(&declined, &LILIANA_VESS), 5);
    let s = choose(&s, P0, vec![liliana]);
    assert_eq!(liliana_loyalty(&s, &LILIANA_VESS), 6);
}

// ----- Liliana's Shade --------------------------------------------------------

/// "When this creature enters, you may search your library for a Swamp
/// card ... {B}: This creature gets +1/+1 until end of turn."
#[test]
fn lilianas_shade_fetches_a_swamp_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_SHADE])
        .library(P0, &[BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &LILIANAS_SHADE, vec![])));
    let s = option(&s, P0, 1);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    let shade = bf(&s, P0, &LILIANAS_SHADE);
    let s = resolve_top(&activate(&s, P0, shade, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (2, 2));
}

// ----- Liliana's Specter ------------------------------------------------------

/// "Flying. When this creature enters, each opponent discards a card."
#[test]
fn lilianas_specter_makes_each_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_SPECTER, SWAMP])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &LILIANAS_SPECTER, vec![])));
    assert!(s.has_keyword(bf(&s, P0, &LILIANAS_SPECTER), Keyword::Flying));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Liliana's Spoils -------------------------------------------------------

/// "Target opponent discards a card. Look at the top five cards of your
/// library. You may reveal a black card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn lilianas_spoils_discards_and_digs_for_a_black_card() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_SPOILS])
        .hand(P1, &[BEAR_CUB])
        .library(
            P0,
            &[SWAMP, LILIANAS_STEWARD, SERRA_ANGEL, SWAMP, SWAMP, FOREST],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &LILIANAS_SPOILS, vec![Target::Player(P1)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    let steward = find_in_library(&s, P0, &LILIANAS_STEWARD).unwrap();
    assert_eq!(offered_cards(&s), vec![steward], "the only black card");
    let s = choose(&s, P0, vec![steward]);
    assert!(s.find_in_hand(P0, &LILIANAS_STEWARD).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Forest");
}

// ----- Liliana's Standard Bearer ----------------------------------------------

/// "Flash. When this creature enters, draw X cards, where X is the number
/// of creatures that died under your control this turn."
#[test]
fn lilianas_standard_bearer_draws_for_your_creatures_that_died() {
    let s = Scenario::new()
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LILIANAS_STANDARD_BEARER],
        )
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&cast_pool(&s, &LILIANAS_STANDARD_BEARER, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &LILIANAS_STANDARD_BEARER), Keyword::Flash));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "only your Bear counts");
}

// ----- Liliana's Steward ------------------------------------------------------

/// "{T}, Sacrifice this creature: Target opponent discards a card. Activate
/// only as a sorcery."
#[test]
fn lilianas_steward_sacrifices_for_a_discard_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANAS_STEWARD])
        .hand(P1, &[BEAR_CUB])
        .build();
    let steward = bf(&s, P0, &LILIANAS_STEWARD);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            steward,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &LILIANAS_STEWARD));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    let upkeep = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[LILIANAS_STEWARD])
        .build();
    let steward = bf(&upkeep, P0, &LILIANAS_STEWARD);
    assert!(
        activate(
            &upkeep,
            P0,
            steward,
            0,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Liliana, Death Mage ----------------------------------------------------

/// "+1: Return up to one target creature card from your graveyard to your
/// hand."
#[test]
fn liliana_death_mage_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_MAGE])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_DEATH_MAGE,
        "+1:",
        vec![Target::Object(bear)],
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(liliana_loyalty(&s, &LILIANA_DEATH_MAGE), 5);
}

/// "−3: Destroy target creature. Its controller loses 2 life."
#[test]
fn liliana_death_mage_destroys_and_drains_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_MAGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_DEATH_MAGE,
        "−3:",
        vec![Target::Object(angel)],
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).life, 18);
}

/// "−7: Target opponent loses 2 life for each creature card in their
/// graveyard."
#[test]
fn liliana_death_mage_ultimate_counts_their_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_DEATH_MAGE])
        .counters(P0, &LILIANA_DEATH_MAGE, CounterKind::Loyalty, 3)
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_DEATH_MAGE,
        "−7:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 16);
}

// ----- Liliana, Untouched by Death --------------------------------------------

/// "+1: Mill three cards. If at least one Zombie card is milled this way,
/// each opponent loses 2 life and you gain 2 life."
#[test]
fn liliana_untouched_by_death_drains_when_a_zombie_is_milled() {
    let plus = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LILIANA_UNTOUCHED_BY_DEATH])
            .graveyard(P0, &[LILIANAS_STEWARD])
            .library(P0, library)
            .build();
        resolve_top(&liliana_ability(
            &s,
            &LILIANA_UNTOUCHED_BY_DEATH,
            "+1:",
            vec![],
        ))
    };
    let s = plus(&[SWAMP, SWAMP, SWAMP, LIFEBANE_ZOMBIE]);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(
        s.player(P1).life,
        20,
        "the Zombie already there doesn't count"
    );
    let s = plus(&[SWAMP, LIFEBANE_ZOMBIE, SWAMP, SWAMP]);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// "−2: Target creature gets -X/-X until end of turn, where X is the number
/// of Zombies you control."
#[test]
fn liliana_untouched_by_death_shrinks_by_your_zombies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LILIANA_UNTOUCHED_BY_DEATH,
                LILIANAS_STEWARD,
                LIFEBANE_ZOMBIE,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, LILIANAS_STEWARD])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_UNTOUCHED_BY_DEATH,
        "−2:",
        vec![Target::Object(angel)],
    ));
    assert_eq!(pt(&s, angel), (2, 2));
}

/// "−3: You may cast Zombie spells from your graveyard this turn."
#[test]
fn liliana_untouched_by_death_lets_you_cast_zombies_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_UNTOUCHED_BY_DEATH])
        .graveyard(P0, &[LILIANAS_STEWARD, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let steward = s.find_in_graveyard(P0, &LILIANAS_STEWARD).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, steward, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_UNTOUCHED_BY_DEATH,
        "−3:",
        vec![],
    ));
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err(),
        "not a Zombie"
    );
    let s = resolve_top(&cast_from(&s, P0, steward, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &LILIANAS_STEWARD).is_some());
}

// ----- Liliana, Waker of the Dead ---------------------------------------------

/// "+1: Each player discards a card. Each opponent who can't loses 3 life."
#[test]
fn liliana_waker_of_the_dead_punishes_an_empty_hand() {
    let plus = |their_hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LILIANA_WAKER_OF_THE_DEAD])
            .hand(P0, &[SWAMP])
            .hand(P1, their_hand)
            .build();
        resolve_top(&liliana_ability(
            &s,
            &LILIANA_WAKER_OF_THE_DEAD,
            "+1:",
            vec![],
        ))
    };
    let s = plus(&[BEAR_CUB]);
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 20);
    let s = plus(&[]);
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// "−3: Target creature gets -X/-X until end of turn, where X is the number
/// of cards in your graveyard."
#[test]
fn liliana_waker_of_the_dead_shrinks_by_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_WAKER_OF_THE_DEAD])
        .graveyard(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P1, &[SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_WAKER_OF_THE_DEAD,
        "−3:",
        vec![Target::Object(angel)],
    ));
    assert_eq!(pt(&s, angel), (1, 1));
}

/// "−7: You get an emblem with 'At the beginning of combat on your turn,
/// put target creature card from a graveyard onto the battlefield under
/// your control. It gains haste.'"
#[test]
fn liliana_waker_of_the_dead_emblem_reanimates_with_haste() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[LILIANA_WAKER_OF_THE_DEAD])
        .counters(P0, &LILIANA_WAKER_OF_THE_DEAD, CounterKind::Loyalty, 3)
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_WAKER_OF_THE_DEAD,
        "−7:",
        vec![],
    ));
    assert_eq!(s.command.len(), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Haste));
}

// ----- Liliana, the Necromancer -----------------------------------------------

/// "+1: Target player loses 2 life."
#[test]
fn liliana_the_necromancer_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_NECROMANCER])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_THE_NECROMANCER,
        "+1:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(liliana_loyalty(&s, &LILIANA_THE_NECROMANCER), 5);
}

/// "−1: Return target creature card from your graveyard to your hand."
#[test]
fn liliana_the_necromancer_regrows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_NECROMANCER])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_THE_NECROMANCER,
        "−1:",
        vec![Target::Object(bear)],
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// "−7: Destroy up to two target creatures. Put up to two creature cards
/// from graveyards onto the battlefield under your control."
#[test]
fn liliana_the_necromancer_ultimate_kills_and_steals() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_NECROMANCER])
        .counters(P0, &LILIANA_THE_NECROMANCER, CounterKind::Loyalty, 3)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .graveyard(P0, &[LILIANAS_STEWARD])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_THE_NECROMANCER,
        "−7:",
        vec![Target::Object(angel), Target::Object(bear)],
    ));
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let steward = s.find_in_graveyard(P0, &LILIANAS_STEWARD).unwrap();
    let s = choose(&s, P0, vec![angel, steward]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &LILIANAS_STEWARD).is_some());
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Liturgy of Blood -------------------------------------------------------

/// "Destroy target creature. Add {B}{B}{B}."
#[test]
fn liturgy_of_blood_destroys_and_adds_three_black() {
    let s = Scenario::new()
        .hand(P0, &[LITURGY_OF_BLOOD])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &LITURGY_OF_BLOOD,
        vec![Target::Object(angel)],
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

// ----- Looming Shade ----------------------------------------------------------

/// "{B}: This creature gets +1/+1 until end of turn."
#[test]
fn looming_shade_pumps_for_b() {
    let s = Scenario::new()
        .battlefield(P0, &[LOOMING_SHADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = bf(&s, P0, &LOOMING_SHADE);
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (3, 3));
}

// ----- Lord of the Pit --------------------------------------------------------

/// "Flying, trample. At the beginning of your upkeep, sacrifice a creature
/// other than this creature. If you can't, this creature deals 7 damage to
/// you."
#[test]
fn lord_of_the_pit_eats_a_creature_or_hits_you_for_seven() {
    let upkeep = |others: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[LORD_OF_THE_PIT])
            .battlefield(P0, others)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = upkeep(&[BEAR_CUB]);
    let lord = bf(&s, P0, &LORD_OF_THE_PIT);
    assert!(s.has_keyword(lord, Keyword::Flying));
    assert!(s.has_keyword(lord, Keyword::Trample));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 20);
    let s = upkeep(&[]);
    assert_eq!(s.player(P0).life, 13);
    assert!(s.find_on_battlefield(P0, &LORD_OF_THE_PIT).is_some());
}

// ----- Lord of the Undead -----------------------------------------------------

/// "Other Zombie creatures get +1/+1. {1}{B}, {T}: Return target Zombie
/// card from your graveyard to your hand."
#[test]
fn lord_of_the_undead_pumps_zombies_and_regrows_one() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_UNDEAD, BEAR_CUB])
        .battlefield(P1, &[MASS_OF_GHOULS])
        .graveyard(P0, &[MAGGOT_CARRIER, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let lord = bf(&s, P0, &LORD_OF_THE_UNDEAD);
    assert_eq!(pt(&s, lord), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &MASS_OF_GHOULS)), (6, 4), "every Zombie");
    let i = ability_index(&s, lord, "{1}{B}, {T}:");
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            lord,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let carrier = s.find_in_graveyard(P0, &MAGGOT_CARRIER).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lord,
            i,
            vec![Target::Object(carrier)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &MAGGOT_CARRIER).is_some());
}

// ----- Lost Soul --------------------------------------------------------------

/// "Swampwalk."
#[test]
fn lost_soul_has_swampwalk() {
    let s = Scenario::new().battlefield(P0, &[LOST_SOUL]).build();
    let soul = bf(&s, P0, &LOST_SOUL);
    assert!(s.has_keyword(soul, Keyword::Swampwalk));
    assert_eq!(pt(&s, soul), (2, 1));
}

// ----- Maggot Carrier ---------------------------------------------------------

/// "When this creature enters, each player loses 1 life."
#[test]
fn maggot_carrier_costs_everyone_one_life() {
    let s = Scenario::new()
        .hand(P0, &[MAGGOT_CARRIER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &MAGGOT_CARRIER, vec![])));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Malakir Cullblade ------------------------------------------------------

/// "Whenever a creature an opponent controls dies, put a +1/+1 counter on
/// this creature."
#[test]
fn malakir_cullblade_grows_when_an_opponents_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[MALAKIR_CULLBLADE, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cullblade = bf(&s, P0, &MALAKIR_CULLBLADE);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    assert!(s.stack.is_empty(), "your own creature");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, cullblade), (2, 2));
}

// ----- Malefic Scythe ---------------------------------------------------------

/// "This Equipment enters with a soul counter on it."
#[test]
fn malefic_scythe_enters_with_a_soul_counter() {
    let s = Scenario::new()
        .hand(P0, &[MALEFIC_SCYTHE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &MALEFIC_SCYTHE, vec![]));
    let scythe = bf(&s, P0, &MALEFIC_SCYTHE);
    assert_eq!(
        s.object(scythe)
            .unwrap()
            .counter(&CounterKind::Named("soul".into())),
        1
    );
}

/// "Equipped creature gets +1/+1 for each soul counter on this Equipment.
/// Whenever equipped creature dies, put a soul counter on this Equipment."
#[test]
fn malefic_scythe_pumps_by_souls_and_collects_the_dead() {
    let soul = CounterKind::Named("soul".into());
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MALEFIC_SCYTHE, P0, &BEAR_CUB)
        .counters(P0, &MALEFIC_SCYTHE, soul.clone(), 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (3, 3));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let scythe = bf(&s, P0, &MALEFIC_SCYTHE);
    assert_eq!(s.object(scythe).unwrap().counter(&soul), 2);
}

// ----- Mark of the Vampire ----------------------------------------------------

/// "Enchanted creature gets +2/+2 and has lifelink."
#[test]
fn mark_of_the_vampire_pumps_and_grants_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[MARK_OF_THE_VAMPIRE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(
        &s,
        &MARK_OF_THE_VAMPIRE,
        vec![Target::Object(bear)],
    ));
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

// ----- Marsh Gas --------------------------------------------------------------

/// "All creatures get -2/-0 until end of turn."
#[test]
fn marsh_gas_weakens_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[MARSH_GAS])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &MARSH_GAS, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (2, 4));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (0, 2));
}

// ----- Masked Blackguard ------------------------------------------------------

/// "Flash. {2}{B}: This creature gets +1/+1 until end of turn."
#[test]
fn masked_blackguard_flashes_in_and_pumps() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[MASKED_BLACKGUARD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_pool(&s, &MASKED_BLACKGUARD, vec![]));
    let blackguard = bf(&s, P0, &MASKED_BLACKGUARD);
    assert!(s.has_keyword(blackguard, Keyword::Flash));
    let i = ability_index(&s, blackguard, "{2}{B}:");
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, blackguard, i, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(pt(&s, blackguard), (3, 2));
}

// ----- Mass of Ghouls ---------------------------------------------------------

#[test]
fn mass_of_ghouls_is_a_five_three_zombie() {
    let s = Scenario::new().battlefield(P0, &[MASS_OF_GHOULS]).build();
    assert_eq!(pt(&s, bf(&s, P0, &MASS_OF_GHOULS)), (5, 3));
}

// ----- Megrim -----------------------------------------------------------------

/// "Whenever an opponent discards a card, this enchantment deals 2 damage
/// to that player."
#[test]
fn megrim_burns_each_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MEGRIM, LILIANA_VESS])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &LILIANA_VESS,
        "+1:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Midnight Ritual --------------------------------------------------------

/// "Exile X target creature cards from your graveyard. For each creature
/// card exiled this way, create a 2/2 black Zombie creature token."
#[test]
fn midnight_ritual_turns_exiled_creature_cards_into_zombies() {
    let s = Scenario::new()
        .hand(P0, &[MIDNIGHT_RITUAL])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIDNIGHT_RITUAL,
        vec![Target::Object(bear), Target::Object(angel)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.battlefield.len(), 2);
    assert!(s.battlefield.iter().all(|&z| pt(&s, z) == (2, 2)));
}

// ----- Mind Ravel -------------------------------------------------------------

/// "Target player discards a card. Draw a card at the beginning of the next
/// turn's upkeep."
#[test]
fn mind_ravel_discards_now_and_draws_next_upkeep() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .hand(P0, &[MIND_RAVEL])
        .hand(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &MIND_RAVEL, vec![Target::Player(P1)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1, "the next turn's upkeep");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Mind Rot ---------------------------------------------------------------

/// "Target player discards two cards."
#[test]
fn mind_rot_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &MIND_ROT, vec![Target::Player(P1)]));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![bear, swamp]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

// ----- Mind Shatter -----------------------------------------------------------

/// "Target player discards X cards at random."
#[test]
fn mind_shatter_discards_x_at_random() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SHATTER])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_SHATTER,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "nobody chooses");
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

// ----- Mind Slash -------------------------------------------------------------

/// "{B}, Sacrifice a creature: Target opponent reveals their hand. You
/// choose a card from it. That player discards that card. Activate only as
/// a sorcery."
#[test]
fn mind_slash_sacrifices_for_a_chosen_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_SLASH, BEAR_CUB])
        .hand(P1, &[SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let slash = bf(&s, P0, &MIND_SLASH);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            slash,
            0,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Mind Sludge ------------------------------------------------------------

/// "Target player discards a card for each Swamp you control."
#[test]
fn mind_sludge_discards_one_per_swamp() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SLUDGE])
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &MIND_SLUDGE, vec![Target::Player(P1)]));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![bear, forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Mind Twist -------------------------------------------------------------

/// "Target player discards X cards at random."
#[test]
fn mind_twist_discards_x_at_random() {
    let s = Scenario::new()
        .hand(P0, &[MIND_TWIST])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_TWIST,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Mind Warp --------------------------------------------------------------

/// "Look at target player's hand and choose X cards from it. That player
/// discards those cards."
#[test]
fn mind_warp_discards_x_chosen_cards() {
    let s = Scenario::new()
        .hand(P0, &[MIND_WARP])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_WARP,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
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
        "exactly X"
    );
    let s = choose(&s, P0, vec![bear, angel]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(s.find_in_hand(P1, &SWAMP).is_some());
}

// ----- Mindslicer -------------------------------------------------------------

/// "When this creature dies, each player discards their hand."
#[test]
fn mindslicer_empties_every_hand_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SWAMP])
        .battlefield(P0, &[MINDSLICER])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let slicer = bf(&s, P0, &MINDSLICER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slicer)],
        Payment::from_pool().with_pool(vec![0]),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slicer)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &MINDSLICER));
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P1).hand.is_empty());
}

// ----- Mindstab Thrull --------------------------------------------------------

/// "Whenever this creature attacks and isn't blocked, you may sacrifice it.
/// If you do, defending player discards three cards."
#[test]
fn mindstab_thrull_trades_itself_for_three_discards() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[MINDSTAB_THRULL])
            .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
            .build();
        let thrull = bf(&s, P0, &MINDSTAB_THRULL);
        let s = advance_until(&attack_with(&s, &[thrull]), |s| !s.stack.is_empty());
        (resolve_top(&s), thrull)
    };
    let (s, _) = setup();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &MINDSTAB_THRULL).is_some());
    assert_eq!(declined.player(P1).hand.len(), 4);
    let (s, thrull) = setup();
    let s = choose(&s, P0, vec![thrull]);
    assert!(in_graveyard(&s, P0, &MINDSTAB_THRULL));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![bear, angel, swamp]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Minotaur Abomination ---------------------------------------------------

#[test]
fn minotaur_abomination_is_a_four_six_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_ABOMINATION])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &MINOTAUR_ABOMINATION)), (4, 6));
}

// ----- Mischievous Poltergeist ------------------------------------------------

/// "Flying. Pay 1 life: Regenerate this creature."
#[test]
fn mischievous_poltergeist_regenerates_for_a_life() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MISCHIEVOUS_POLTERGEIST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ghost = bf(&s, P0, &MISCHIEVOUS_POLTERGEIST);
    assert!(s.has_keyword(ghost, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, ghost, 1, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(ghost)]));
    assert!(
        s.find_on_battlefield(P0, &MISCHIEVOUS_POLTERGEIST)
            .is_some()
    );
    assert!(s.object(ghost).unwrap().tapped);
}

// ----- Phyrexian Rager --------------------------------------------------------

/// "When this creature enters, you draw a card and you lose 1 life."
#[test]
fn phyrexian_rager_draws_for_a_life() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_RAGER])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &PHYREXIAN_RAGER, vec![])));
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).life, 19);
}

// ----- Pit Scorpion -----------------------------------------------------------

/// "Whenever this creature deals damage to a player, that player gets a
/// poison counter."
#[test]
fn pit_scorpion_poisons_the_player_it_damages() {
    let s = Scenario::new().battlefield(P0, &[PIT_SCORPION]).build();
    let scorpion = bf(&s, P0, &PIT_SCORPION);
    let s = resolve_top(&hit_unblocked(&s, scorpion));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).poison(), 1);
}

// ----- Plague Beetle ----------------------------------------------------------

#[test]
fn plague_beetle_has_swampwalk() {
    let s = Scenario::new().battlefield(P0, &[PLAGUE_BEETLE]).build();
    let beetle = bf(&s, P0, &PLAGUE_BEETLE);
    assert!(s.has_keyword(beetle, Keyword::Swampwalk));
    assert_eq!(pt(&s, beetle), (1, 1));
}

// ----- Plague Mare ------------------------------------------------------------

/// "When this creature enters, creatures your opponents control get -1/-1
/// until end of turn."
#[test]
fn plague_mare_weakens_the_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_MARE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&resolve_top(&cast_pool(&s, &PLAGUE_MARE, vec![])));
    assert_eq!(pt(&s, angel), (3, 3));
    assert_eq!(pt(&s, bear), (2, 2), "yours are spared");
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// "This creature can't be blocked by white creatures."
#[test]
fn plague_mare_cant_be_blocked_by_white_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_MARE])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let mare = bf(&s, P0, &PLAGUE_MARE);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack_with(&s, &[mare]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: mare,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(lions).is_err(), "white can't block it");
    assert!(block_with(bear).is_ok(), "green can");
}

// ----- Plague Rats ------------------------------------------------------------

/// "Plague Rats's power and toughness are each equal to the number of
/// creatures named Plague Rats on the battlefield."
#[test]
fn plague_rats_count_every_plague_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_RATS, PLAGUE_RATS])
        .battlefield(P1, &[PLAGUE_RATS, RELENTLESS_RATS])
        .build();
    let theirs = bf(&s, P1, &PLAGUE_RATS);
    assert_eq!(pt(&s, theirs), (3, 3));
    let alone = Scenario::new().battlefield(P0, &[PLAGUE_RATS]).build();
    assert_eq!(pt(&alone, bf(&alone, P0, &PLAGUE_RATS)), (1, 1));
}

// ----- Plague Wind ------------------------------------------------------------

/// "Destroy all creatures you don't control. They can't be regenerated."
#[test]
fn plague_wind_destroys_only_the_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_WIND])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, DRUDGE_SKELETONS, SWAMP])
        .mana(P0, ManaType::Black, 9)
        .build();
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let swamp = bf(&s, P1, &SWAMP);
    let s = act(&cast_pool(&s, &PLAGUE_WIND, vec![]), GameAction::pass(P0));
    // P1 shields the Skeletons in response; the shield can't be used.
    let s = resolve_top(
        &activate(
            &s,
            P1,
            skeletons,
            ability_index(&s, skeletons, "Regenerate"),
            vec![],
            Payment::tap(&[swamp]),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(in_graveyard(&s, P1, &DRUDGE_SKELETONS));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Pox --------------------------------------------------------------------

/// "Each player loses a third of their life, then discards a third of the
/// cards in their hand, then sacrifices a third of the creatures they
/// control of their choice, then sacrifices a third of the lands they
/// control of their choice. Round up each time." Each number is the
/// player's own; each part is every player's at once (rule 101.4).
#[test]
fn pox_takes_a_third_of_everything_rounded_up() {
    let s = Scenario::new()
        .hand(P0, &[POX])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB, SWAMP])
        .battlefield(P0, &[BEAR_CUB, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST])
        .life(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &POX, vec![]));
    assert_eq!(s.player(P0).life, 13, "20 - 7");
    assert_eq!(s.player(P1).life, 6, "10 - 4");
    // P1 discards two of four.
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![forest, island]);
    assert_eq!(s.player(P1).hand.len(), 2);
    // Each sacrifices their only creature; then P0 its Swamp, and P1 two
    // of four lands, the Swamp waiting for P1's choice.
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(s.find_on_battlefield(P0, &SWAMP).is_some());
    let lands: Vec<ObjectId> = s.permanents_controlled_by(P1).into_iter().take(2).collect();
    let s = choose(&s, P1, lands);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert!(in_graveyard(&s, P0, &SWAMP));
}

// ----- Priest of the Blood Rite -----------------------------------------------

/// "When this creature enters, create a 5/5 black Demon creature token with
/// flying."
#[test]
fn priest_of_the_blood_rite_makes_a_demon() {
    let s = Scenario::new()
        .hand(P0, &[PRIEST_OF_THE_BLOOD_RITE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(
        &s,
        &PRIEST_OF_THE_BLOOD_RITE,
        vec![],
    )));
    let demon = s
        .find_on_battlefield_named(P0, "Demon Token")
        .expect("a Demon token");
    assert_eq!(pt(&s, demon), (5, 5));
    assert!(s.has_keyword(demon, Keyword::Flying));
}

/// "At the beginning of your upkeep, you lose 2 life."
#[test]
fn priest_of_the_blood_rite_costs_two_life_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PRIEST_OF_THE_BLOOD_RITE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Primeval Shambler ------------------------------------------------------

/// "{B}: This creature gets +1/+1 until end of turn."
#[test]
fn primeval_shambler_pumps_for_b() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMEVAL_SHAMBLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let shambler = bf(&s, P0, &PRIMEVAL_SHAMBLER);
    let s = resolve_top(&activate(&s, P0, shambler, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shambler), (4, 4));
}

// ----- Public Execution -------------------------------------------------------

/// "Destroy target creature an opponent controls. Each other creature that
/// player controls gets -2/-0 until end of turn."
#[test]
fn public_execution_destroys_and_weakens_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[PUBLIC_EXECUTION])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &PUBLIC_EXECUTION,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&cast_pool(
        &s,
        &PUBLIC_EXECUTION,
        vec![Target::Object(bear)],
    ));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(pt(&s, angel), (2, 4));
    assert_eq!(pt(&s, lions), (2, 1));
}

// ----- Python -----------------------------------------------------------------

#[test]
fn python_is_a_three_two_snake() {
    let s = Scenario::new().battlefield(P0, &[PYTHON]).build();
    assert_eq!(pt(&s, bf(&s, P0, &PYTHON)), (3, 2));
}

// ----- Quag Sickness ----------------------------------------------------------

/// "Enchanted creature gets -1/-1 for each Swamp you control."
#[test]
fn quag_sickness_shrinks_by_your_swamps() {
    let s = Scenario::new()
        .hand(P0, &[QUAG_SICKNESS])
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &QUAG_SICKNESS, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (2, 2), "only your two Swamps count");
}

// ----- Rabid Bloodsucker ------------------------------------------------------

/// "Flying. When this creature enters, each player loses 2 life."
#[test]
fn rabid_bloodsucker_costs_everyone_two_life() {
    let s = Scenario::new()
        .hand(P0, &[RABID_BLOODSUCKER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &RABID_BLOODSUCKER, vec![])));
    assert!(s.has_keyword(bf(&s, P0, &RABID_BLOODSUCKER), Keyword::Flying));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Rag Man ----------------------------------------------------------------

/// "{B}{B}{B}, {T}: Target opponent reveals their hand and discards a
/// creature card at random. Activate only during your turn."
#[test]
fn rag_man_discards_a_creature_card_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[RAG_MAN])
        .hand(P1, &[SWAMP, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rag = bf(&s, P0, &RAG_MAN);
    let index = ability_index(&s, rag, "discards a creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rag,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &BEAR_CUB), "the only creature card");
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn rag_man_activates_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RAG_MAN])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rag = bf(&s, P0, &RAG_MAN);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    let index = ability_index(&s, rag, "discards a creature card");
    assert!(
        activate(
            &s,
            P0,
            rag,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Rain of Tears ----------------------------------------------------------

/// "Destroy target land."
#[test]
fn rain_of_tears_destroys_a_land() {
    let s = Scenario::new()
        .hand(P0, &[RAIN_OF_TEARS])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &RAIN_OF_TEARS,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(&s, &RAIN_OF_TEARS, vec![Target::Object(forest)]));
    assert!(in_graveyard(&s, P1, &FOREST));
}

// ----- Raise Dead -------------------------------------------------------------

/// "Return target creature card from your graveyard to your hand."
#[test]
fn raise_dead_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_DEAD])
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAISE_DEAD,
            vec![Target::Object(swamp)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(&s, &RAISE_DEAD, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

// ----- Ravenous Harpy ---------------------------------------------------------

/// "Flying. {1}, Sacrifice another creature: Put a +1/+1 counter on this
/// creature."
#[test]
fn ravenous_harpy_eats_another_creature_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_HARPY, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let harpy = bf(&s, P0, &RAVENOUS_HARPY);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(harpy, Keyword::Flying));
    let index = ability_index(&s, harpy, "Sacrifice another creature");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, harpy, index, vec![], sacrificing(harpy)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, harpy, index, vec![], sacrificing(bear)).unwrap());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, harpy), (2, 3));
}

// ----- Ravenous Rats ----------------------------------------------------------

/// "When this creature enters, target opponent discards a card."
#[test]
fn ravenous_rats_make_the_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_RATS])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &RAVENOUS_RATS, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Razortooth Rats --------------------------------------------------------

#[test]
fn razortooth_rats_have_fear() {
    let s = Scenario::new().battlefield(P0, &[RAZORTOOTH_RATS]).build();
    let rats = bf(&s, P0, &RAZORTOOTH_RATS);
    assert!(s.has_keyword(rats, Keyword::Fear));
    assert_eq!(pt(&s, rats), (2, 1));
}

// ----- Read the Bones ---------------------------------------------------------

/// "Scry 2, then draw two cards. You lose 2 life."
#[test]
fn read_the_bones_scries_draws_two_and_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[READ_THE_BONES])
        .library(P0, &[SWAMP, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &READ_THE_BONES, vec![]));
    let swamp = s.player(P0).library[0];
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.last(), Some(&swamp));
    assert_eq!(s.player(P0).life, 18);
}

// ----- Reave Soul -------------------------------------------------------------

/// "Destroy target creature with power 3 or less."
#[test]
fn reave_soul_destroys_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[REAVE_SOUL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &REAVE_SOUL,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "power 4"
    );
    let s = resolve_top(&cast_pool(&s, &REAVE_SOUL, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Recover ----------------------------------------------------------------

/// "Return target creature card from your graveyard to your hand. Draw a
/// card."
#[test]
fn recover_returns_a_creature_card_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[RECOVER])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &RECOVER, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

// ----- Relentless Rats --------------------------------------------------------

/// "This creature gets +1/+1 for each other creature on the battlefield
/// named Relentless Rats."
#[test]
fn relentless_rats_grow_with_other_relentless_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[RELENTLESS_RATS, RELENTLESS_RATS])
        .battlefield(P1, &[RELENTLESS_RATS, PLAGUE_RATS])
        .build();
    let theirs = bf(&s, P1, &RELENTLESS_RATS);
    assert_eq!(pt(&s, theirs), (4, 4));
    let alone = Scenario::new().battlefield(P0, &[RELENTLESS_RATS]).build();
    assert_eq!(pt(&alone, bf(&alone, P0, &RELENTLESS_RATS)), (2, 2));
}

// ----- Reprocess --------------------------------------------------------------

/// "Sacrifice any number of artifacts, creatures, and/or lands. Draw a card
/// for each permanent sacrificed this way."
#[test]
fn reprocess_draws_for_each_sacrificed_permanent() {
    let s = Scenario::new()
        .hand(P0, &[REPROCESS])
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER, SWAMP, SAVANNAH_LIONS])
        .library(P0, &[FOREST, ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let swamp = bf(&s, P0, &SWAMP);
    let s = resolve_top(&cast_pool(&s, &REPROCESS, vec![]));
    let s = choose(&s, P0, vec![bear, thopter, swamp]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P0, &ORNITHOPTER));
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Returned Centaur -------------------------------------------------------

/// "When this creature enters, target player mills four cards."
#[test]
fn returned_centaur_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[RETURNED_CENTAUR])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &RETURNED_CENTAUR, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 2);
}

// ----- Revenant ---------------------------------------------------------------

/// "Flying. Revenant's power and toughness are each equal to the number of
/// creature cards in your graveyard."
#[test]
fn revenant_counts_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[REVENANT])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SAVANNAH_LIONS, SWAMP])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let revenant = bf(&s, P0, &REVENANT);
    assert!(s.has_keyword(revenant, Keyword::Flying));
    assert_eq!(pt(&s, revenant), (3, 3));
}

// ----- Rise Again -------------------------------------------------------------

/// "Return target creature card from your graveyard to the battlefield."
#[test]
fn rise_again_reanimates_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[RISE_AGAIN])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_pool(&s, &RISE_AGAIN, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

// ----- Rotfeaster Maggot ------------------------------------------------------

/// "When this creature enters, exile target creature card from a graveyard.
/// You gain life equal to that card's toughness."
#[test]
fn rotfeaster_maggot_eats_a_creature_card_for_its_toughness() {
    let s = Scenario::new()
        .hand(P0, &[ROTFEASTER_MAGGOT])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &ROTFEASTER_MAGGOT, vec![]));
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(!in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 24);
}

// ----- Rotting Legion ---------------------------------------------------------

/// "This creature enters tapped."
#[test]
fn rotting_legion_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ROTTING_LEGION])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &ROTTING_LEGION, vec![]));
    let legion = bf(&s, P0, &ROTTING_LEGION);
    assert!(s.object(legion).unwrap().tapped);
    assert_eq!(pt(&s, legion), (4, 5));
}

// ----- Rotting Regisaur -------------------------------------------------------

/// "At the beginning of your upkeep, discard a card."
#[test]
fn rotting_regisaur_discards_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ROTTING_REGISAUR])
        .hand(P0, &[SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &ROTTING_REGISAUR)), (7, 6));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &SWAMP));
}

// ----- Royal Assassin ---------------------------------------------------------

/// "{T}: Destroy target tapped creature."
#[test]
fn royal_assassin_destroys_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ROYAL_ASSASSIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let assassin = bf(&s, P0, &ROYAL_ASSASSIN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            assassin,
            0,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err(),
        "untapped"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assassin,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Sacrifice --------------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Add an
/// amount of {B} equal to the sacrificed creature's mana value."
#[test]
fn sacrifice_turns_a_creature_into_black_mana() {
    let s = Scenario::new()
        .hand(P0, &[SACRIFICE])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SACRIFICE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(angel)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 5);
}

// ----- Sanctum of Stone Fangs -------------------------------------------------

/// "At the beginning of your first main phase, each opponent loses X life
/// and you gain X life, where X is the number of Shrines you control."
#[test]
fn sanctum_of_stone_fangs_drains_per_shrine() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SANCTUM_OF_STONE_FANGS, SANCTUM_OF_TRANQUIL_LIGHT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Sanguine Bond ----------------------------------------------------------

/// "Whenever you gain life, target opponent loses that much life."
#[test]
fn sanguine_bond_turns_life_gain_into_life_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINE_BOND])
        .card_in_hand(P0, gain_two())
        .build();
    let gain = s.find_in_hand_named(P0, "Test Gain").unwrap();
    let s = resolve_top(&cast_from(&s, P0, gain, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Sanitarium Skeleton ----------------------------------------------------

/// "{2}{B}: Return this card from your graveyard to your hand."
#[test]
fn sanitarium_skeleton_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SANITARIUM_SKELETON])
        .mana(P0, ManaType::Black, 3)
        .build();
    let skeleton = s.find_in_graveyard(P0, &SANITARIUM_SKELETON).unwrap();
    let s = resolve_top(&activate(&s, P0, skeleton, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SANITARIUM_SKELETON).is_some());
}

// ----- Savage Gorger ----------------------------------------------------------

/// "Flying. At the beginning of your end step, if an opponent lost life this
/// turn, put a +1/+1 counter on this creature."
#[test]
fn savage_gorger_grows_if_an_opponent_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVAGE_GORGER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gorger = bf(&s, P0, &SAVAGE_GORGER);
    assert!(s.has_keyword(gorger, Keyword::Flying));
    let quiet = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty(), "no life lost: no trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, gorger), (2, 2));
}

// ----- Scathe Zombies ---------------------------------------------------------

#[test]
fn scathe_zombies_is_a_two_two_zombie() {
    let s = Scenario::new().battlefield(P0, &[SCATHE_ZOMBIES]).build();
    assert_eq!(pt(&s, bf(&s, P0, &SCATHE_ZOMBIES)), (2, 2));
}

// ----- Scavenging Ghoul -------------------------------------------------------

/// "At the beginning of each end step, put a corpse counter on this
/// creature for each creature that died this turn. Remove a corpse counter
/// from this creature: Regenerate this creature."
#[test]
fn scavenging_ghoul_collects_corpses_and_regenerates_with_them() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGING_GHOUL])
        .creatures_died_this_turn(2)
        .build();
    let ghoul = bf(&s, P0, &SCAVENGING_GHOUL);
    let corpse = CounterKind::Named("corpse".into());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.object(ghoul).unwrap().counter(&corpse), 2);
    let index = ability_index(&s, ghoul, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ghoul, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(ghoul).unwrap().counter(&corpse), 1);
}

// ----- Scheming Symmetry ------------------------------------------------------

/// "Choose two target players. Each of them searches their library for a
/// card, then shuffles and puts that card on top."
#[test]
fn scheming_symmetry_lets_both_players_tutor_to_the_top() {
    let s = Scenario::new()
        .hand(P0, &[SCHEMING_SYMMETRY])
        .library(P0, &[SWAMP, FOREST, ISLAND])
        .library(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &SCHEMING_SYMMETRY,
            vec![Target::Player(P0), Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "two different players"
    );
    let s = resolve_top(&cast_pool(
        &s,
        &SCHEMING_SYMMETRY,
        vec![Target::Player(P0), Target::Player(P1)],
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let bear = find_in_library(&s, P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    let top0 = s.player(P0).library[0];
    let top1 = s.player(P1).library[0];
    assert_eq!(oracle(&s, top0), ISLAND);
    assert_eq!(oracle(&s, top1), BEAR_CUB);
}

// ----- Sengir Autocrat --------------------------------------------------------

/// "When this creature enters, create three 0/1 black Serf creature tokens.
/// When this creature leaves the battlefield, exile all Serf tokens."
#[test]
fn sengir_autocrat_brings_serfs_that_leave_with_it() {
    let s = Scenario::new()
        .hand(P0, &[SENGIR_AUTOCRAT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SENGIR_AUTOCRAT,
        vec![],
        Payment::from_pool(),
    )));
    let serfs = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Serf Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(serfs(&s).len(), 3);
    assert_eq!(pt(&s, serfs(&s)[0]), (0, 1));
    let autocrat = bf(&s, P0, &SENGIR_AUTOCRAT);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(autocrat)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(serfs(&s).is_empty());
}

// ----- Sengir Vampire ---------------------------------------------------------

/// "Flying. Whenever a creature dealt damage by this creature this turn
/// dies, put a +1/+1 counter on this creature."
#[test]
fn sengir_vampire_grows_when_its_victim_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SENGIR_VAMPIRE])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let vampire = bf(&s, P0, &SENGIR_VAMPIRE);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    assert!(s.has_keyword(vampire, Keyword::Flying));
    let s = attack_with(&s, &[vampire]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, thopter, vampire);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &ORNITHOPTER));
    assert_eq!(pt(&s, vampire), (5, 5));
}

// ----- Serpent Warrior --------------------------------------------------------

/// "When this creature enters, you lose 3 life."
#[test]
fn serpent_warrior_costs_three_life() {
    let s = Scenario::new()
        .hand(P0, &[SERPENT_WARRIOR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &SERPENT_WARRIOR, vec![])));
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(pt(&s, bf(&s, P0, &SERPENT_WARRIOR)), (3, 3));
}

// ----- Servant of Nefarox -----------------------------------------------------

/// "Exalted."
#[test]
fn servant_of_nefarox_exalts_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[SERVANT_OF_NEFAROX, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack_with(&s, &[bear]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (3, 3));
}

// ----- Sever Soul -------------------------------------------------------------

/// "Destroy target nonblack creature. It can't be regenerated. You gain life
/// equal to its toughness."
#[test]
fn sever_soul_destroys_a_nonblack_creature_for_its_toughness() {
    let s = Scenario::new()
        .hand(P0, &[SEVER_SOUL])
        .battlefield(P1, &[SERRA_ANGEL, PYTHON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let python = bf(&s, P1, &PYTHON);
    assert!(
        try_cast(
            &s,
            P0,
            &SEVER_SOUL,
            vec![Target::Object(python)],
            Payment::from_pool()
        )
        .is_err(),
        "black"
    );
    let s = resolve_top(&cast_pool(&s, &SEVER_SOUL, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 24);
}

// ----- Shadowborn Apostle -----------------------------------------------------

/// "{B}, Sacrifice six creatures named Shadowborn Apostle: Search your
/// library for a Demon creature card, put it onto the battlefield, then
/// shuffle."
#[test]
fn shadowborn_apostles_summon_a_demon() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWBORN_APOSTLE; 6])
        .library(P0, &[SWAMP, SHADOWBORN_DEMON])
        .mana(P0, ManaType::Black, 1)
        .build();
    let apostles = s.permanents_controlled_by(P0);
    assert_eq!(apostles.len(), 6);
    let payment = Payment {
        additional: apostles
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let index = ability_index(&s, apostles[0], "Search your library");
    assert!(
        activate(
            &s,
            P0,
            apostles[0],
            index,
            vec![],
            Payment {
                additional: apostles[..5]
                    .iter()
                    .map(|id| AdditionalCost::Sacrifice(*id))
                    .collect(),
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "six of them"
    );
    let s = resolve_top(&activate(&s, P0, apostles[0], index, vec![], payment).unwrap());
    let demon = find_in_library(&s, P0, &SHADOWBORN_DEMON).unwrap();
    assert_eq!(
        search_candidates(&s),
        vec![demon],
        "only a Demon creature card"
    );
    let s = choose(&s, P0, vec![demon]);
    assert!(s.find_on_battlefield(P0, &SHADOWBORN_DEMON).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 6);
}

// ----- Shadowborn Demon -------------------------------------------------------

/// "Flying. When this creature enters, destroy target non-Demon creature."
#[test]
fn shadowborn_demon_destroys_a_non_demon() {
    let s = Scenario::new()
        .hand(P0, &[SHADOWBORN_DEMON])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &SHADOWBORN_DEMON, vec![]));
    let demon = bf(&s, P0, &SHADOWBORN_DEMON);
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(demon)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Demon"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

/// "At the beginning of your upkeep, if there are fewer than six creature
/// cards in your graveyard, sacrifice a creature."
#[test]
fn shadowborn_demon_demands_a_sacrifice_unless_the_graveyard_is_full() {
    let setup = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SHADOWBORN_DEMON, BEAR_CUB])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        })
    };
    let s = setup(&[BEAR_CUB; 5]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &SHADOWBORN_DEMON).is_some());
    let full = setup(&[BEAR_CUB; 6]);
    assert!(full.stack.is_empty(), "six creature cards: no trigger");
}

// ----- Shadowcloak Vampire ----------------------------------------------------

/// "Pay 2 life: This creature gains flying until end of turn."
#[test]
fn shadowcloak_vampire_buys_flying_with_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWCLOAK_VAMPIRE])
        .build();
    let vampire = bf(&s, P0, &SHADOWCLOAK_VAMPIRE);
    assert!(!s.has_keyword(vampire, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, vampire, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.has_keyword(vampire, Keyword::Flying));
}

// ----- Shadows of the Past ----------------------------------------------------

/// "Whenever a creature dies, scry 1."
#[test]
fn shadows_of_the_past_scries_when_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWS_OF_THE_PAST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SWAMP, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the scry trigger");
    let s = resolve_top(&s);
    let swamp = s.player(P0).library[0];
    let s = choose(&s, P0, vec![swamp]);
    assert_eq!(s.player(P0).library.last(), Some(&swamp));
}

/// "{4}{B}: Each opponent loses 2 life and you gain 2 life. Activate only
/// if there are four or more creature cards in your graveyard."
#[test]
fn shadows_of_the_past_drains_with_four_creature_cards_in_the_graveyard() {
    let setup = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SHADOWS_OF_THE_PAST])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = setup(&[BEAR_CUB, BEAR_CUB, BEAR_CUB, SWAMP]);
    let shadows = bf(&s, P0, &SHADOWS_OF_THE_PAST);
    let index = ability_index(&s, shadows, "Each opponent loses 2 life");
    assert!(activate(&s, P0, shadows, index, vec![], Payment::from_pool()).is_err());
    let s = setup(&[BEAR_CUB; 4]);
    let shadows = bf(&s, P0, &SHADOWS_OF_THE_PAST);
    let s = resolve_top(&activate(&s, P0, shadows, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Shambling Ghoul --------------------------------------------------------

/// "This creature enters tapped."
#[test]
fn shambling_ghoul_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[SHAMBLING_GHOUL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SHAMBLING_GHOUL, vec![]));
    let ghoul = bf(&s, P0, &SHAMBLING_GHOUL);
    assert!(s.object(ghoul).unwrap().tapped);
    assert_eq!(pt(&s, ghoul), (2, 3));
}

// ----- Shimian Specter --------------------------------------------------------

/// "Whenever this creature deals combat damage to a player, that player
/// reveals their hand. You choose a nonland card from it. Search that
/// player's graveyard, hand, and library for all cards with the same name as
/// that card and exile them. Then that player shuffles."
#[test]
fn shimian_specter_exiles_every_copy_of_a_chosen_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMIAN_SPECTER])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .graveyard(P1, &[BEAR_CUB, SWAMP])
        .library(P1, &[FOREST, BEAR_CUB, SERRA_ANGEL])
        .build();
    let specter = bf(&s, P0, &SHIMIAN_SPECTER);
    assert!(s.has_keyword(specter, Keyword::Flying));
    let s = resolve_top(&hit_unblocked(&s, specter));
    let hand = search_candidates(&s);
    assert_eq!(hand.len(), 2, "the nonland cards in hand");
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let bears = search_candidates(&s);
    assert_eq!(
        bears.len(),
        2,
        "hand and library; the graveyard copy is exiled"
    );
    let s = choose(&s, P0, bears);
    let exiled_bears = s
        .exile
        .iter()
        .filter(|id| oracle(&s, **id) == BEAR_CUB)
        .count();
    assert_eq!(exiled_bears, 3);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Ruling: the graveyard is a public zone, so every card with the chosen
/// name there must be exiled; finding them in the hand and library is
/// optional. Only the damaged player's cards are searched.
#[test]
fn shimian_specter_must_exile_graveyard_copies_but_may_leave_the_rest() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMIAN_SPECTER])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB, BEAR_CUB])
        .graveyard(P0, &[BEAR_CUB])
        .library(P1, &[FOREST, BEAR_CUB])
        .build();
    let specter = bf(&s, P0, &SHIMIAN_SPECTER);
    let s = resolve_top(&hit_unblocked(&s, specter));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(search_candidates(&s).len(), 2, "hand and library only");
    let s = choose(&s, P0, vec![]);
    let exiled = s
        .exile
        .iter()
        .filter(|id| oracle(&s, **id) == BEAR_CUB)
        .count();
    assert_eq!(exiled, 2, "both graveyard copies, nothing else");
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(
        in_graveyard(&s, P0, &BEAR_CUB),
        "not the Specter's controller's"
    );
}

// ----- Thought Distortion -----------------------------------------------------

/// "Target opponent reveals their hand. Exile all noncreature, nonland cards
/// from that player's hand and graveyard."
#[test]
fn thought_distortion_exiles_noncreature_nonland_cards_from_hand_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_DISTORTION])
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .graveyard(P1, &[DARK_RITUAL, SAVANNAH_LIONS])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast_pool(
        &s,
        &THOUGHT_DISTORTION,
        vec![Target::Player(P1)],
    ));
    let exiled: Vec<OracleId> = s.exile.iter().map(|&id| oracle(&s, id)).collect();
    assert_eq!(exiled.len(), 2);
    assert!(exiled.contains(&LIGHTNING_BOLT) && exiled.contains(&DARK_RITUAL));
    assert_eq!(s.player(P1).hand.len(), 2, "the creature and the land stay");
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(in_graveyard(&s, P0, &SHOCK), "only that player's cards");
}

// ----- Thrull Retainer --------------------------------------------------------

/// "Enchanted creature gets +1/+1. Sacrifice this Aura: Regenerate enchanted
/// creature."
#[test]
fn thrull_retainer_pumps_and_sacrifices_itself_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THRULL_RETAINER, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let retainer = bf(&s, P0, &THRULL_RETAINER);
    assert_eq!(pt(&s, bear), (3, 3));
    let index = ability_index(&s, retainer, "Regenerate");
    let s = resolve_top(&activate(&s, P0, retainer, index, vec![], Payment::default()).unwrap());
    assert!(in_graveyard(&s, P0, &THRULL_RETAINER));
    assert_eq!(pt(&s, bear), (2, 2));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped, "regenerated");
    assert!(!in_graveyard(&s, P0, &BEAR_CUB));
}

// ----- Thrull Surgeon ---------------------------------------------------------

/// "{1}{B}, Sacrifice this creature: Look at target player's hand and choose
/// a card from it. That player discards that card. Activate only as a
/// sorcery."
#[test]
fn thrull_surgeon_makes_target_player_discard_the_chosen_card() {
    let s = Scenario::new()
        .battlefield(P0, &[THRULL_SURGEON])
        .hand(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let surgeon = bf(&s, P0, &THRULL_SURGEON);
    let s = activate(
        &s,
        P0,
        surgeon,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        in_graveyard(&s, P0, &THRULL_SURGEON),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Thrull Surgeon can't be activated while a spell is on the stack.
#[test]
fn thrull_surgeon_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[THRULL_SURGEON])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let surgeon = bf(&s, P0, &THRULL_SURGEON);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool().with_pool(vec![2]),
    );
    assert!(
        activate(
            &s,
            P0,
            surgeon,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Touch of Moonglove -----------------------------------------------------

/// "Target creature you control gets +1/+0 and gains deathtouch until end
/// of turn. Whenever a creature dealt damage by that creature dies this
/// turn, its controller loses 2 life."
#[test]
fn touch_of_moonglove_punishes_the_controller_of_each_creature_it_kills() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .battlefield(P1, &[SERRA_ANGEL, BIRDS_OF_PARADISE])
        .hand(P0, &[TOUCH_OF_MOONGLOVE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sorcerer = bf(&s, P0, &PRODIGAL_SORCERER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let birds = bf(&s, P1, &BIRDS_OF_PARADISE);
    let s = resolve_top(&cast_pool(
        &s,
        &TOUCH_OF_MOONGLOVE,
        vec![Target::Object(sorcerer)],
    ));
    assert_eq!(pt(&s, sorcerer), (2, 1));
    assert!(s.has_keyword(sorcerer, Keyword::Deathtouch));
    // A creature it didn't damage dies: no life lost.
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(birds)]));
    assert!(s.stack.is_empty());
    // One deathtouch ping kills the Angel; its controller loses 2.
    let i = ability_index(&s, sorcerer, "damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sorcerer,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Tormented Soul ---------------------------------------------------------

/// "This creature can't block and can't be blocked."
#[test]
fn tormented_soul_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[TORMENTED_SOUL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let soul = bf(&s, P0, &TORMENTED_SOUL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack_with(&s, &[soul]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_block_one(&s, P1, bear, soul).is_err());
}

#[test]
fn tormented_soul_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TORMENTED_SOUL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let soul = bf(&s, P0, &TORMENTED_SOUL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_block_one(&s, P0, soul, bear).is_err());
}

/// Declares a single block, returning the result.
fn try_block_one(
    s: &GameState,
    player: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(player, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

// ----- Tormented Thoughts -----------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Target
/// player discards a number of cards equal to the sacrificed creature's
/// power."
#[test]
fn tormented_thoughts_discards_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TORMENTED_THOUGHTS])
        .hand(P1, &[FOREST, PLAINS, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORMENTED_THOUGHTS,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1, "two discarded for power 2");
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

// ----- Torture ----------------------------------------------------------------

/// "{1}{B}: Put a -1/-1 counter on enchanted creature."
#[test]
fn torture_puts_minus_counters_on_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &TORTURE, P1, &BEAR_CUB)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let torture = bf(&s, P0, &TORTURE);
    let index = ability_index(&s, torture, "-1/-1 counter");
    let s = resolve_top(&activate(&s, P0, torture, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bear), (1, 1));
}

// ----- Touch of Death ---------------------------------------------------------

/// "Touch of Death deals 1 damage to target player or planeswalker. You gain
/// 1 life. Draw a card at the beginning of the next turn's upkeep."
#[test]
fn touch_of_death_drains_one_and_draws_at_the_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[TOUCH_OF_DEATH])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &TOUCH_OF_DEATH, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Two-Headed Zombie ------------------------------------------------------

#[test]
fn two_headed_zombie_has_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[TWO_HEADED_ZOMBIE])
        .build();
    let zombie = bf(&s, P0, &TWO_HEADED_ZOMBIE);
    assert_eq!(pt(&s, zombie), (4, 2));
    assert!(s.has_keyword(zombie, Keyword::Menace));
}

// ----- Typhoid Rats -----------------------------------------------------------

#[test]
fn typhoid_rats_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[TYPHOID_RATS]).build();
    assert!(s.has_keyword(bf(&s, P0, &TYPHOID_RATS), Keyword::Deathtouch));
}

// ----- Ulcerate ---------------------------------------------------------------

/// "Target creature gets -3/-3 until end of turn. You lose 3 life."
#[test]
fn ulcerate_shrinks_the_creature_and_costs_three_life() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ULCERATE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ULCERATE, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 17);
}

// ----- Uncle Istvan -----------------------------------------------------------

/// "Prevent all damage that would be dealt to this creature by creatures."
#[test]
fn uncle_istvan_takes_no_damage_from_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UNCLE_ISTVAN])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let istvan = bf(&s, P0, &UNCLE_ISTVAN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, istvan, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(istvan).unwrap().damage, 0);
    assert!(bf(&s, P0, &UNCLE_ISTVAN) == istvan);
}

/// Damage from a noncreature source isn't prevented.
#[test]
fn uncle_istvan_is_dealt_damage_by_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[UNCLE_ISTVAN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let istvan = bf(&s, P0, &UNCLE_ISTVAN);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(istvan)],
    ));
    assert!(in_graveyard(&s, P0, &UNCLE_ISTVAN));
}

// ----- Undead Minotaur --------------------------------------------------------

#[test]
fn undead_minotaur_is_a_two_three_zombie_minotaur() {
    let s = Scenario::new().battlefield(P0, &[UNDEAD_MINOTAUR]).build();
    assert_eq!(pt(&s, bf(&s, P0, &UNDEAD_MINOTAUR)), (2, 3));
}

// ----- Undead Servant ---------------------------------------------------------

/// "When this creature enters, create a 2/2 black Zombie creature token for
/// each card named Undead Servant in your graveyard."
#[test]
fn undead_servant_makes_a_zombie_per_servant_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[UNDEAD_SERVANT])
        .graveyard(P0, &[UNDEAD_SERVANT, UNDEAD_SERVANT, BEAR_CUB])
        .graveyard(P1, &[UNDEAD_SERVANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &UNDEAD_SERVANT, vec![])));
    let zombies = s
        .battlefield
        .iter()
        .filter(|&&id| s.object(id).unwrap().card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 2);
}

// ----- Underworld Dreams ------------------------------------------------------

/// "Whenever an opponent draws a card, this enchantment deals 1 damage to
/// that player."
#[test]
fn underworld_dreams_pings_an_opponent_who_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[UNDERWORLD_DREAMS])
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Unholy Hunger ----------------------------------------------------------

/// "Destroy target creature. Spell mastery — If there are two or more instant
/// and/or sorcery cards in your graveyard, you gain 2 life."
#[test]
fn unholy_hunger_destroys_and_gains_life_with_spell_mastery() {
    for mastery in [false, true] {
        let graveyard: &[OracleId] = if mastery {
            &[LIGHTNING_BOLT, SHOCK]
        } else {
            &[LIGHTNING_BOLT]
        };
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[UNHOLY_HUNGER])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Black, 5)
            .build();
        let bear = bf(&s, P1, &BEAR_CUB);
        let s = resolve_top(&cast_pool(&s, &UNHOLY_HUNGER, vec![Target::Object(bear)]));
        assert!(in_graveyard(&s, P1, &BEAR_CUB));
        assert_eq!(s.player(P0).life, if mastery { 22 } else { 20 });
    }
}

// ----- Unholy Indenture -------------------------------------------------------

/// "When enchanted creature dies, return that card to the battlefield under
/// your control with a +1/+1 counter on it."
#[test]
fn unholy_indenture_steals_the_enchanted_creature_back_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &UNHOLY_INDENTURE, P1, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (3, 3));
    assert_eq!(s.object(bear).unwrap().owner, P1);
}

// ----- Unholy Strength --------------------------------------------------------

#[test]
fn unholy_strength_gives_plus_two_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &UNHOLY_STRENGTH, P0, &BEAR_CUB)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (4, 3));
}

// ----- Unmake the Graves ------------------------------------------------------

/// "Convoke. Return up to two target creature cards from your graveyard to
/// your hand."
#[test]
fn unmake_the_graves_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNMAKE_THE_GRAVES])
        .graveyard(P0, &[SAVANNAH_LIONS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bear = bf(&s, P0, &BEAR_CUB);
    // The Bear pays {1} by convoke.
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNMAKE_THE_GRAVES,
        vec![Target::Object(lions), Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bear])],
            ..Payment::from_pool()
        },
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_graveyard(&s, P0, &SHOCK));
}

// ----- Vampire Aristocrat -----------------------------------------------------

/// "Sacrifice a creature: This creature gets +2/+2 until end of turn."
#[test]
fn vampire_aristocrat_sacrifices_a_creature_for_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_ARISTOCRAT, BEAR_CUB])
        .build();
    let vampire = bf(&s, P0, &VAMPIRE_ARISTOCRAT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vampire,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, vampire), (4, 4));
}

// ----- Vampire Bats -----------------------------------------------------------

/// "Flying. {B}: This creature gets +1/+0 until end of turn. Activate no
/// more than twice each turn."
#[test]
fn vampire_bats_pumps_at_most_twice_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_BATS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bats = bf(&s, P0, &VAMPIRE_BATS);
    assert!(s.has_keyword(bats, Keyword::Flying));
    let i = ability_index(&s, bats, "+1/+0");
    let pump = |s: &GameState| activate(s, P0, bats, i, vec![], Payment::from_pool());
    let s = resolve_top(&pump(&s).unwrap());
    let s = resolve_top(&pump(&s).unwrap());
    assert_eq!(pt(&s, bats), (2, 1));
    assert!(pump(&s).is_err(), "a third time");
}

// ----- Vampire Nocturnus ------------------------------------------------------

/// "As long as the top card of your library is black, this creature and
/// other Vampire creatures you control get +2/+1 and have flying."
#[test]
fn vampire_nocturnus_pumps_vampires_while_the_top_card_is_black() {
    for (top, black) in [(DARK_RITUAL, true), (FOREST, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[VAMPIRE_NOCTURNUS, VAMPIRE_NEONATE, BEAR_CUB])
            .battlefield(P1, &[VAMPIRE_NEONATE])
            .library(P0, &[top])
            .build();
        let nocturnus = bf(&s, P0, &VAMPIRE_NOCTURNUS);
        let neonate = bf(&s, P0, &VAMPIRE_NEONATE);
        let bear = bf(&s, P0, &BEAR_CUB);
        let theirs = bf(&s, P1, &VAMPIRE_NEONATE);
        if black {
            assert_eq!(pt(&s, nocturnus), (5, 4));
            assert_eq!(pt(&s, neonate), (2, 4));
        } else {
            assert_eq!(pt(&s, nocturnus), (3, 3));
            assert_eq!(pt(&s, neonate), (0, 3));
        }
        assert_eq!(s.has_keyword(nocturnus, Keyword::Flying), black);
        assert_eq!(s.has_keyword(neonate, Keyword::Flying), black);
        assert_eq!(pt(&s, bear), (2, 2));
        assert_eq!(pt(&s, theirs), (0, 3));
        assert!(!s.has_keyword(theirs, Keyword::Flying));
    }
}

// ----- Vampire Opportunist ----------------------------------------------------

/// "{6}{B}: Each opponent loses 2 life and you gain 2 life."
#[test]
fn vampire_opportunist_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_OPPORTUNIST])
        .mana(P0, ManaType::Black, 7)
        .build();
    let vampire = bf(&s, P0, &VAMPIRE_OPPORTUNIST);
    let s = resolve_top(&activate(&s, P0, vampire, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Vampire Sovereign ------------------------------------------------------

/// "Flying. When this creature enters, target opponent loses 3 life and you
/// gain 3 life."
#[test]
fn vampire_sovereign_drains_three_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRE_SOVEREIGN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &VAMPIRE_SOVEREIGN, vec![]));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.has_keyword(bf(&s, P0, &VAMPIRE_SOVEREIGN), Keyword::Flying));
}

// ----- Vampire Warlord --------------------------------------------------------

/// "Sacrifice another creature: Regenerate this creature."
#[test]
fn vampire_warlord_sacrifices_another_creature_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_WARLORD, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let warlord = bf(&s, P0, &VAMPIRE_WARLORD);
    let bear = bf(&s, P0, &BEAR_CUB);
    let sacrifice = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, warlord, 0, vec![], sacrifice(warlord)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, warlord, 0, vec![], sacrifice(bear)).unwrap());
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(warlord)],
    ));
    assert!(s.object(warlord).unwrap().tapped, "regenerated");
    assert!(!in_graveyard(&s, P0, &VAMPIRE_WARLORD));
}

// ----- Vampire of the Dire Moon -----------------------------------------------

#[test]
fn vampire_of_the_dire_moon_has_deathtouch_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_OF_THE_DIRE_MOON])
        .build();
    let vampire = bf(&s, P0, &VAMPIRE_OF_THE_DIRE_MOON);
    assert!(s.has_keyword(vampire, Keyword::Deathtouch));
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
}

// ----- Vampiric Spirit --------------------------------------------------------

/// "Flying. When this creature enters, you lose 4 life."
#[test]
fn vampiric_spirit_costs_four_life_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRIC_SPIRIT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &VAMPIRIC_SPIRIT, vec![])));
    assert_eq!(s.player(P0).life, 16);
    assert!(s.has_keyword(bf(&s, P0, &VAMPIRIC_SPIRIT), Keyword::Flying));
}

// ----- Vampiric Tutor ---------------------------------------------------------

/// "Search your library for a card, then shuffle and put that card on top.
/// You lose 2 life."
#[test]
fn vampiric_tutor_puts_the_found_card_on_top() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRIC_TUTOR])
        .library(P0, &[FOREST, SWAMP, BEAR_CUB, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &VAMPIRIC_TUTOR, vec![]));
    let s = choose(&s, P0, vec![bear]);
    let top = s.player(P0).library[0];
    assert_eq!(oracle(&s, top), BEAR_CUB);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Veilborn Ghoul ---------------------------------------------------------

/// "Whenever a Swamp you control enters, you may return this card from your
/// graveyard to your hand."
#[test]
fn veilborn_ghoul_returns_to_hand_when_a_swamp_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[VEILBORN_GHOUL])
        .hand(P0, &[SWAMP])
        .build();
    let s = play_land(&s, P0, &SWAMP);
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &VEILBORN_GHOUL).is_some());
}

/// A land that isn't a Swamp doesn't trigger it.
#[test]
fn veilborn_ghoul_ignores_other_lands() {
    let s = Scenario::new()
        .graveyard(P0, &[VEILBORN_GHOUL])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
}

/// "This creature can't block."
#[test]
fn veilborn_ghoul_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VEILBORN_GHOUL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ghoul = bf(&s, P0, &VEILBORN_GHOUL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_block_one(&s, P0, ghoul, bear).is_err());
}

// ----- Vengeful Pharaoh -------------------------------------------------------

/// "Whenever combat damage is dealt to you or a planeswalker you control, if
/// this card is in your graveyard, destroy target attacking creature, then
/// put this card on top of your library." Once for each recipient dealt
/// damage at the same time: the second trigger finds the card gone.
#[test]
fn vengeful_pharaoh_triggers_once_per_recipient_but_only_the_first_does_anything() {
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[VENGEFUL_PHARAOH])
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let ajani = bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE);
    let cub = bf(&s, P1, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attackers = vec![
        AttackDeclaration {
            attacker: cub,
            target: AttackTarget::Planeswalker(ajani),
        },
        AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Player(P0),
        },
    ];
    let s = act(&s, GameAction::declare_attackers(P1, attackers).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    let mut s = s;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    }
    assert_eq!(s.stack.len(), 2, "once for you, once for the planeswalker");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(
        bf(&s, P1, &BEAR_CUB) == cub,
        "the second trigger did nothing"
    );
    let top = s.player(P0).library[0];
    assert_eq!(oracle(&s, top), VENGEFUL_PHARAOH);
}

/// On the battlefield it's a 5/4 deathtoucher; the ability does nothing
/// from there.
#[test]
fn vengeful_pharaoh_on_the_battlefield_doesnt_trigger() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VENGEFUL_PHARAOH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let pharaoh = bf(&s, P0, &VENGEFUL_PHARAOH);
    assert!(s.has_keyword(pharaoh, Keyword::Deathtouch));
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).life, 18);
}

// ----- Vengeful Warchief ------------------------------------------------------

/// "Whenever you lose life for the first time each turn, put a +1/+1 counter
/// on this creature."
#[test]
fn vengeful_warchief_grows_the_first_time_you_lose_life_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_WARCHIEF])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let warchief = bf(&s, P0, &VENGEFUL_WARCHIEF);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, warchief), (5, 5));
    let s = resolve_top(&cast_pool(&s, &SHOCK, vec![Target::Player(P0)]));
    assert!(s.stack.is_empty(), "only the first time");
    assert_eq!(pt(&s, warchief), (5, 5));
}

// ----- Vicious Hunger ---------------------------------------------------------

/// "Vicious Hunger deals 2 damage to target creature and you gain 2 life."
#[test]
fn vicious_hunger_deals_two_and_gains_two() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[VICIOUS_HUNGER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &VICIOUS_HUNGER, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Vile Rebirth -----------------------------------------------------------

/// "Exile target creature card from a graveyard. Create a 2/2 black Zombie
/// creature token."
#[test]
fn vile_rebirth_exiles_a_creature_card_and_makes_a_zombie() {
    let s = Scenario::new()
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[VILE_REBIRTH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_pool(&s, &VILE_REBIRTH, vec![Target::Object(bear)]));
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.exile.len(), 1);
    let zombie = s.battlefield[0];
    assert_eq!(s.object(zombie).unwrap().card.name, "Zombie Token");
    assert_eq!(pt(&s, zombie), (2, 2));
}

// ----- Vilis, Broker of Blood -------------------------------------------------

/// "{B}, Pay 2 life: Target creature gets -1/-1 until end of turn. Whenever
/// you lose life, draw that many cards."
#[test]
fn vilis_draws_for_the_life_it_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[VILIS_BROKER_OF_BLOOD])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let vilis = bf(&s, P0, &VILIS_BROKER_OF_BLOOD);
    let bear = bf(&s, P1, &BEAR_CUB);
    let index = ability_index(&s, vilis, "Pay 2 life");
    let s = activate(
        &s,
        P0,
        vilis,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.stack.len(), 2, "the ability and the life-loss trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "two life lost, two cards");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bear), (1, 1));
}

// ----- Village Rites ----------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice a creature. Draw two
/// cards."
#[test]
fn village_rites_sacrifices_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VILLAGE_RITES])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &VILLAGE_RITES, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &VILLAGE_RITES,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Viscera Seer -----------------------------------------------------------

/// "Sacrifice a creature: Scry 1."
#[test]
fn viscera_seer_sacrifices_a_creature_to_scry() {
    let s = Scenario::new()
        .battlefield(P0, &[VISCERA_SEER, BEAR_CUB])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let seer = bf(&s, P0, &VISCERA_SEER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seer,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(oracle(&s, s.player(P0).library[0]), SWAMP);
    assert_eq!(oracle(&s, s.player(P0).library[1]), FOREST);
}

// ----- Vito, Thorn of the Dusk Rose -------------------------------------------

/// "Whenever you gain life, target opponent loses that much life."
#[test]
fn vito_makes_an_opponent_lose_the_life_you_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[VITO_THORN_OF_THE_DUSK_ROSE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[VICIOUS_HUNGER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &VICIOUS_HUNGER, vec![Target::Object(bear)]));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

/// "{3}{B}{B}: Creatures you control gain lifelink until end of turn."
#[test]
fn vito_gives_your_creatures_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VITO_THORN_OF_THE_DUSK_ROSE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let vito = bf(&s, P0, &VITO_THORN_OF_THE_DUSK_ROSE);
    let index = ability_index(&s, vito, "lifelink");
    let s = resolve_top(&activate(&s, P0, vito, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(vito, Keyword::Lifelink));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Lifelink));
    assert!(!s.has_keyword(bf(&s, P1, &SAVANNAH_LIONS), Keyword::Lifelink));
}

// ----- Walking Corpse ---------------------------------------------------------

#[test]
fn walking_corpse_is_a_two_two_zombie() {
    let s = Scenario::new().battlefield(P0, &[WALKING_CORPSE]).build();
    assert_eq!(pt(&s, bf(&s, P0, &WALKING_CORPSE)), (2, 2));
}

// ----- Wall of Bone -----------------------------------------------------------

/// "Defender. {B}: Regenerate this creature."
#[test]
fn wall_of_bone_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_BONE])
        .hand(P0, &[UNHOLY_HUNGER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let wall = bf(&s, P0, &WALL_OF_BONE);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wall,
            ability_index(&s, wall, "Regenerate"),
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_pool(&s, &UNHOLY_HUNGER, vec![Target::Object(wall)]));
    assert!(s.object(wall).unwrap().tapped, "regenerated");
    assert!(!in_graveyard(&s, P0, &WALL_OF_BONE));
}

// ----- Wall of Limbs ----------------------------------------------------------

/// "Whenever you gain life, put a +1/+1 counter on this creature.
/// {5}{B}{B}, Sacrifice this creature: Target player loses X life, where X
/// is this creature's power."
#[test]
fn wall_of_limbs_grows_on_life_gain_and_sacrifices_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_LIMBS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[VICIOUS_HUNGER])
        .mana(P0, ManaType::Black, 9)
        .build();
    let wall = bf(&s, P0, &WALL_OF_LIMBS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VICIOUS_HUNGER,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    assert_eq!(s.stack.len(), 1, "the life-gain trigger");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, wall), (1, 4));
    let index = ability_index(&s, wall, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wall,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &WALL_OF_LIMBS));
    assert_eq!(s.player(P1).life, 19);
}

// ----- Warp Artifact ----------------------------------------------------------

/// "At the beginning of the upkeep of enchanted artifact's controller, this
/// Aura deals 1 damage to that player."
#[test]
fn warp_artifact_pings_the_artifacts_controller_each_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, &[ORNITHOPTER])
        .attached(P0, &WARP_ARTIFACT, P1, &ORNITHOPTER)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Warpath Ghoul ----------------------------------------------------------

#[test]
fn warpath_ghoul_is_a_three_two_zombie() {
    let s = Scenario::new().battlefield(P0, &[WARPATH_GHOUL]).build();
    assert_eq!(pt(&s, bf(&s, P0, &WARPATH_GHOUL)), (3, 2));
}

// ----- Warped Devotion --------------------------------------------------------

/// "Whenever a permanent is returned to a player's hand, that player
/// discards a card."
#[test]
fn warped_devotion_makes_the_returned_permanents_owner_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[WARPED_DEVOTION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &UNSUMMON, vec![Target::Object(bear)]));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(in_graveyard(&s, P1, &FOREST));
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Waste Not --------------------------------------------------------------

/// "Whenever an opponent discards a creature card, create a 2/2 black Zombie
/// creature token. Whenever an opponent discards a land card, add {B}{B}.
/// Whenever an opponent discards a noncreature, nonland card, draw a card."
/// With Wit's End ("Target player discards their hand.").
#[test]
fn waste_not_rewards_each_kind_of_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[WASTE_NOT])
        .hand(P0, &[WITS_END])
        .hand(P1, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &WITS_END, vec![Target::Player(P1)]));
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let zombies = s
        .battlefield
        .iter()
        .filter(|&&id| s.object(id).unwrap().card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 1);
    assert_eq!(s.player(P0).hand.len(), 1, "drew for the Bolt");
    assert_eq!(
        s.player(P0).mana_pool.total(),
        2,
        "{{B}}{{B}} for the Forest"
    );
}

/// Your own discards don't count.
#[test]
fn waste_not_ignores_your_own_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[WASTE_NOT])
        .hand(P0, &[WITS_END, BEAR_CUB])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &WITS_END, vec![Target::Player(P0)]));
    assert!(s.player(P0).hand.is_empty());
    assert!(s.stack.is_empty());
}

// ----- Weakness ---------------------------------------------------------------

#[test]
fn weakness_gives_minus_two_minus_one() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &WEAKNESS, P1, &HILL_GIANT)
        .build();
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 2));
}

// ----- Weight of the Underworld -----------------------------------------------

#[test]
fn weight_of_the_underworld_gives_minus_three_minus_two() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &WEIGHT_OF_THE_UNDERWORLD, P1, &SERRA_ANGEL)
        .build();
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (1, 2));
}

// ----- Western Paladin --------------------------------------------------------

/// "{B}{B}, {T}: Destroy target white creature."
#[test]
fn western_paladin_destroys_a_white_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WESTERN_PALADIN])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let paladin = bf(&s, P0, &WESTERN_PALADIN);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            paladin,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not white"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paladin,
            0,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.object(paladin).unwrap().tapped);
}

// ----- Will-o'-the-Wisp -------------------------------------------------------

/// "Flying. {B}: Regenerate this creature."
#[test]
fn will_o_the_wisp_flies_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[WILL_O_THE_WISP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wisp = bf(&s, P0, &WILL_O_THE_WISP);
    assert!(s.has_keyword(wisp, Keyword::Flying));
    let index = ability_index(&s, wisp, "Regenerate");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wisp,
            index,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(wisp)]));
    assert!(s.object(wisp).unwrap().tapped, "regenerated");
}

// ----- Wit's End --------------------------------------------------------------

/// "Target player discards their hand."
#[test]
fn wits_end_discards_the_targets_hand() {
    let s = Scenario::new()
        .hand(P0, &[WITS_END])
        .hand(P1, &[BEAR_CUB, FOREST, PLAINS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &WITS_END, vec![Target::Player(P1)]));
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

// ----- Witch's Cauldron -------------------------------------------------------

/// "{1}{B}, {T}, Sacrifice a creature: You gain 1 life and draw a card."
#[test]
fn witchs_cauldron_sacrifices_a_creature_for_life_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHS_CAULDRON, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cauldron = bf(&s, P0, &WITCHS_CAULDRON);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cauldron,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(s.object(cauldron).unwrap().tapped);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Witch's Familiar -------------------------------------------------------

#[test]
fn witchs_familiar_is_a_two_three_frog() {
    let s = Scenario::new().battlefield(P0, &[WITCHS_FAMILIAR]).build();
    assert_eq!(pt(&s, bf(&s, P0, &WITCHS_FAMILIAR)), (2, 3));
}

// ----- Word of Binding --------------------------------------------------------

/// "Tap X target creatures."
#[test]
fn word_of_binding_taps_x_target_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[WORD_OF_BINDING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &WORD_OF_BINDING).unwrap();
    let one_target = GameAction::cast(P0, card)
        .targets(vec![Target::Object(bear)])
        .x(2)
        .payment(Payment::from_pool())
        .build();
    assert!(
        apply(&s, one_target, &ApplyFlags::NONE).is_err(),
        "exactly X"
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WORD_OF_BINDING,
        vec![Target::Object(bear), Target::Object(lions)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
}

// ----- Wring Flesh ------------------------------------------------------------

/// "Target creature gets -3/-1 until end of turn."
#[test]
fn wring_flesh_gives_minus_three_minus_one() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WRING_FLESH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(&s, &WRING_FLESH, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, giant), (0, 2));
}

// ----- Xathrid Demon ----------------------------------------------------------

/// Runs from the opponent's end step to P0's upkeep trigger and resolves it.
fn to_your_upkeep_trigger(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    resolve_top(&s)
}

/// "At the beginning of your upkeep, sacrifice a creature other than this
/// creature, then each opponent loses life equal to the sacrificed
/// creature's power."
#[test]
fn xathrid_demon_sacrifices_another_creature_and_drains_its_power() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[XATHRID_DEMON, HILL_GIANT])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = to_your_upkeep_trigger(&s);
    assert!(in_graveyard(&s, P0, &HILL_GIANT));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
    assert!(!s.object(bf(&s, P0, &XATHRID_DEMON)).unwrap().tapped);
}

/// "If you can't sacrifice a creature, tap this creature and you lose 7
/// life."
#[test]
fn xathrid_demon_taps_and_costs_seven_life_without_another_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[XATHRID_DEMON])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = to_your_upkeep_trigger(&s);
    assert!(s.object(bf(&s, P0, &XATHRID_DEMON)).unwrap().tapped);
    assert_eq!(s.player(P0).life, 13);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Xathrid Necromancer ----------------------------------------------------

/// "Whenever this creature or another Human creature you control dies,
/// create a tapped 2/2 black Zombie creature token."
#[test]
fn xathrid_necromancer_makes_a_zombie_when_a_human_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[XATHRID_NECROMANCER, ELITE_VANGUARD, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, VICIOUS_HUNGER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let zombies = |s: &GameState| -> Vec<ObjectId> {
        s.battlefield
            .iter()
            .copied()
            .filter(|&id| s.object(id).unwrap().card.name == "Zombie Token")
            .collect()
    };
    let bear = bf(&s, P0, &BEAR_CUB);
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    let necromancer = bf(&s, P0, &XATHRID_NECROMANCER);
    // Not a Human: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(vanguard)],
        Payment::from_pool().with_pool(vec![0]),
    ));
    let s = resolve_top(&s);
    assert_eq!(zombies(&s).len(), 1);
    assert!(s.object(zombies(&s)[0]).unwrap().tapped);
    let s = resolve_top(&cast_pool(
        &s,
        &VICIOUS_HUNGER,
        vec![Target::Object(necromancer)],
    ));
    let s = resolve_top(&s);
    assert_eq!(zombies(&s).len(), 2, "its own death too");
}

// ----- Xathrid Slyblade -------------------------------------------------------

/// "Hexproof. {3}{B}: Until end of turn, this creature loses hexproof and
/// gains first strike and deathtouch."
#[test]
fn xathrid_slyblade_trades_hexproof_for_first_strike_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[XATHRID_SLYBLADE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let slyblade = bf(&s, P0, &XATHRID_SLYBLADE);
    assert!(s.has_keyword(slyblade, Keyword::Hexproof));
    let index = ability_index(&s, slyblade, "loses hexproof");
    let s = resolve_top(&activate(&s, P0, slyblade, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(slyblade, Keyword::Hexproof));
    assert!(s.has_keyword(slyblade, Keyword::FirstStrike));
    assert!(s.has_keyword(slyblade, Keyword::Deathtouch));
}

// ----- Xenic Poltergeist ------------------------------------------------------

/// "{T}: Until your next upkeep, target noncreature artifact becomes an
/// artifact creature with power and toughness each equal to its mana value."
#[test]
fn xenic_poltergeist_animates_an_artifact_until_your_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[XENIC_POLTERGEIST, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let poltergeist = bf(&s, P0, &XENIC_POLTERGEIST);
    let ring = bf(&s, P0, &SOL_RING);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    assert!(
        activate(
            &s,
            P0,
            poltergeist,
            0,
            vec![Target::Object(thopter)],
            Payment::default()
        )
        .is_err(),
        "a noncreature artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            poltergeist,
            0,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    let is_creature = |s: &GameState| {
        s.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    };
    assert!(is_creature(&s));
    assert_eq!(pt(&s, ring), (1, 1));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(is_creature(&s), "through the opponent's turn");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(!is_creature(&s), "ends as your upkeep begins");
}

/// The effect lasts after the Poltergeist leaves the battlefield.
#[test]
fn xenic_poltergeist_animation_outlasts_the_poltergeist() {
    let s = Scenario::new()
        .battlefield(P0, &[XENIC_POLTERGEIST, SOL_RING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let poltergeist = bf(&s, P0, &XENIC_POLTERGEIST);
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            poltergeist,
            0,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(poltergeist)],
    ));
    assert!(in_graveyard(&s, P0, &XENIC_POLTERGEIST));
    assert_eq!(pt(&s, ring), (1, 1));
}

// ----- Yarok's Fenlurker ------------------------------------------------------

/// "When this creature enters, each opponent exiles a card from their hand.
/// {2}{B}: This creature gets +1/+1 until end of turn."
#[test]
fn yaroks_fenlurker_makes_each_opponent_exile_a_card() {
    let s = Scenario::new()
        .hand(P0, &[YAROKS_FENLURKER])
        .hand(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &YAROKS_FENLURKER,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    )));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(oracle(&s, s.exile[0]), FOREST);
    assert_eq!(s.player(P1).hand.len(), 1);
    let lurker = bf(&s, P0, &YAROKS_FENLURKER);
    let index = ability_index(&s, lurker, "+1/+1");
    let s = resolve_top(&activate(&s, P0, lurker, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, lurker), (2, 2));
}

// ----- Yawgmoth Demon ---------------------------------------------------------

/// "At the beginning of your upkeep, you may sacrifice an artifact. If you
/// don't, tap this creature and it deals 2 damage to you."
#[test]
fn yawgmoth_demon_asks_for_an_artifact_each_upkeep() {
    for sacrifice in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[YAWGMOTH_DEMON, SOL_RING])
            .unknown_library(P0, 2)
            .unknown_library(P1, 2)
            .build();
        let ring = bf(&s, P0, &SOL_RING);
        let s = to_your_upkeep_trigger(&s);
        let s = choose(&s, P0, if sacrifice { vec![ring] } else { vec![] });
        let demon = bf(&s, P0, &YAWGMOTH_DEMON);
        assert_eq!(in_graveyard(&s, P0, &SOL_RING), sacrifice);
        assert_eq!(s.object(demon).unwrap().tapped, !sacrifice);
        assert_eq!(s.player(P0).life, if sacrifice { 20 } else { 18 });
    }
}

// ----- Yawgmoth's Edict -------------------------------------------------------

/// "Whenever an opponent casts a white spell, that player loses 1 life and
/// you gain 1 life."
#[test]
fn yawgmoths_edict_drains_an_opponent_casting_a_white_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YAWGMOTHS_EDICT])
        .hand(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &BEAR_CUB,
        vec![],
        Payment::from_pool().with_pool(vec![1, 2]),
    );
    assert_eq!(s.stack.len(), 1, "green: no trigger");
    let s = resolve_top(&s);
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Zof Shade --------------------------------------------------------------

/// "{2}{B}: This creature gets +2/+2 until end of turn."
#[test]
fn zof_shade_pumps_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOF_SHADE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let shade = bf(&s, P0, &ZOF_SHADE);
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (4, 4));
}

// ----- Zombie Goliath ---------------------------------------------------------

#[test]
fn zombie_goliath_is_a_four_three_zombie_giant() {
    let s = Scenario::new().battlefield(P0, &[ZOMBIE_GOLIATH]).build();
    assert_eq!(pt(&s, bf(&s, P0, &ZOMBIE_GOLIATH)), (4, 3));
}

// ----- Zombie Infestation -----------------------------------------------------

/// "Discard two cards: Create a 2/2 black Zombie creature token."
#[test]
fn zombie_infestation_discards_two_for_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_INFESTATION])
        .hand(P0, &[FOREST, PLAINS])
        .build();
    let infestation = bf(&s, P0, &ZOMBIE_INFESTATION);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            infestation,
            0,
            vec![],
            Payment {
                additional: vec![
                    AdditionalCost::Discard(forest),
                    AdditionalCost::Discard(plains),
                ],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let zombie = s
        .battlefield
        .iter()
        .copied()
        .find(|&id| id != infestation)
        .unwrap();
    assert_eq!(s.object(zombie).unwrap().card.name, "Zombie Token");
}

// ----- Zombie Master ----------------------------------------------------------

/// "Other Zombie creatures have swampwalk. Other Zombies have '{B}:
/// Regenerate this permanent.'"
#[test]
fn zombie_master_gives_other_zombies_swampwalk_and_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_MASTER, SCATHE_ZOMBIES, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let master = bf(&s, P0, &ZOMBIE_MASTER);
    let zombies = bf(&s, P0, &SCATHE_ZOMBIES);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(zombies, Keyword::Swampwalk));
    assert!(!s.has_keyword(master, Keyword::Swampwalk), "other");
    assert!(!s.has_keyword(bear, Keyword::Swampwalk));
    let index = ability_index(&s, zombies, "Regenerate this permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            zombies,
            index,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(zombies)],
    ));
    assert!(s.object(zombies).unwrap().tapped, "regenerated");
    assert!(!in_graveyard(&s, P0, &SCATHE_ZOMBIES));
}

// ----- Monomania --------------------------------------------------------------

/// "Target player chooses a card in their hand and discards the rest."
#[test]
fn monomania_keeps_only_the_chosen_card() {
    let s = Scenario::new()
        .hand(P0, &[MONOMANIA])
        .hand(P1, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &MONOMANIA, vec![Target::Player(P1)]));
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P1, vec![angel]);
    assert_eq!(s.player(P1).hand, vec![angel]);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

// ----- Mortal Combat ----------------------------------------------------------

/// "At the beginning of your upkeep, if twenty or more creature cards are in
/// your graveyard, you win the game."
#[test]
fn mortal_combat_wins_with_twenty_creature_cards() {
    let run = |creatures: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[MORTAL_COMBAT])
            .graveyard(P0, &vec![BEAR_CUB; creatures])
            .graveyard(P0, &[SWAMP, SWAMP])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build();
        advance_until(&s, |s| {
            s.player(P1).status == PlayerStatus::Lost
                || (s.turn.active_player == P0 && s.turn.step == Step::Draw)
        })
    };
    assert_eq!(run(20).player(P1).status, PlayerStatus::Lost);
    assert_eq!(run(19).player(P1).status, PlayerStatus::InGame);
}

// ----- Mortivore --------------------------------------------------------------

/// "Mortivore's power and toughness are each equal to the number of creature
/// cards in all graveyards. {B}: Regenerate this creature."
#[test]
fn mortivore_counts_creature_cards_in_all_graveyards_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTIVORE])
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .graveyard(P1, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let mortivore = bf(&s, P0, &MORTIVORE);
    assert_eq!(pt(&s, mortivore), (2, 2));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(mortivore)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let index = ability_index(&s, mortivore, "Regenerate");
    let s = resolve_top(&activate(&s, P0, mortivore, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(s.object(mortivore).unwrap().tapped, "regenerated");
    assert_eq!(pt(&s, mortivore), (2, 2));
}

// ----- Murder -----------------------------------------------------------------

/// "Destroy target creature."
#[test]
fn murder_destroys_target_creature() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &MURDER, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Mutilate ---------------------------------------------------------------

/// "All creatures get -1/-1 until end of turn for each Swamp you control."
#[test]
fn mutilate_shrinks_everything_by_your_swamps() {
    let s = Scenario::new()
        .hand(P0, &[MUTILATE])
        .battlefield(P0, &[SWAMP, SWAMP, FOREST, SERRA_ANGEL])
        .battlefield(P1, &[SWAMP, BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &MUTILATE, vec![]));
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

// ----- Nantuko Husk -----------------------------------------------------------

/// "Sacrifice a creature: This creature gets +2/+2 until end of turn."
#[test]
fn nantuko_husk_grows_by_sacrificing() {
    let s = Scenario::new()
        .battlefield(P0, &[NANTUKO_HUSK, BEAR_CUB])
        .build();
    let husk = bf(&s, P0, &NANTUKO_HUSK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            husk,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, husk), (4, 4));
}

// ----- Nantuko Shade ----------------------------------------------------------

/// "{B}: This creature gets +1/+1 until end of turn."
#[test]
fn nantuko_shade_pumps_for_black() {
    let s = Scenario::new()
        .battlefield(P0, &[NANTUKO_SHADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = bf(&s, P0, &NANTUKO_SHADE);
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, shade, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (4, 3));
}

// ----- Nausea -----------------------------------------------------------------

/// "All creatures get -1/-1 until end of turn."
#[test]
fn nausea_shrinks_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[NAUSEA])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &NAUSEA, vec![]));
    assert!(in_graveyard(&s, P0, &LLANOWAR_ELVES));
    assert_eq!(pt(&s, angel), (3, 3));
}

// ----- Necrite ----------------------------------------------------------------

/// "Whenever this creature attacks and isn't blocked, you may sacrifice it.
/// If you do, destroy target creature defending player controls. It can't
/// be regenerated."
#[test]
fn necrite_trades_itself_for_a_creature() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[NECRITE])
            .battlefield(P1, &[DRUDGE_SKELETONS, SWAMP])
            .build();
        let necrite = bf(&s, P0, &NECRITE);
        let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
        let s = advance_until(&attack_with(&s, &[necrite]), |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
        });
        let s = trigger_targets(&s, P0, vec![Target::Object(skeletons)]);
        (resolve_top(&s), necrite)
    };
    let (s, _) = setup();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &NECRITE).is_some());
    assert!(
        declined
            .find_on_battlefield(P1, &DRUDGE_SKELETONS)
            .is_some()
    );
    let (s, necrite) = setup();
    let s = choose(&s, P0, vec![necrite]);
    assert!(in_graveyard(&s, P0, &NECRITE));
    assert!(in_graveyard(&s, P1, &DRUDGE_SKELETONS));
}

// ----- Necrobite --------------------------------------------------------------

/// "Target creature gains deathtouch until end of turn. Regenerate it."
#[test]
fn necrobite_grants_deathtouch_and_a_regeneration_shield() {
    let s = Scenario::new()
        .hand(P0, &[NECROBITE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROBITE,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0, 1, 2]),
    ));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.object(bear).unwrap().tapped, "regenerated");
}

// ----- Necrogen Scudder -------------------------------------------------------

/// "Flying. When this creature enters, you lose 3 life."
#[test]
fn necrogen_scudder_costs_three_life() {
    let s = Scenario::new()
        .hand(P0, &[NECROGEN_SCUDDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &NECROGEN_SCUDDER, vec![])));
    let scudder = bf(&s, P0, &NECROGEN_SCUDDER);
    assert!(s.has_keyword(scudder, Keyword::Flying));
    assert_eq!(s.player(P0).life, 17);
}

// ----- Necrologia -------------------------------------------------------------

/// "Cast this spell only during your end step. As an additional cost to cast
/// this spell, pay X life. Draw X cards."
#[test]
fn necrologia_pays_x_life_for_x_cards_in_your_end_step() {
    let main = Scenario::new()
        .hand(P0, &[NECROLOGIA])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = main.find_in_hand(P0, &NECROLOGIA).unwrap();
    let cast_it = |s: &GameState| {
        apply(
            s,
            GameAction::cast(P0, card)
                .x(3)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_it(&main).is_err(), "only during your end step");
    let s = Scenario::new()
        .hand(P0, &[NECROLOGIA])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 5)
        .step(Step::End)
        .build();
    let card = s.find_in_hand(P0, &NECROLOGIA).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(3)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Necromancer's Assistant ------------------------------------------------

/// "When this creature enters, mill three cards."
#[test]
fn necromancers_assistant_mills_three() {
    let s = Scenario::new()
        .hand(P0, &[NECROMANCERS_ASSISTANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(
        &s,
        &NECROMANCERS_ASSISTANT,
        vec![],
    )));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Necromancer's Stockpile ------------------------------------------------

/// "{1}{B}, Discard a creature card: Draw a card. If the discarded card was a
/// Zombie card, create a tapped 2/2 black Zombie creature token."
#[test]
fn necromancers_stockpile_draws_and_makes_a_zombie_for_a_zombie_card() {
    let run = |card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[NECROMANCERS_STOCKPILE])
            .hand(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Black, 2)
            .build();
        let stockpile = bf(&s, P0, &NECROMANCERS_STOCKPILE);
        let discarded = s.find_in_hand(P0, &card).unwrap();
        resolve_top(
            &activate(
                &s,
                P0,
                stockpile,
                0,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Discard(discarded)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        )
    };
    let s = run(GRAVEDIGGER);
    assert_eq!(s.player(P0).hand.len(), 1);
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.object(zombie).unwrap().tapped);
    let s = run(BEAR_CUB);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Zombie Token").is_none());
}

/// Necromancer's Stockpile: a Zombie card discarded with madness goes to
/// exile, not the graveyard (rule 702.35a), and may be cast from there
/// before the ability resolves: "the discarded card was a Zombie card" all
/// the same, so the token is made.
#[test]
fn necromancers_stockpile_sees_a_zombie_discarded_into_exile_by_madness() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROMANCERS_STOCKPILE])
        .hand(P0, &[GRAVE_SCRABBLER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let stockpile = bf(&s, P0, &NECROMANCERS_STOCKPILE);
    let discarded = s.find_in_hand(P0, &GRAVE_SCRABBLER).unwrap();
    let s = activate(
        &s,
        P0,
        stockpile,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(discarded)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let card = exiled(&s, &GRAVE_SCRABBLER);
    // The madness trigger resolves first: cast it for its madness cost.
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Madness),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &GRAVE_SCRABBLER).is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Zombie Token").is_some(),
        "the discarded card was a Zombie card"
    );
}

// ----- Necromantic Summons ----------------------------------------------------

/// "Put target creature card from a graveyard onto the battlefield under
/// your control. Spell mastery — ... that creature enters with two
/// additional +1/+1 counters on it."
#[test]
fn necromantic_summons_steals_a_creature_card_with_counters_on_mastery() {
    let run = |mastery: bool| {
        let spells: &[OracleId] = if mastery {
            &[LIGHTNING_BOLT, MURDER]
        } else {
            &[LIGHTNING_BOLT]
        };
        let s = Scenario::new()
            .hand(P0, &[NECROMANTIC_SUMMONS])
            .graveyard(P0, spells)
            .graveyard(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 5)
            .build();
        let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast_pool(
            &s,
            &NECROMANTIC_SUMMONS,
            vec![Target::Object(angel)],
        ));
        let angel = bf(&s, P0, &SERRA_ANGEL);
        pt(&s, angel)
    };
    assert_eq!(run(false), (4, 4));
    assert_eq!(run(true), (6, 6));
}

// ----- Necropotence -----------------------------------------------------------

/// "Skip your draw step."
#[test]
fn necropotence_skips_your_draw_step() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPOTENCE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "Pay 1 life: Exile the top card of your library face down. Put that card
/// into your hand at the beginning of your next end step."
#[test]
fn necropotence_banks_cards_until_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPOTENCE])
        .library(P0, &[SWAMP, FOREST])
        .build();
    let necro = bf(&s, P0, &NECROPOTENCE);
    let index = ability_index(&s, necro, "Pay 1 life");
    let s = resolve_top(&activate(&s, P0, necro, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.exile.len(), 1);
    assert!(s.object(s.exile[0]).unwrap().face_down);
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.exile.is_empty());
}

/// "Whenever you discard a card, exile that card from your graveyard."
#[test]
fn necropotence_exiles_what_you_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPOTENCE])
        .permanent(P0, discarder())
        .hand(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let mut s = discard_for_life(&s, bear);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(!in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.exile.len(), 1);
}

// ----- Necrosavant ------------------------------------------------------------

/// "{3}{B}{B}, Sacrifice a creature: Return this card from your graveyard to
/// the battlefield. Activate only during your upkeep."
#[test]
fn necrosavant_returns_during_your_upkeep() {
    let setup = |s: Scenario| {
        s.graveyard(P0, &[NECROSAVANT])
            .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let payment = |s: &GameState| Payment {
        additional: vec![AdditionalCost::Sacrifice(bf(s, P0, &BEAR_CUB))],
        ..Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP))
    };
    let main = setup(Scenario::new());
    let savant = main.find_in_graveyard(P0, &NECROSAVANT).unwrap();
    assert!(activate(&main, P0, savant, 0, vec![], payment(&main)).is_err());
    let s = setup(Scenario::new().active_player(P1).turn(2).step(Step::End));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let savant = s.find_in_graveyard(P0, &NECROSAVANT).unwrap();
    let s = resolve_top(&activate(&s, P0, savant, 0, vec![], payment(&s)).unwrap());
    assert!(s.find_on_battlefield(P0, &NECROSAVANT).is_some());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

// ----- Nefarox, Overlord of Grixis --------------------------------------------

/// "Flying. Exalted. Whenever Nefarox attacks alone, defending player
/// sacrifices a creature of their choice."
#[test]
fn nefarox_attacking_alone_is_exalted_and_forces_a_sacrifice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NEFAROX_OVERLORD_OF_GRIXIS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let nefarox = bf(&s, P0, &NEFAROX_OVERLORD_OF_GRIXIS);
    assert!(s.has_keyword(nefarox, Keyword::Flying));
    let mut s = attack(&s, P0, &[nefarox], P1);
    assert_eq!(s.stack.len(), 2, "exalted and Nefarox's own trigger");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(pt(&s, nefarox), (6, 6));
}

// ----- Nekrataal --------------------------------------------------------------

/// "First strike. When this creature enters, destroy target nonartifact,
/// nonblack creature. That creature can't be regenerated."
#[test]
fn nekrataal_destroys_a_nonartifact_nonblack_creature() {
    let s = Scenario::new()
        .hand(P0, &[NEKRATAAL])
        .battlefield(P1, &[SERRA_ANGEL, DRUDGE_SKELETONS, ORNITHOPTER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let ornithopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast_pool(&s, &NEKRATAAL, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &NEKRATAAL), Keyword::FirstStrike));
    for illegal in [skeletons, ornithopter] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Nether Horror ----------------------------------------------------------

#[test]
fn nether_horror_is_a_four_two_horror() {
    let s = Scenario::new().battlefield(P0, &[NETHER_HORROR]).build();
    assert_eq!(pt(&s, bf(&s, P0, &NETHER_HORROR)), (4, 2));
}

// ----- Nether Shadow ----------------------------------------------------------

/// "Haste. At the beginning of your upkeep, if this card is in your graveyard
/// with three or more creature cards above it, you may put this card onto
/// the battlefield."
#[test]
fn nether_shadow_returns_with_three_creature_cards_above_it() {
    let run = |above: &[OracleId]| {
        let s = Scenario::new()
            .graveyard(P0, &[BEAR_CUB, NETHER_SHADOW])
            .graveyard(P0, above)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build();
        advance_until(&s, |s| {
            !s.stack.is_empty() || (s.turn.active_player == P0 && s.turn.step == Step::Draw)
        })
    };
    let s = run(&[BEAR_CUB, SWAMP, SERRA_ANGEL]);
    assert!(s.stack.is_empty(), "only two creature cards above it");
    let s = resolve_top(&run(&[BEAR_CUB, SWAMP, SERRA_ANGEL, GRAVEDIGGER]));
    let s = option(&s, P0, 1);
    let shadow = bf(&s, P0, &NETHER_SHADOW);
    assert!(s.has_keyword(shadow, Keyword::Haste));
}

// ----- Nettling Imp -----------------------------------------------------------

/// "{T}: Choose target non-Wall creature the active player has controlled
/// continuously since the beginning of the turn. That creature attacks this
/// turn if able. Destroy it at the beginning of the next end step if it
/// didn't attack this turn. Activate only during an opponent's turn, before
/// attackers are declared."
#[test]
fn nettling_imp_forces_an_attack_or_destroys_the_creature() {
    let setup = |tapped: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[NETTLING_IMP])
            .battlefield(P1, &[WALL_OF_STONE])
            .active_player(P1);
        let s = if tapped {
            s.battlefield_tapped(P1, &[BEAR_CUB])
        } else {
            s.battlefield(P1, &[BEAR_CUB])
        };
        let s = act(&s.build(), GameAction::pass(P1));
        let imp = bf(&s, P0, &NETTLING_IMP);
        let wall = bf(&s, P1, &WALL_OF_STONE);
        assert!(
            activate(
                &s,
                P0,
                imp,
                0,
                vec![Target::Object(wall)],
                Payment::default()
            )
            .is_err()
        );
        let bear = bf(&s, P1, &BEAR_CUB);
        let s = resolve_top(
            &activate(
                &s,
                P0,
                imp,
                0,
                vec![Target::Object(bear)],
                Payment::default(),
            )
            .unwrap(),
        );
        (s, bear)
    };
    // Untapped: it must attack, and survives.
    let (s, bear) = setup(false);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it attacks if able"
    );
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // Tapped: it can't attack, and is destroyed at the end step.
    let (s, _) = setup(true);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));

    // Not during your own turn.
    let s = Scenario::new()
        .battlefield(P0, &[NETTLING_IMP, BEAR_CUB])
        .build();
    let imp = bf(&s, P0, &NETTLING_IMP);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            imp,
            0,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Nightfire Giant --------------------------------------------------------

/// "This creature gets +1/+1 as long as you control a Mountain. {4}{R}: This
/// creature deals 2 damage to any target."
#[test]
fn nightfire_giant_grows_with_a_mountain_and_burns() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTFIRE_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = bf(&s, P0, &NIGHTFIRE_GIANT);
    assert_eq!(pt(&s, giant), (4, 3));
    let index = ability_index(&s, giant, "deals 2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            giant,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTFIRE_GIANT, MOUNTAIN])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &NIGHTFIRE_GIANT)), (5, 4));
}

// ----- Nightmare --------------------------------------------------------------

/// "Flying. Nightmare's power and toughness are each equal to the number of
/// Swamps you control."
#[test]
fn nightmare_counts_your_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTMARE, SWAMP, SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let nightmare = bf(&s, P0, &NIGHTMARE);
    assert!(s.has_keyword(nightmare, Keyword::Flying));
    assert_eq!(pt(&s, nightmare), (3, 3));
}

// ----- Nightmare's Thirst -----------------------------------------------------

/// "You gain 1 life. Target creature gets -X/-X until end of turn, where X
/// is the amount of life you gained this turn."
#[test]
fn nightmares_thirst_shrinks_by_all_life_gained_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTMARES_THIRST, NIGHTMARES_THIRST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &NIGHTMARES_THIRST,
        vec![Target::Object(angel)],
    ));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(pt(&s, angel), (3, 3));
    let s = resolve_top(&cast_pool(
        &s,
        &NIGHTMARES_THIRST,
        vec![Target::Object(angel)],
    ));
    // Two life gained this turn: -2/-2 more.
    assert_eq!(pt(&s, angel), (1, 1));
}

// ----- Nightsnare -------------------------------------------------------------

/// "Target opponent reveals their hand. You may choose a nonland card from
/// it. If you do, that player discards that card. If you don't, that player
/// discards two cards."
#[test]
fn nightsnare_takes_a_chosen_card_or_two_of_theirs() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[NIGHTSNARE])
            .hand(P1, &[SERRA_ANGEL, SWAMP, FOREST])
            .mana(P0, ManaType::Black, 4)
            .build();
        resolve_top(&cast_pool(&s, &NIGHTSNARE, vec![Target::Player(P1)]))
    };
    let s = setup();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let chosen = choose(&s, P0, vec![angel]);
    assert!(in_graveyard(&chosen, P1, &SERRA_ANGEL));
    assert_eq!(chosen.player(P1).hand.len(), 2);
    let declined = choose(&s, P0, vec![]);
    let swamp = declined.find_in_hand(P1, &SWAMP).unwrap();
    let forest = declined.find_in_hand(P1, &FOREST).unwrap();
    let declined = choose(&declined, P1, vec![swamp, forest]);
    assert_eq!(declined.player(P1).hand, vec![angel]);
}

// ----- Nightwing Shade --------------------------------------------------------

/// "Flying. {1}{B}: This creature gets +1/+1 until end of turn."
#[test]
fn nightwing_shade_pumps_for_one_and_black() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTWING_SHADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = bf(&s, P0, &NIGHTWING_SHADE);
    assert!(s.has_keyword(shade, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, shade, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (3, 3));
}

// ----- No Rest for the Wicked -------------------------------------------------

/// "Sacrifice this enchantment: Return to your hand all creature cards in
/// your graveyard that were put there from the battlefield this turn."
#[test]
fn no_rest_for_the_wicked_returns_creatures_that_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NO_REST_FOR_THE_WICKED, BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let rest = bf(&s, P0, &NO_REST_FOR_THE_WICKED);
    let s = resolve_top(&activate(&s, P0, rest, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL), "not died this turn");
}

// ----- Nocturnal Raid ---------------------------------------------------------

/// "Black creatures get +2/+0 until end of turn."
#[test]
fn nocturnal_raid_pumps_black_creatures() {
    let s = Scenario::new()
        .hand(P0, &[NOCTURNAL_RAID])
        .battlefield(P0, &[DRUDGE_SKELETONS, BEAR_CUB])
        .battlefield(P1, &[NETHER_HORROR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let horror = bf(&s, P1, &NETHER_HORROR);
    let s = resolve_top(&cast_pool(&s, &NOCTURNAL_RAID, vec![]));
    assert_eq!(pt(&s, skeletons), (3, 1));
    assert_eq!(pt(&s, horror), (6, 2));
    assert_eq!(pt(&s, bear), (2, 2));
}

// ----- Noxious Grasp ----------------------------------------------------------

/// "Destroy target creature or planeswalker that's green or white. You gain
/// 1 life."
#[test]
fn noxious_grasp_destroys_green_or_white_and_gains_one() {
    let s = Scenario::new()
        .hand(P0, &[NOXIOUS_GRASP])
        .battlefield(P1, &[SERRA_ANGEL, DRUDGE_SKELETONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    assert!(
        try_cast(
            &s,
            P0,
            &NOXIOUS_GRASP,
            vec![Target::Object(skeletons)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(&s, &NOXIOUS_GRASP, vec![Target::Object(angel)]));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P0).life, 21);
}

// ----- Ob Nixilis, Unshackled -------------------------------------------------

/// "Whenever an opponent searches their library, that player sacrifices a
/// creature of their choice and loses 10 life."
#[test]
fn ob_nixilis_punishes_an_opponents_search() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OB_NIXILIS_UNSHACKLED])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[DEMONIC_TUTOR])
        .library(P1, &[SWAMP])
        .mana(P1, ManaType::Black, 2)
        .build();
    let ob = bf(&s, P0, &OB_NIXILIS_UNSHACKLED);
    assert!(s.has_keyword(ob, Keyword::Flying) && s.has_keyword(ob, Keyword::Trample));
    let s = resolve_top(&cast(&s, P1, &DEMONIC_TUTOR, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
        choose(&s, P1, vec![swamp])
    } else {
        s
    };
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 10);
    // "Whenever another creature dies, put a +1/+1 counter on Ob Nixilis."
    assert_eq!(pt(&s, ob), (5, 5));
}

// ----- Onyx Mage --------------------------------------------------------------

/// "{1}{B}: Target creature you control gains deathtouch until end of turn."
#[test]
fn onyx_mage_grants_deathtouch_to_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ONYX_MAGE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mage = bf(&s, P0, &ONYX_MAGE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

// ----- Open the Graves --------------------------------------------------------

/// "Whenever a nontoken creature you control dies, create a 2/2 black Zombie
/// creature token."
#[test]
fn open_the_graves_makes_a_zombie_for_your_nontoken_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[OPEN_THE_GRAVES, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[NAUSEA, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &NAUSEA,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    ));
    assert_eq!(s.stack.len(), 1, "only your creature");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!(pt(&s, zombie), (2, 2));
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(zombie)],
    ));
    assert!(s.stack.is_empty(), "a token's death doesn't trigger");
    assert!(s.find_on_battlefield_named(P0, "Zombie Token").is_none());
}

// ----- Oppression -------------------------------------------------------------

/// "Whenever a player casts a spell, that player discards a card."
#[test]
fn oppression_makes_each_caster_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[OPPRESSION])
        .hand(P0, &[LIGHTNING_BOLT, SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &SWAMP));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Ostracize --------------------------------------------------------------

/// "Target opponent reveals their hand. You choose a creature card from it.
/// That player discards that card."
#[test]
fn ostracize_discards_a_chosen_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[OSTRACIZE])
        .hand(P1, &[SERRA_ANGEL, BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &OSTRACIZE, vec![Target::Player(P1)]));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card"
    );
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Painful Memories -------------------------------------------------------

/// "Look at target opponent's hand and choose a card from it. Put that card
/// on top of that player's library."
#[test]
fn painful_memories_puts_the_chosen_card_on_top() {
    let s = Scenario::new()
        .hand(P0, &[PAINFUL_MEMORIES])
        .hand(P1, &[SERRA_ANGEL, BEAR_CUB])
        .library(P1, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &PAINFUL_MEMORIES, vec![Target::Player(P1)]));
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let top = s.player(P1).library[0];
    assert_eq!(oracle(&s, top), SERRA_ANGEL);
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Paragon of Open Graves -------------------------------------------------

/// "Other black creatures you control get +1/+1. {2}{B}, {T}: Another target
/// black creature you control gains deathtouch until end of turn."
#[test]
fn paragon_of_open_graves_pumps_and_grants_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_OPEN_GRAVES, DRUDGE_SKELETONS, BEAR_CUB])
        .battlefield(P1, &[NETHER_HORROR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let paragon = bf(&s, P0, &PARAGON_OF_OPEN_GRAVES);
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let horror = bf(&s, P1, &NETHER_HORROR);
    assert_eq!(pt(&s, paragon), (2, 2));
    assert_eq!(pt(&s, skeletons), (2, 2));
    assert_eq!(pt(&s, bear), (2, 2));
    assert_eq!(pt(&s, horror), (4, 2));
    let index = ability_index(&s, paragon, "deathtouch");
    for illegal in [paragon, bear, horror] {
        assert!(
            activate(
                &s,
                P0,
                paragon,
                index,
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
            paragon,
            index,
            vec![Target::Object(skeletons)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(skeletons, Keyword::Deathtouch));
}

// ----- Paralyze ---------------------------------------------------------------

/// "When this Aura enters, tap enchanted creature. Enchanted creature doesn't
/// untap during its controller's untap step. At the beginning of the upkeep
/// of enchanted creature's controller, that player may pay {4}. If the
/// player does, untap the creature."
#[test]
fn paralyze_keeps_the_creature_tapped_unless_its_controller_pays_four() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[PARALYZE])
            .battlefield(P1, &[BEAR_CUB, SWAMP, SWAMP, SWAMP, SWAMP])
            .mana(P0, ManaType::Black, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let bear = bf(&s, P1, &BEAR_CUB);
        let s = resolve_top(&cast_pool(&s, &PARALYZE, vec![Target::Object(bear)]));
        let s = resolve_top(&s);
        assert!(s.object(bear).unwrap().tapped, "tapped as it enters");
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        assert!(s.object(bear).unwrap().tapped, "didn't untap");
        (resolve_top(&s), bear)
    };
    let (s, bear) = setup();
    let declined = pay(&s, P1, None);
    assert!(declined.object(bear).unwrap().tapped);
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let paid = pay(&s, P1, Some(Payment::tap(&swamps)));
    assert!(!paid.object(bear).unwrap().tapped);
}

// ----- Peer into the Abyss ----------------------------------------------------

/// "Target player draws cards equal to half the number of cards in their
/// library and loses half their life. Round up each time."
#[test]
fn peer_into_the_abyss_draws_half_the_library_and_loses_half_the_life() {
    let s = Scenario::new()
        .hand(P0, &[PEER_INTO_THE_ABYSS])
        .unknown_library(P1, 5)
        .life(P1, 15)
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(
        &s,
        &PEER_INTO_THE_ABYSS,
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).life, 7);
}

// ----- Perish -----------------------------------------------------------------

/// "Destroy all green creatures. They can't be regenerated."
#[test]
fn perish_destroys_every_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[PERISH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &PERISH, vec![]));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Persecute --------------------------------------------------------------

/// "Choose a color. Target player reveals their hand and discards all cards
/// of that color."
#[test]
fn persecute_discards_every_card_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[PERSECUTE])
        .hand(P1, &[BEAR_CUB, LLANOWAR_ELVES, SERRA_ANGEL, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &PERSECUTE, vec![Target::Player(P1)]));
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = option(&s, P0, green);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Pestilence -------------------------------------------------------------

/// "{B}: This enchantment deals 1 damage to each creature and each player.
/// At the beginning of the end step, if no creatures are on the battlefield,
/// sacrifice this enchantment."
#[test]
fn pestilence_pings_everything_and_goes_when_no_creatures_are_left() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENCE, SWAMP])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let pestilence = bf(&s, P0, &PESTILENCE);
    let index = ability_index(&s, pestilence, "deals 1 damage");
    let swamp = bf(&s, P0, &SWAMP);
    let s =
        resolve_top(&activate(&s, P0, pestilence, index, vec![], Payment::tap(&[swamp])).unwrap());
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &PESTILENCE));

    // With a creature left, it stays.
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

// ----- Pestilent Haze ---------------------------------------------------------

/// "Choose one — • All creatures get -2/-2 until end of turn. • Remove two
/// loyalty counters from each planeswalker."
#[test]
fn pestilent_haze_shrinks_creatures_or_drains_loyalty() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[PESTILENT_HAZE])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL, LILIANA_VESS])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = setup();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let liliana = bf(&s, P1, &LILIANA_VESS);
    let creatures = resolve_top(&cast_mode(
        &s,
        P0,
        &PESTILENT_HAZE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(in_graveyard(&creatures, P0, &BEAR_CUB));
    assert_eq!(pt(&creatures, angel), (2, 2));
    assert_eq!(
        creatures
            .object(liliana)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        5
    );
    let loyalty = resolve_top(&cast_mode(
        &setup(),
        P0,
        &PESTILENT_HAZE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let liliana = bf(&loyalty, P1, &LILIANA_VESS);
    assert_eq!(
        loyalty
            .object(liliana)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        3
    );
    assert!(loyalty.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Phage the Untouchable --------------------------------------------------

/// "When Phage enters, if you didn't cast it from your hand, you lose the
/// game."
#[test]
fn phage_loses_you_the_game_unless_cast_from_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[PHAGE_THE_UNTOUCHABLE])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &PHAGE_THE_UNTOUCHABLE, vec![]));
    assert!(s.find_on_battlefield(P0, &PHAGE_THE_UNTOUCHABLE).is_some());
    assert!(s.stack.is_empty(), "cast from your hand: no trigger");

    let s = Scenario::new()
        .hand(P0, &[NECROMANTIC_SUMMONS])
        .graveyard(P0, &[PHAGE_THE_UNTOUCHABLE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let phage = s.find_in_graveyard(P0, &PHAGE_THE_UNTOUCHABLE).unwrap();
    let mut s = resolve_top(&cast_pool(
        &s,
        &NECROMANTIC_SUMMONS,
        vec![Target::Object(phage)],
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).status, PlayerStatus::Lost);
}

/// "Whenever Phage deals combat damage to a creature, destroy that creature.
/// It can't be regenerated."
#[test]
fn phage_destroys_a_creature_it_damages_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHAGE_THE_UNTOUCHABLE])
        .battlefield(P1, &[SERRA_ANGEL, SWAMP])
        .build();
    let phage = bf(&s, P0, &PHAGE_THE_UNTOUCHABLE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = to_blockers(&attack(&s, P0, &[phage], P1));
    let s = blocks(&s, &[(angel, phage)]);
    let s = through_end_of_combat(&s);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(in_graveyard(&s, P0, &PHAGE_THE_UNTOUCHABLE));
}

/// A 1/1 regenerating blocker survives the lethal damage through its shield,
/// then Phage's trigger destroys it for good.
#[test]
fn phage_destroys_a_regenerated_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHAGE_THE_UNTOUCHABLE])
        .battlefield(P1, &[DRUDGE_SKELETONS, SWAMP])
        .build();
    let phage = bf(&s, P0, &PHAGE_THE_UNTOUCHABLE);
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let swamp = bf(&s, P1, &SWAMP);
    let s = to_blockers(&attack(&s, P0, &[phage], P1));
    let s = blocks(&s, &[(skeletons, phage)]);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, skeletons, 0, vec![], Payment::tap(&[swamp])).unwrap());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_some(),
        "regenerated from the combat damage"
    );
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &DRUDGE_SKELETONS));
}

/// "Whenever Phage deals combat damage to a player, that player loses the
/// game."
#[test]
fn phage_hitting_a_player_wins() {
    let s = Scenario::new()
        .battlefield(P0, &[PHAGE_THE_UNTOUCHABLE])
        .build();
    let phage = bf(&s, P0, &PHAGE_THE_UNTOUCHABLE);
    let s = hit_unblocked(&s, phage);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

// ----- Phyrexian Gargantua ----------------------------------------------------

/// "When this creature enters, you draw two cards and you lose 2 life."
#[test]
fn phyrexian_gargantua_draws_two_for_two_life() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_GARGANTUA])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &PHYREXIAN_GARGANTUA, vec![])));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Phyrexian Plaguelord ---------------------------------------------------

/// "{T}, Sacrifice this creature: Target creature gets -4/-4 until end of
/// turn. Sacrifice a creature: Target creature gets -1/-1 until end of turn."
#[test]
fn phyrexian_plaguelord_shrinks_for_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_PLAGUELORD, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, NETHER_HORROR])
        .build();
    let lord = bf(&s, P0, &PHYREXIAN_PLAGUELORD);
    let bear = bf(&s, P0, &BEAR_CUB);
    let horror = bf(&s, P1, &NETHER_HORROR);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lord,
            1,
            vec![Target::Object(horror)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(pt(&s, horror), (3, 1));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lord,
            0,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &PHYREXIAN_PLAGUELORD));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

// ----- Shrivel ----------------------------------------------------------------

/// "All creatures get -1/-1 until end of turn."
#[test]
fn shrivel_shrinks_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHRIVEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SHRIVEL, vec![]));
    assert!(in_graveyard(&s, P0, &SAVANNAH_LIONS));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (1, 1));
}

// ----- Sign in Blood ----------------------------------------------------------

/// "Target player draws two cards and loses 2 life."
#[test]
fn sign_in_blood_draws_two_for_two_life() {
    let s = Scenario::new()
        .hand(P0, &[SIGN_IN_BLOOD])
        .library(P1, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SIGN_IN_BLOOD, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Silversmote Ghoul ------------------------------------------------------

/// "At the beginning of your end step, if you gained 3 or more life this
/// turn, return this card from your graveyard to the battlefield tapped."
#[test]
fn silversmote_ghoul_returns_after_three_life_gained() {
    let s = Scenario::new()
        .graveyard(P0, &[SILVERSMOTE_GHOUL])
        .hand(P0, &[SOVEREIGNS_BITE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SOVEREIGNS_BITE, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let ghoul = bf(&s, P0, &SILVERSMOTE_GHOUL);
    assert!(s.object(ghoul).unwrap().tapped);
}

#[test]
fn silversmote_ghoul_stays_without_life_gained() {
    let s = Scenario::new().graveyard(P0, &[SILVERSMOTE_GHOUL]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(in_graveyard(&s, P0, &SILVERSMOTE_GHOUL));
}

/// "{1}{B}, Sacrifice this creature: Draw a card."
#[test]
fn silversmote_ghoul_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERSMOTE_GHOUL])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let ghoul = bf(&s, P0, &SILVERSMOTE_GHOUL);
    let i = ability_index(&s, ghoul, "Draw a card");
    let s = resolve_top(&activate(&s, P0, ghoul, i, vec![], Payment::from_pool()).unwrap());
    assert!(in_graveyard(&s, P0, &SILVERSMOTE_GHOUL));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Simulacrum -------------------------------------------------------------

/// "You gain life equal to the damage dealt to you this turn. Simulacrum
/// deals damage to target creature you control equal to the damage dealt to
/// you this turn."
#[test]
fn simulacrum_turns_damage_taken_into_life_and_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, SIMULACRUM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).life, 17);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &SIMULACRUM, vec![Target::Object(angel)]));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

// ----- Sinkhole ---------------------------------------------------------------

/// "Destroy target land."
#[test]
fn sinkhole_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SINKHOLE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast_pool(&s, &SINKHOLE, vec![Target::Object(forest)]));
    assert!(in_graveyard(&s, P1, &FOREST));
}

// ----- Skymarch Bloodletter ---------------------------------------------------

/// "Flying. When this creature enters, target opponent loses 1 life and you
/// gain 1 life."
#[test]
fn skymarch_bloodletter_drains_one_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SKYMARCH_BLOODLETTER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &SKYMARCH_BLOODLETTER, vec![]));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(bf(&s, P0, &SKYMARCH_BLOODLETTER), Keyword::Flying));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Slay -------------------------------------------------------------------

/// "Destroy target green creature. It can't be regenerated. Draw a card."
#[test]
fn slay_destroys_a_green_creature_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[SLAY])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        try_cast(
            &s,
            P0,
            &SLAY,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SLAY, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Sleeper Agent ----------------------------------------------------------

/// "When this creature enters, target opponent gains control of it."
#[test]
fn sleeper_agent_goes_over_to_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[SLEEPER_AGENT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &SLEEPER_AGENT, vec![]));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let agent = bf(&s, P1, &SLEEPER_AGENT);
    assert_eq!(s.object(agent).unwrap().owner, P0);
}

/// "At the beginning of your upkeep, this creature deals 2 damage to you."
#[test]
fn sleeper_agent_hurts_its_controller_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SLEEPER_AGENT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Smallpox ---------------------------------------------------------------

/// "Each player loses 1 life, discards a card, sacrifices a creature of
/// their choice, then sacrifices a land of their choice."
#[test]
fn smallpox_takes_one_of_everything_from_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, SWAMP])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[SMALLPOX, ISLAND])
        .hand(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SMALLPOX, vec![]));
    for p in [P0, P1] {
        assert_eq!(s.player(p).life, 19);
        assert!(s.player(p).hand.is_empty());
        assert!(
            s.battlefield
                .iter()
                .all(|id| s.object(*id).unwrap().controller != p)
        );
    }
    assert!(in_graveyard(&s, P0, &SAVANNAH_LIONS));
    assert!(in_graveyard(&s, P1, &FOREST));
}

/// Ruling: all the creatures are sacrificed at the same time, so a creature
/// that sees another one die sees the other player's creature die too.
#[test]
fn smallpox_sacrifices_the_creatures_at_the_same_time() {
    let s = Scenario::new()
        .battlefield(P0, &[POISON_TIP_ARCHER, SWAMP])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[SMALLPOX, ISLAND])
        .hand(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mut s = resolve_top(&cast_pool(&s, &SMALLPOX, vec![]));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(in_graveyard(&s, P0, &POISON_TIP_ARCHER));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(
        s.player(P1).life,
        18,
        "Smallpox's 1 and the Archer saw the Bear Cub die"
    );
}

// ----- Sorcerer of the Fang ---------------------------------------------------

/// "{5}{B}, {T}: This creature deals 2 damage to target opponent or
/// planeswalker."
#[test]
fn sorcerer_of_the_fang_pings_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERER_OF_THE_FANG])
        .mana(P0, ManaType::Black, 6)
        .build();
    let sorcerer = bf(&s, P0, &SORCERER_OF_THE_FANG);
    let i = ability_index(&s, sorcerer, "2 damage");
    assert!(
        activate(
            &s,
            P0,
            sorcerer,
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
            sorcerer,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

// ----- Sorceress Queen --------------------------------------------------------

/// "{T}: Target creature other than this creature has base power and
/// toughness 0/2 until end of turn."
#[test]
fn sorceress_queen_makes_a_creature_zero_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERESS_QUEEN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let queen = bf(&s, P0, &SORCERESS_QUEEN);
    assert!(
        activate(
            &s,
            P0,
            queen,
            0,
            vec![Target::Object(queen)],
            Payment::default()
        )
        .is_err()
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            queen,
            0,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, angel), (0, 2));
}

// ----- Sorin's Guide ----------------------------------------------------------

/// "When this creature enters, you may search your library and/or graveyard
/// for a card named Sorin, Vampire Lord, reveal it, and put it into your
/// hand."
#[test]
fn sorins_guide_fetches_sorin_vampire_lord() {
    let s = Scenario::new()
        .hand(P0, &[SORINS_GUIDE])
        .library(P0, &[SWAMP, SORIN_VAMPIRE_LORD, SWAMP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &SORINS_GUIDE, vec![])));
    let s = option(&option(&s, P0, 1), P0, 0); // yes; the library
    let sorin = find_in_library(&s, P0, &SORIN_VAMPIRE_LORD).unwrap();
    let s = choose(&s, P0, vec![sorin]);
    assert!(s.find_in_hand(P0, &SORIN_VAMPIRE_LORD).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Sorin's Thirst ---------------------------------------------------------

/// "Sorin's Thirst deals 2 damage to target creature and you gain 2 life."
#[test]
fn sorins_thirst_kills_a_bear_and_gains_two() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SORINS_THIRST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SORINS_THIRST, vec![Target::Object(bear)]));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Sorin's Vengeance ------------------------------------------------------

/// "Sorin's Vengeance deals 10 damage to target player or planeswalker and
/// you gain 10 life."
#[test]
fn sorins_vengeance_deals_ten_and_gains_ten() {
    let s = Scenario::new()
        .hand(P0, &[SORINS_VENGEANCE])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &SORINS_VENGEANCE, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 10);
    assert_eq!(s.player(P0).life, 30);
}

// ----- Sorin, Imperious Bloodlord ---------------------------------------------

/// "+1: Target creature you control gains deathtouch and lifelink until end
/// of turn. If it's a Vampire, put a +1/+1 counter on it."
#[test]
fn sorin_imperious_bloodlord_arms_a_creature_and_grows_a_vampire() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SORIN_IMPERIOUS_BLOODLORD, SKYMARCH_BLOODLETTER, BEAR_CUB],
        )
        .build();
    let bat = bf(&s, P0, &SKYMARCH_BLOODLETTER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let text = "+1: Target creature you control gains";
    let vampire = resolve_top(&liliana_ability(
        &s,
        &SORIN_IMPERIOUS_BLOODLORD,
        text,
        vec![Target::Object(bat)],
    ));
    assert!(vampire.has_keyword(bat, Keyword::Deathtouch));
    assert!(vampire.has_keyword(bat, Keyword::Lifelink));
    assert_eq!(pt(&vampire, bat), (3, 3));
    assert_eq!(liliana_loyalty(&vampire, &SORIN_IMPERIOUS_BLOODLORD), 5);
    let other = resolve_top(&liliana_ability(
        &s,
        &SORIN_IMPERIOUS_BLOODLORD,
        text,
        vec![Target::Object(bear)],
    ));
    assert!(other.has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(pt(&other, bear), (2, 2));
}

/// "+1: You may sacrifice a Vampire. When you do, Sorin deals 3 damage to
/// any target and you gain 3 life."
#[test]
fn sorin_imperious_bloodlord_sacrifices_a_vampire_for_three() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SORIN_IMPERIOUS_BLOODLORD, SKYMARCH_BLOODLETTER, BEAR_CUB],
        )
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &SORIN_IMPERIOUS_BLOODLORD,
        "+1: You may sacrifice a Vampire",
        vec![],
    ));
    let bat = bf(&s, P0, &SKYMARCH_BLOODLETTER);
    let s = choose(&s, P0, vec![bat]);
    assert!(in_graveyard(&s, P0, &SKYMARCH_BLOODLETTER));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// "−3: You may put a Vampire creature card from your hand onto the
/// battlefield."
#[test]
fn sorin_imperious_bloodlord_puts_a_vampire_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_IMPERIOUS_BLOODLORD])
        .hand(P0, &[SKYMARCH_BLOODLETTER, BEAR_CUB])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &SORIN_IMPERIOUS_BLOODLORD,
        "−3:",
        vec![],
    ));
    let bat = s.find_in_hand(P0, &SKYMARCH_BLOODLETTER).unwrap();
    assert_eq!(offered_cards(&s), vec![bat]);
    let s = choose(&s, P0, vec![bat]);
    assert!(s.find_on_battlefield(P0, &SKYMARCH_BLOODLETTER).is_some());
    assert_eq!(liliana_loyalty(&s, &SORIN_IMPERIOUS_BLOODLORD), 1);
}

// ----- Sorin, Vampire Lord ----------------------------------------------------

/// "+1: Up to one target creature gets +2/+0 until end of turn."
#[test]
fn sorin_vampire_lord_pumps_up_to_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_VAMPIRE_LORD, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&liliana_ability(
        &s,
        &SORIN_VAMPIRE_LORD,
        "+1:",
        vec![Target::Object(bear)],
    ));
    assert_eq!(pt(&s, bear), (4, 2));
    assert_eq!(liliana_loyalty(&s, &SORIN_VAMPIRE_LORD), 5);
}

/// "−2: Sorin deals 4 damage to any target. You gain 4 life."
#[test]
fn sorin_vampire_lord_deals_four_and_gains_four() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_VAMPIRE_LORD])
        .build();
    let s = resolve_top(&liliana_ability(
        &s,
        &SORIN_VAMPIRE_LORD,
        "−2:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

/// "−8: Until end of turn, each Vampire you control gains '{T}: Gain control
/// of target creature.'"
#[test]
fn sorin_vampire_lord_lets_vampires_steal_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_VAMPIRE_LORD, SKYMARCH_BLOODLETTER])
        .counters(P0, &SORIN_VAMPIRE_LORD, CounterKind::Loyalty, 4)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_top(&liliana_ability(&s, &SORIN_VAMPIRE_LORD, "−8:", vec![]));
    let bat = bf(&s, P0, &SKYMARCH_BLOODLETTER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, bat, "Gain control of target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bat,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(angel).unwrap().controller, P0);
}

// ----- Soul Bleed -------------------------------------------------------------

/// "At the beginning of the upkeep of enchanted creature's controller, that
/// player loses 1 life."
#[test]
fn soul_bleed_drains_the_creatures_controller_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SOUL_BLEED, P1, &BEAR_CUB)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Soul Feast -------------------------------------------------------------

/// "Target player loses 4 life and you gain 4 life."
#[test]
fn soul_feast_drains_four() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_FEAST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &SOUL_FEAST, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

// ----- Soul Salvage -----------------------------------------------------------

/// "Return up to two target creature cards from your graveyard to your
/// hand."
#[test]
fn soul_salvage_returns_two_creature_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .hand(P0, &[SOUL_SALVAGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SOUL_SALVAGE,
            vec![Target::Object(swamp)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_pool(
        &s,
        &SOUL_SALVAGE,
        vec![Target::Object(bear), Target::Object(angel)],
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &SWAMP));
}

// ----- Soul of Innistrad ------------------------------------------------------

/// "Deathtouch. {3}{B}{B}: Return up to three target creature cards from
/// your graveyard to your hand."
#[test]
fn soul_of_innistrad_returns_creatures_from_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_INNISTRAD])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let soul = bf(&s, P0, &SOUL_OF_INNISTRAD);
    assert!(s.has_keyword(soul, Keyword::Deathtouch));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, soul, "{3}{B}{B}: Return");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            soul,
            i,
            vec![Target::Object(bear), Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "{3}{B}{B}, Exile this card from your graveyard: Return up to three
/// target creature cards from your graveyard to your hand."
#[test]
fn soul_of_innistrad_returns_creatures_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SOUL_OF_INNISTRAD, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_INNISTRAD).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, soul, "Exile this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            soul,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    exiled(&s, &SOUL_OF_INNISTRAD);
}

// ----- Sovereign's Bite -------------------------------------------------------

/// "Target player loses 3 life and you gain 3 life."
#[test]
fn sovereigns_bite_drains_three() {
    let s = Scenario::new()
        .hand(P0, &[SOVEREIGNS_BITE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &SOVEREIGNS_BITE, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Spineless Thug ---------------------------------------------------------

/// "This creature can't block."
#[test]
fn spineless_thug_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SPINELESS_THUG])
        .build();
    let thug = bf(&s, P1, &SPINELESS_THUG);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = advance_until(&attack_with(&s, &[lions]), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: thug,
                    attacker: lions,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Spirit of Malevolence --------------------------------------------------

/// "When this creature dies, each opponent loses 1 life and you gain 1
/// life."
#[test]
fn spirit_of_malevolence_drains_one_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIRIT_OF_MALEVOLENCE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spirit = bf(&s, P0, &SPIRIT_OF_MALEVOLENCE);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(spirit)],
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Stab Wound -------------------------------------------------------------

/// "Enchanted creature gets -2/-2. At the beginning of the upkeep of
/// enchanted creature's controller, that player loses 2 life."
#[test]
fn stab_wound_shrinks_and_bleeds_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &STAB_WOUND, P1, &SERRA_ANGEL)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (2, 2));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Stabbing Pain ----------------------------------------------------------

/// "Target creature gets -1/-1 until end of turn. Tap that creature."
#[test]
fn stabbing_pain_shrinks_and_taps() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STABBING_PAIN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(&s, &STABBING_PAIN, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, angel), (3, 3));
    assert!(s.object(angel).unwrap().tapped);
}

// ----- Stain the Mind ---------------------------------------------------------

/// "Choose a nonland card name. Search target player's graveyard, hand, and
/// library for any number of cards with that name and exile them. Then that
/// player shuffles."
#[test]
fn stain_the_mind_exiles_every_copy_of_a_name() {
    let s = Scenario::new()
        .hand(P0, &[STAIN_THE_MIND])
        .hand(P1, &[BEAR_CUB, SWAMP])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &STAIN_THE_MIND, vec![Target::Player(P1)]));
    let s = name(&s, P0, "Bear Cub");
    let bears = offered_cards(&s);
    assert_eq!(bears.len(), 3);
    let s = choose(&s, P0, bears);
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| oracle(&s, **id) == BEAR_CUB)
            .count(),
        3
    );
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
}

// ----- Stitcher's Supplier ----------------------------------------------------

/// "When this creature enters or dies, mill three cards."
#[test]
fn stitchers_supplier_mills_three_on_entering_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[STITCHERS_SUPPLIER, LIGHTNING_BOLT])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &STITCHERS_SUPPLIER, vec![])));
    assert_eq!(s.player(P0).library.len(), 4);
    let supplier = bf(&s, P0, &STITCHERS_SUPPLIER);
    let s = resolve_top(&cast_pool(
        &s,
        &LIGHTNING_BOLT,
        vec![Target::Object(supplier)],
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Strands of Night -------------------------------------------------------

/// "{B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from
/// your graveyard to the battlefield."
#[test]
fn strands_of_night_reanimates_for_a_swamp_and_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STRANDS_OF_NIGHT, SWAMP])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let strands = bf(&s, P0, &STRANDS_OF_NIGHT);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let swamp = bf(&s, P0, &SWAMP);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(swamp)],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate(&s, P0, strands, 0, vec![Target::Object(angel)], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert_eq!(s.player(P0).life, 18);
}

// ----- Strangling Spores ------------------------------------------------------

/// "Target creature gets -3/-3 until end of turn."
#[test]
fn strangling_spores_shrinks_by_three() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STRANGLING_SPORES])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &STRANGLING_SPORES,
        vec![Target::Object(angel)],
    ));
    assert_eq!(pt(&s, angel), (1, 1));
}

// ----- Stromgald Cabal --------------------------------------------------------

/// "{T}, Pay 1 life: Counter target white spell."
#[test]
fn stromgald_cabal_counters_a_white_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STROMGALD_CABAL])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let lions = spell_at(&s, 0);
    let cabal = bf(&s, P0, &STROMGALD_CABAL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cabal,
            0,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P0).life, 19);
}

// ----- Stronghold Assassin ----------------------------------------------------

/// "{T}, Sacrifice a creature: Destroy target nonblack creature."
#[test]
fn stronghold_assassin_trades_a_creature_for_a_nonblack_one() {
    let s = Scenario::new()
        .battlefield(P0, &[STRONGHOLD_ASSASSIN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, STRONGHOLD_ASSASSIN])
        .build();
    let assassin = bf(&s, P0, &STRONGHOLD_ASSASSIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let black = bf(&s, P1, &STRONGHOLD_ASSASSIN);
    let sacrifice = |bear| Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    assert!(
        activate(
            &s,
            P0,
            assassin,
            0,
            vec![Target::Object(black)],
            sacrifice(bear)
        )
        .is_err()
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assassin,
            0,
            vec![Target::Object(angel)],
            sacrifice(bear),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

// ----- Stronghold Discipline --------------------------------------------------

/// "Each player loses 1 life for each creature they control."
#[test]
fn stronghold_discipline_costs_a_life_per_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[STRONGHOLD_DISCIPLINE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_pool(&s, &STRONGHOLD_DISCIPLINE, vec![]));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Stupor -----------------------------------------------------------------

/// "Target opponent discards a card at random, then discards a card."
#[test]
fn stupor_discards_one_at_random_then_one_chosen() {
    let s = Scenario::new()
        .hand(P0, &[STUPOR])
        .hand(P1, &[BEAR_CUB, SWAMP, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &STUPOR, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).hand.len(), 2);
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

// ----- Swarm of Rats ----------------------------------------------------------

/// "Swarm of Rats's power is equal to the number of Rats you control."
#[test]
fn swarm_of_rats_counts_your_rats() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARM_OF_RATS, SWARM_OF_RATS])
        .battlefield(P1, &[SWARM_OF_RATS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &SWARM_OF_RATS)), (2, 1));
    assert_eq!(pt(&s, bf(&s, P1, &SWARM_OF_RATS)), (1, 1));
}

// ----- Syphon Sliver ----------------------------------------------------------

/// "Sliver creatures you control have lifelink."
#[test]
fn syphon_sliver_gives_your_slivers_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[SYPHON_SLIVER, BEAR_CUB])
        .battlefield(P1, &[SYPHON_SLIVER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SYPHON_SLIVER), Keyword::Lifelink));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Lifelink));
}

// ----- Tainted Aether ---------------------------------------------------------

/// "Whenever a creature enters, its controller sacrifices a creature or land
/// of their choice."
#[test]
fn tainted_aether_makes_the_creatures_controller_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[TAINTED_AETHER, SWAMP])
        .hand(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast_pool(&s, &BEAR_CUB, vec![])));
    let swamp = bf(&s, P0, &SWAMP);
    let s = choose(&s, P0, vec![swamp]);
    assert!(in_graveyard(&s, P0, &SWAMP));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

// ----- Taste of Blood ---------------------------------------------------------

/// "Taste of Blood deals 1 damage to target player or planeswalker and you
/// gain 1 life."
#[test]
fn taste_of_blood_pings_and_gains_one() {
    let s = Scenario::new()
        .hand(P0, &[TASTE_OF_BLOOD])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &TASTE_OF_BLOOD, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ----- Tattered Mummy ---------------------------------------------------------

/// "When this creature dies, each opponent loses 2 life."
#[test]
fn tattered_mummy_costs_each_opponent_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TATTERED_MUMMY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mummy = bf(&s, P0, &TATTERED_MUMMY);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(mummy)]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Tenacious Dead ---------------------------------------------------------

/// "When this creature dies, you may pay {1}{B}. If you do, return it to the
/// battlefield tapped under its owner's control."
#[test]
fn tenacious_dead_returns_tapped_for_two_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TENACIOUS_DEAD])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let dead = bf(&s, P0, &TENACIOUS_DEAD);
    let s = resolve_top(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Object(dead)]));
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(in_graveyard(&declined, P0, &TENACIOUS_DEAD));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let dead = bf(&s, P0, &TENACIOUS_DEAD);
    assert!(s.object(dead).unwrap().tapped);
}

// ----- Tendrils of Corruption -------------------------------------------------

/// "Tendrils of Corruption deals X damage to target creature and you gain X
/// life, where X is the number of Swamps you control."
#[test]
fn tendrils_of_corruption_scales_with_swamps() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TENDRILS_OF_CORRUPTION])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_pool(
        &s,
        &TENDRILS_OF_CORRUPTION,
        vec![Target::Object(angel)],
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Terror -----------------------------------------------------------------

/// "Destroy target nonartifact, nonblack creature. It can't be regenerated."
#[test]
fn terror_destroys_a_nonblack_creature_through_regeneration() {
    let s = Scenario::new()
        .battlefield(P1, &[RIVER_BOA, STRONGHOLD_ASSASSIN])
        .hand(P0, &[TERROR])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Green, 1)
        .build();
    let black = bf(&s, P1, &STRONGHOLD_ASSASSIN);
    assert!(
        try_cast(
            &s,
            P0,
            &TERROR,
            vec![Target::Object(black)],
            Payment::from_pool()
        )
        .is_err()
    );
    let boa = bf(&s, P1, &RIVER_BOA);
    let s = cast_pool(&s, &TERROR, vec![Target::Object(boa)]);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, boa, "Regenerate");
    let s = resolve_top(&activate(&s, P1, boa, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &RIVER_BOA));
}

// ----- The Wretched -----------------------------------------------------------

/// "At end of combat, gain control of all creatures blocking this creature
/// for as long as you control this creature."
#[test]
fn the_wretched_takes_its_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WRETCHED])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let wretched = bf(&s, P0, &THE_WRETCHED);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&attack_with(&s, &[wretched]), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, wretched);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
}

#[test]
fn the_wretched_blocking_takes_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WRETCHED])
        .battlefield(P1, &[MINOTAUR_ABOMINATION])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let wretched = bf(&s, P0, &THE_WRETCHED);
    let minotaur = bf(&s, P1, &MINOTAUR_ABOMINATION);
    let s = attack(&s, P1, &[minotaur], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, wretched, minotaur);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.object(minotaur).unwrap().controller, P1);
}

// ----- Thieves' Guild Enforcer ------------------------------------------------

/// "Whenever this creature or another Rogue you control enters, each
/// opponent mills two cards."
#[test]
fn thieves_guild_enforcer_mills_on_rogues_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEVES_GUILD_ENFORCER])
        .hand(P0, &[THIEVES_GUILD_ENFORCER])
        .library(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_pool(&s, &THIEVES_GUILD_ENFORCER, vec![]));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

/// "As long as an opponent has eight or more cards in their graveyard, this
/// creature gets +2/+1 and has deathtouch."
#[test]
fn thieves_guild_enforcer_grows_with_eight_opposing_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEVES_GUILD_ENFORCER])
        .graveyard(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .build();
    let enforcer = bf(&s, P0, &THIEVES_GUILD_ENFORCER);
    assert_eq!(pt(&s, enforcer), (1, 1));
    assert!(!s.has_keyword(enforcer, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[THIEVES_GUILD_ENFORCER])
        .graveyard(
            P1,
            &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .build();
    let enforcer = bf(&s, P0, &THIEVES_GUILD_ENFORCER);
    assert_eq!(pt(&s, enforcer), (3, 2));
    assert!(s.has_keyword(enforcer, Keyword::Deathtouch));
}

// ----- Thirsting Bloodlord ----------------------------------------------------

/// "Other Vampires you control get +1/+1."
#[test]
fn thirsting_bloodlord_pumps_other_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[THIRSTING_BLOODLORD, SKYMARCH_BLOODLETTER, BEAR_CUB])
        .battlefield(P1, &[SKYMARCH_BLOODLETTER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &THIRSTING_BLOODLORD)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &SKYMARCH_BLOODLETTER)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &SKYMARCH_BLOODLETTER)), (2, 2));
}

// ----- Thornbow Archer --------------------------------------------------------

/// "Whenever this creature attacks, each opponent who doesn't control an Elf
/// loses 1 life."
#[test]
fn thornbow_archer_bleeds_an_opponent_without_elves() {
    let s = Scenario::new().battlefield(P0, &[THORNBOW_ARCHER]).build();
    let archer = bf(&s, P0, &THORNBOW_ARCHER);
    let s = resolve_top(&attack_with(&s, &[archer]));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn thornbow_archer_spares_an_opponent_with_an_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNBOW_ARCHER])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let archer = bf(&s, P0, &THORNBOW_ARCHER);
    let s = resolve_top(&attack_with(&s, &[archer]));
    assert_eq!(s.player(P1).life, 20);
}

// ----- Rulings ----------------------------------------------------------------

/// Passes priority until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn hidden_horror_is_sacrificed_without_a_creature_card_to_discard() {
    // Ruling: if you can't perform the other action, you must sacrifice it.
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_HORROR, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &HIDDEN_HORROR, vec![]));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(in_graveyard(&s, P0, &HIDDEN_HORROR));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn hidden_horror_is_sacrificed_when_the_discard_is_declined() {
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_HORROR, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &HIDDEN_HORROR, vec![]));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(in_graveyard(&s, P0, &HIDDEN_HORROR));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn hypnotic_specter_does_not_trigger_when_its_damage_is_prevented() {
    let s = Scenario::new()
        .battlefield(P0, &[HYPNOTIC_SPECTER])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[HOLY_DAY, FOREST])
        .build();
    let specter = bf(&s, P0, &HYPNOTIC_SPECTER);
    let plains = bf(&s, P1, &PLAINS);
    let s = attack_with(&s, &[specter]);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &HOLY_DAY, vec![], Payment::tap(&[plains])));
    let s = through_end_of_combat(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.player(P1).graveyard.len() == 1, "only Holy Day");
}

#[test]
fn hypnotic_specter_does_not_trigger_when_damage_is_redirected_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HYPNOTIC_SPECTER])
        .battlefield(P1, &[KJELDORAN_ROYAL_GUARD])
        .hand(P1, &[FOREST])
        .build();
    let specter = bf(&s, P0, &HYPNOTIC_SPECTER);
    let guard = bf(&s, P1, &KJELDORAN_ROYAL_GUARD);
    let s = attack_with(&s, &[specter]);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, guard, 0, vec![], Payment::default()).unwrap());
    let s = through_end_of_combat(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.object(guard).unwrap().damage, 2);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn sengir_vampire_grows_when_a_creature_it_damaged_earlier_dies_to_another_source() {
    let wall = CardDefinition::creature(
        OracleId::new("test-flying-wall"),
        "Test Flying Wall",
        "{0}",
        &["Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Flying]);
    let s = Scenario::new()
        .battlefield(P0, &[SENGIR_VAMPIRE, MOUNTAIN])
        .permanent(P1, wall)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let vampire = bf(&s, P0, &SENGIR_VAMPIRE);
    let guard = s.find_on_battlefield_named(P1, "Test Flying Wall").unwrap();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = attack_with(&s, &[vampire]);
    let s = to_blockers(&s);
    let s = blocks(&s, &[(guard, vampire)]);
    let s = through_end_of_combat(&s);
    assert_eq!(s.object(guard).unwrap().damage, 4);
    assert_eq!(pt(&s, vampire), (4, 4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(guard)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.object(guard).is_none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, vampire), (5, 5));
}

#[test]
fn sengir_vampire_ignores_a_creature_it_did_not_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SENGIR_VAMPIRE, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let vampire = bf(&s, P0, &SENGIR_VAMPIRE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.stack.is_empty());
    assert_eq!(pt(&s, vampire), (4, 4));
}

#[test]
fn severed_legion_can_only_be_blocked_by_artifact_or_black_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVERED_LEGION])
        .battlefield(P1, &[BEAR_CUB, DRUDGE_SKELETONS, ORNITHOPTER])
        .build();
    let legion = bf(&s, P0, &SEVERED_LEGION);
    let bear = bf(&s, P1, &BEAR_CUB);
    let skeleton = bf(&s, P1, &DRUDGE_SKELETONS);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = to_blockers(&attack_with(&s, &[legion]));
    let try_block = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: legion,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bear).is_err(), "green creature");
    assert!(try_block(skeleton).is_ok(), "black creature");
    assert!(try_block(thopter).is_ok(), "artifact creature");
}

#[test]
fn ascendant_evincar_shrinks_itself_when_it_stops_being_black() {
    let bleach = CardDefinition::instant(OracleId::new("test-bleach"), "Test Bleach", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![]),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ASCENDANT_EVINCAR])
        .card_in_hand(P0, bleach)
        .mana(P0, ManaType::Black, 1)
        .build();
    let evincar = bf(&s, P0, &ASCENDANT_EVINCAR);
    assert_eq!(pt(&s, evincar), (3, 3));
    let spell = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(evincar)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, evincar), (2, 2));
}

#[test]
fn underworld_dreams_pings_once_for_each_card_an_opponent_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[UNDERWORLD_DREAMS])
        .hand(P1, &[DIVINATION])
        .unknown_library(P1, 3)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P1, &DIVINATION, vec![], Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn mortal_combat_checks_again_when_its_trigger_resolves() {
    // Ruling: an intervening "if"; exiling a creature card in response leaves
    // nineteen, so the trigger does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[MORTAL_COMBAT, FOREST, FOREST])
        .hand(P0, &[RETURN_TO_NATURE])
        .graveyard(P0, &vec![BEAR_CUB; 20])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let card = s.find_in_hand(P0, &RETURN_TO_NATURE).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(cub)])
            .payment(Payment::tap(&forests))
            .mode(Some(2))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).status, PlayerStatus::InGame);
}

#[test]
fn consume_spirit_deals_x_and_gains_x() {
    let s = Scenario::new()
        .hand(P0, &[CONSUME_SPIRIT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_hand(P0, &CONSUME_SPIRIT).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .x(3)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn consume_spirit_only_lets_black_mana_pay_for_x() {
    // {X}{1}{B} with X = 2: only the {1} may be paid with another color.
    let cast_with = |black: u32, red: u32| {
        let s = Scenario::new()
            .hand(P0, &[CONSUME_SPIRIT])
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Red, red)
            .build();
        let card = s.find_in_hand(P0, &CONSUME_SPIRIT).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(1, 3).is_err(), "red mana can't pay for X");
    assert!(cast_with(3, 1).is_ok(), "red pays the generic part");
}

#[test]
fn consume_spirit_gains_life_even_when_the_damage_is_prevented() {
    // Ruling: the life gained is the X chosen, not the damage dealt.
    let s = Scenario::new()
        .battlefield(P1, &[CIRCLE_OF_PROTECTION_BLACK, PLAINS])
        .hand(P0, &[CONSUME_SPIRIT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let circle = bf(&s, P1, &CIRCLE_OF_PROTECTION_BLACK);
    let plains = bf(&s, P1, &PLAINS);
    let card = s.find_in_hand(P0, &CONSUME_SPIRIT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(3)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, circle, 0, vec![], Payment::tap(&[plains])).unwrap());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20, "prevented");
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn consume_spirit_does_nothing_if_its_target_became_illegal() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .hand(P0, &[CONSUME_SPIRIT])
        .hand(P1, &[UNSUMMON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let card = s.find_in_hand(P0, &CONSUME_SPIRIT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .x(3)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(bear)],
        Payment::tap(&[island]),
    );
    let s = settle(&s);
    assert_eq!(
        s.player(P0).life,
        20,
        "the spell was countered on resolution"
    );
}

/// Ruling: if the creature stops being a creature before the end step, it is
/// still destroyed when the delayed trigger resolves if it didn't attack.
#[test]
fn nettling_imp_destroys_a_permanent_that_stopped_being_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NETTLING_IMP])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[IMPRISONED_IN_THE_MOON])
        .mana(P1, ManaType::Blue, 3)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let imp = bf(&s, P0, &NETTLING_IMP);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            imp,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &IMPRISONED_IN_THE_MOON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.characteristics(bear).unwrap().is_creature());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

/// Necropotence exiles a discarded card only from the graveyard: Obstinate
/// Baloth discarded to an opponent's Mind Rot goes onto the battlefield and
/// stays; the Forest discarded with it is exiled.
#[test]
fn necropotence_leaves_a_card_discarded_to_the_battlefield() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NECROPOTENCE])
        .hand(P0, &[OBSTINATE_BALOTH, FOREST])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &OBSTINATE_BALOTH).is_some());
    assert!(!in_graveyard(&s, P0, &FOREST));
    assert_eq!(s.exile.len(), 1, "only the Forest is exiled");
}

/// Carrion Grub: a graveyard whose greatest power is negative lowers nothing
/// (107.1b).
#[test]
fn carrion_grub_isnt_shrunk_by_a_negative_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRION_GRUB])
        .graveyard(P0, &[CHAR_RUMBLER])
        .build();
    let grub = s.find_on_battlefield(P0, &CARRION_GRUB).unwrap();
    assert_eq!(s.power(grub), Some(0));
}

/// Ruling: The Wretched regenerating was removed from combat, so no creature
/// is blocking it at end of combat (rule 506.4).
#[test]
fn the_wretched_takes_nothing_once_it_left_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_WRETCHED, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DARK_DABBLING, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .build();
    let wretched = bf(&s, P0, &THE_WRETCHED);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = to_declare_blockers(&attack(&s, P0, &[wretched], P1));
    let s = block(&s, P1, angel, wretched);
    let on = || vec![Target::Object(wretched)];
    let s = resolve_top(&cast(&s, P0, &DARK_DABBLING, on(), Payment::tap(&swamps)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        on(),
        Payment::tap(&[mountain]),
    ));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert!(s.object(wretched).is_some_and(|o| !o.is_attacking()));
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().controller, P1);
}
