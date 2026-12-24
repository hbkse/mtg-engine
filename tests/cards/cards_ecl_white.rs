//! Behaviour tests for the white Lorwyn Eclipsed (ECL) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn kithkin(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{W}",
        &["Kithkin"],
        1,
        1,
    )
}

/// The objects `player` controls named `name` (tokens included).
fn named_permanents(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// The card with this oracle id in `player`'s library.
fn in_library(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.player(player)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in {player}'s library"))
}

/// Passes priority until player 0 declares attackers.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Player 0 attacks player 1 with `attackers`, nobody blocks, and combat
/// ends.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&to_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
}

/// Casts `card` from player 0's hand, paying with every untapped Plains
/// they control, and resolves it.
fn cast_with_plains(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let plains: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &PLAINS)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .collect();
    resolve_top(&cast(s, P0, card, targets, Payment::tap(&plains)))
}

/// Adept Watershaper: "Other tapped creatures you control have
/// indestructible."
#[test]
fn adept_watershaper_gives_other_tapped_creatures_you_control_indestructible() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[ADEPT_WATERSHAPER, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .build();
    let shaper = s.find_on_battlefield(P0, &ADEPT_WATERSHAPER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    assert!(!s.has_keyword(cub, Keyword::Indestructible), "untapped");
    assert!(!s.has_keyword(shaper, Keyword::Indestructible), "other");
    assert!(!s.has_keyword(angel, Keyword::Indestructible), "yours only");
}

const AJANI: OracleId = AJANI_OUTLAND_CHAPERONE;

/// Ajani +1: "Create a 1/1 green and white Kithkin creature token."
#[test]
fn ajani_plus_one_creates_a_kithkin() {
    let s = Scenario::new().battlefield(P0, &[AJANI]).build();
    let ajani = s.find_on_battlefield(P0, &AJANI).unwrap();
    let plus = ability_index(&s, ajani, "+1:");
    let s = resolve_top(&activate(&s, P0, ajani, plus, vec![], Payment::default()).unwrap());
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 1);
    let ajani = s.object(ajani).unwrap();
    assert_eq!(ajani.counter(&CounterKind::Loyalty), 4);
}

/// Ajani −2: "Ajani deals 4 damage to target tapped creature."
#[test]
fn ajani_minus_two_deals_four_damage_to_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let minus = ability_index(&s, ajani, "−2:");
    assert!(
        activate(
            &s,
            P0,
            ajani,
            minus,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err(),
        "untapped"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ajani,
            minus,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Ajani −8: "Look at the top X cards of your library, where X is your
/// life total. You may put any number of nonland permanent cards with mana
/// value 3 or less from among them onto the battlefield. Then shuffle."
#[test]
fn ajani_minus_eight_puts_cheap_permanents_from_the_top_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI])
        .counters(P0, &AJANI, CounterKind::Loyalty, 5)
        .life(P0, 3)
        .library(P0, &[BEAR_CUB, FOREST, SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI).unwrap();
    let minus = ability_index(&s, ajani, "−8:");
    let s = resolve_top(&activate(&s, P0, ajani, minus, vec![], Payment::default()).unwrap());
    let lions = in_library(&s, P0, &SAVANNAH_LIONS);
    let angel = in_library(&s, P0, &SERRA_ANGEL);
    let forest = in_library(&s, P0, &FOREST);
    for not_allowed in [lions, angel, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![not_allowed],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "the 4th card, mana value 5 and a land aren't choosable"
        );
    }
    let cub = in_library(&s, P0, &BEAR_CUB);
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Appeal to Eirdu: "Convoke"; "One or two target creatures each get +2/+1
/// until end of turn."
#[test]
fn appeal_to_eirdu_pumps_one_or_two_creatures_and_has_convoke() {
    let s = Scenario::new()
        .permanent(P0, kithkin("Kithkin A"))
        .permanent(P0, kithkin("Kithkin B"))
        .permanent(P0, kithkin("Kithkin C"))
        .permanent(P0, kithkin("Kithkin D"))
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[APPEAL_TO_EIRDU])
        .build();
    let convokers: Vec<ObjectId> = ["Kithkin A", "Kithkin B", "Kithkin C", "Kithkin D"]
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(convokers)],
        ..Payment::from_pool()
    };
    let two = resolve_top(&cast(
        &s,
        P0,
        &APPEAL_TO_EIRDU,
        vec![Target::Object(cub), Target::Object(lions)],
        payment.clone(),
    ));
    assert_eq!((two.power(cub), two.toughness(cub)), (Some(4), Some(3)));
    assert_eq!((two.power(lions), two.toughness(lions)), (Some(4), Some(2)));
    let one = resolve_top(&cast(
        &s,
        P0,
        &APPEAL_TO_EIRDU,
        vec![Target::Object(cub)],
        payment,
    ));
    assert_eq!(one.power(cub), Some(4));
    assert_eq!(one.power(lions), Some(2));
}

/// Bark of Doran: "Equipped creature gets +0/+1"; "Equip {1}"; toughness
/// greater than power: it assigns combat damage equal to its toughness.
#[test]
fn bark_of_doran_equipped_creature_deals_damage_by_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BARK_OF_DORAN, BEAR_CUB, PLAINS])
        .build();
    let bark = s.find_on_battlefield(P0, &BARK_OF_DORAN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let equip = s
        .abilities_of(bark)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bark,
            equip,
            vec![Target::Object(cub)],
            Payment::tap(&[plains]),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(3)));
    let s = attack_unblocked(&s, &[cub]);
    assert_eq!(s.player(P1).life, 17, "3 damage, its toughness");
}

/// Bark of Doran: an equipped creature whose toughness isn't greater than
/// its power assigns damage equal to its power as usual.
#[test]
fn bark_of_doran_doesnt_change_damage_when_power_is_greater() {
    let brute = CardDefinition::creature(
        OracleId::new("test-brute"),
        "Test Brute",
        "{2}",
        &["Giant"],
        4,
        2,
    );
    let s = Scenario::new()
        .permanent(P0, brute)
        .attached(P0, &BARK_OF_DORAN, P0, &OracleId::new("test-brute"))
        .build();
    let brute = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(4), Some(3)));
    let s = attack_unblocked(&s, &[brute]);
    assert_eq!(s.player(P1).life, 16, "4 damage, its power");
}

const BRIGID: OracleId = BRIGID_CLACHANS_HEART_BRIGID_DOUNS_MIND;

/// Brigid, Clachan's Heart: "Whenever this creature enters ..., create a
/// 1/1 green and white Kithkin creature token."
#[test]
fn brigid_creates_a_kithkin_as_she_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[BRIGID])
        .build();
    let s = resolve_top(&cast_with_plains(&s, &BRIGID, vec![]));
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 1);
}

/// Brigid, Clachan's Heart / Doun's Mind, just before player 0's first
/// main phase.
fn brigid_before_main(transformed: bool, land: OracleId) -> GameState {
    let sc = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[land, BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST]);
    let sc = if transformed {
        sc.battlefield_transformed(P0, &[BRIGID])
    } else {
        sc.battlefield(P0, &[BRIGID])
    };
    sc.build()
}

/// Brigid: "At the beginning of your first main phase, you may pay {G}. If
/// you do, transform Brigid."; Doun's Mind: "{T}: Add X {G} or X {W},
/// where X is the number of other creatures you control."
#[test]
fn brigid_transforms_for_g_and_taps_for_mana_per_other_creature() {
    let s = brigid_before_main(false, FOREST);
    let brigid = s.find_on_battlefield(P0, &BRIGID).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(face_name(&declined, brigid), "Brigid, Clachan's Heart");
    let s = pay(&s, P0, Some(Payment::tap(&[forest])));
    assert_eq!(face_name(&s, brigid), "Brigid, Doun's Mind");
    let white = activate_for_mana(&s, P0, brigid, 0, Payment::default(), ManaType::White).unwrap();
    assert_eq!(white.player(P0).mana_pool.get(ManaType::White), 2);
    let green = activate_for_mana(&s, P0, brigid, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Doun's Mind: "At the beginning of your first main phase, you may pay
/// {W}. If you do, transform Brigid." — and transforming into Clachan's
/// Heart makes a Kithkin.
#[test]
fn brigid_douns_mind_transforms_back_for_w_and_makes_a_kithkin() {
    let s = brigid_before_main(true, PLAINS);
    let brigid = s.find_on_battlefield(P0, &BRIGID).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert_eq!(face_name(&s, brigid), "Brigid, Clachan's Heart");
    let s = resolve_top(&s);
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 1);
}

/// Burdened Stoneback: "This creature enters with two -1/-1 counters on
/// it."; "{1}{W}, Remove a counter from this creature: Target creature
/// gains indestructible until end of turn. Activate only as a sorcery."
#[test]
fn burdened_stoneback_enters_with_counters_and_spends_them_on_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .hand(P0, &[BURDENED_STONEBACK])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURDENED_STONEBACK,
        vec![],
        Payment::tap(&plains[..2]),
    ));
    let stoneback = s.find_on_battlefield(P0, &BURDENED_STONEBACK).unwrap();
    assert_eq!(s.power(stoneback), Some(2));
    let index = ability_index(&s, stoneback, "Remove a counter");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            stoneback,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::tap(&plains[2..])
    };
    let s = resolve_top(
        &activate(&s, P0, stoneback, index, vec![Target::Object(cub)], payment).unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::Indestructible));
    assert_eq!(s.power(stoneback), Some(3), "a counter was removed");
}

/// Champion of the Clachan: "As an additional cost to cast this spell,
/// behold a Kithkin and exile it"; "Other Kithkin you control get +1/+1";
/// "When this creature leaves the battlefield, return the exiled card to
/// its owner's hand."
#[test]
fn champion_of_the_clachan_exiles_a_beheld_kithkin_and_returns_it() {
    let wrath = CardDefinition::sorcery(OracleId::new("test-wrath-clachan"), "Test Wrath", "{0}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().named("Champion of the Clachan"),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .permanent(P0, kithkin("Kithkin Soldier"))
        .card_in_hand(P0, kithkin("Kithkin Scout"))
        .card_in_hand(P0, wrath)
        .hand(P0, &[CHAMPION_OF_THE_CLACHAN])
        .build();
    let scout = s.find_in_hand_named(P0, "Kithkin Scout").unwrap();
    let soldier = s.find_on_battlefield_named(P0, "Kithkin Soldier").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &CHAMPION_OF_THE_CLACHAN,
            vec![],
            Payment::tap(&plains)
        )
        .is_err(),
        "nothing beheld"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Behold(scout)],
        ..Payment::tap(&plains)
    };
    let s = resolve_top(&cast(&s, P0, &CHAMPION_OF_THE_CLACHAN, vec![], payment));
    assert!(
        s.find_in_hand_named(P0, "Kithkin Scout").is_none(),
        "exiled"
    );
    assert_eq!(s.power(soldier), Some(2), "other Kithkin get +1/+1");
    let champion = s.find_on_battlefield(P0, &CHAMPION_OF_THE_CLACHAN).unwrap();
    assert_eq!(s.power(champion), Some(4), "not itself");
    let wrath = s.find_in_hand_named(P0, "Test Wrath").unwrap();
    let s = resolve_top(&cast_from(&s, P0, wrath, vec![], Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand_named(P0, "Kithkin Scout").is_some(),
        "the exiled card returns"
    );
}

/// Clachan Festival: "When this enchantment enters, create two 1/1 green
/// and white Kithkin creature tokens."; "{4}{W}: Create a 1/1 green and
/// white Kithkin creature token."
#[test]
fn clachan_festival_makes_two_kithkin_then_one_per_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[CLACHAN_FESTIVAL])
        .build();
    let s = resolve_top(&cast_with_plains(&s, &CLACHAN_FESTIVAL, vec![]));
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 2);
    let festival = s.find_on_battlefield(P0, &CLACHAN_FESTIVAL).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .add_to(&s);
    let plains: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &PLAINS)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .collect();
    let index = ability_index(&s, festival, "{4}{W}");
    let s = resolve_top(&activate(&s, P0, festival, index, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 3);
}

/// Crib Swap: "Changeling"; "Exile target creature. Its controller creates
/// a 1/1 colorless Shapeshifter creature token with changeling."
#[test]
fn crib_swap_exiles_a_creature_and_its_controller_gets_a_shapeshifter() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CRIB_SWAP])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_with_plains(&s, &CRIB_SWAP, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        s.object(exiled(&s, &SERRA_ANGEL)).unwrap().zone,
        Zone::Exile
    );
    let tokens = named_permanents(&s, P1, "Shapeshifter Token");
    assert_eq!(tokens.len(), 1);
    assert!(s.has_keyword(tokens[0], Keyword::Changeling));
    assert!(named_permanents(&s, P0, "Shapeshifter Token").is_empty());
}

/// Curious Colossus: "When this creature enters, each creature target
/// opponent controls loses all abilities, becomes a Coward in addition to
/// its other types, and has base power and toughness 1/1."
#[test]
fn curious_colossus_turns_the_opponents_creatures_into_cowards() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CURIOUS_COLOSSUS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_with_plains(&s, &CURIOUS_COLOSSUS, vec![]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let angel_now = s.characteristics(angel).unwrap();
    assert!(angel_now.has_subtype("Coward") && angel_now.has_subtype("Angel"));
    assert_eq!(s.power(cub), Some(2), "yours are unaffected");
    let colossus = s.find_on_battlefield(P0, &CURIOUS_COLOSSUS).unwrap();
    assert_eq!(s.power(colossus), Some(7));
}

const EIRDU: OracleId = EIRDU_CARRIER_OF_DAWN_ISILU_CARRIER_OF_TWILIGHT;

/// Eirdu: creature spells you cast have convoke (rule 610.5), so creatures
/// pay for them; a noncreature spell doesn't get it.
#[test]
fn eirdu_gives_creature_spells_convoke() {
    let s = Scenario::new()
        .battlefield(P0, &[EIRDU, LLANOWAR_ELVES])
        .hand(P0, &[BEAR_CUB, GIANT_GROWTH])
        .build();
    let eirdu = s.find_on_battlefield(P0, &EIRDU).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let convoke = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::from_pool()
    };
    // Eirdu (white) pays {1}, the Elves (green) pay {G}.
    let s2 = cast(&s, P0, &BEAR_CUB, vec![], convoke(vec![eirdu, elves]));
    assert!(s2.object(eirdu).unwrap().tapped && s2.object(elves).unwrap().tapped);
    let s2 = resolve_top(&s2);
    assert!(s2.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let err = try_cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(elves)],
        convoke(vec![eirdu]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Isilu: each other nontoken creature you control has persist.
#[test]
fn isilu_gives_other_nontoken_creatures_persist() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EIRDU])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let isilu = s.find_on_battlefield(P0, &EIRDU).unwrap();
    let has_persist = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| a.without_granter() == Ability::persist())
    };
    assert!(has_persist(bear));
    assert!(!has_persist(isilu));
}

/// Encumbered Reejerey: "This creature enters with three -1/-1 counters on
/// it."
#[test]
fn encumbered_reejerey_enters_with_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[ENCUMBERED_REEJEREY])
        .build();
    let s = cast_with_plains(&s, &ENCUMBERED_REEJEREY, vec![]);
    let reejerey = s.find_on_battlefield(P0, &ENCUMBERED_REEJEREY).unwrap();
    assert_eq!(
        (s.power(reejerey), s.toughness(reejerey)),
        (Some(2), Some(1))
    );
}

/// Encumbered Reejerey: "Whenever this creature becomes tapped while it
/// has a -1/-1 counter on it, remove a -1/-1 counter from it."
#[test]
fn encumbered_reejerey_sheds_a_counter_when_tapped_only_while_it_has_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCUMBERED_REEJEREY])
        .counters(P0, &ENCUMBERED_REEJEREY, CounterKind::MinusOneMinusOne, 2)
        .build();
    let reejerey = s.find_on_battlefield(P0, &ENCUMBERED_REEJEREY).unwrap();
    let s = attack(&to_attackers(&s), P0, &[reejerey], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let counters = s
        .object(reejerey)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne);
    assert_eq!(counters, 1);

    let s = Scenario::new()
        .battlefield(P0, &[ENCUMBERED_REEJEREY])
        .build();
    let reejerey = s.find_on_battlefield(P0, &ENCUMBERED_REEJEREY).unwrap();
    let s = attack(&to_attackers(&s), P0, &[reejerey], P1);
    assert!(s.stack.is_empty(), "no counter, no trigger");
}

/// Evershrike's Gift: "Enchanted creature gets +1/+0 and has flying."
#[test]
fn evershrikes_gift_gives_power_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EVERSHRIKES_GIFT, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Evershrike's Gift: "{1}{W}, Blight 2: Return this card from your
/// graveyard to your hand. Activate only as a sorcery."
#[test]
fn evershrikes_gift_returns_from_the_graveyard_for_a_blight() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, PLAINS, PLAINS])
        .graveyard(P0, &[EVERSHRIKES_GIFT])
        .build();
    let gift = s.find_in_graveyard(P0, &EVERSHRIKES_GIFT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, gift, "Blight 2");
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::tap(&plains)
    };
    let s = resolve_top(&activate(&s, P0, gift, index, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &EVERSHRIKES_GIFT).is_some());
    assert_eq!(s.power(angel), Some(2), "two -1/-1 counters");
}

/// Flock Impostor: "Flash"; "Flying"; "When this creature enters, return
/// up to one other target creature you control to its owner's hand."
#[test]
fn flock_impostor_returns_another_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FLOCK_IMPOSTOR])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_with_plains(&s, &FLOCK_IMPOSTOR, vec![]);
    let impostor = s.find_on_battlefield(P0, &FLOCK_IMPOSTOR).unwrap();
    assert!(s.has_keyword(impostor, Keyword::Flash) && s.has_keyword(impostor, Keyword::Flying));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Gallant Fowlknight: "When this creature enters, creatures you control
/// get +1/+0 until end of turn. Kithkin creatures you control also gain
/// first strike until end of turn."
#[test]
fn gallant_fowlknight_pumps_the_team_and_gives_kithkin_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .permanent(P0, kithkin("Kithkin Soldier"))
        .hand(P0, &[GALLANT_FOWLKNIGHT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let soldier = s.find_on_battlefield_named(P0, "Kithkin Soldier").unwrap();
    let s = resolve_top(&cast_with_plains(&s, &GALLANT_FOWLKNIGHT, vec![]));
    let knight = s.find_on_battlefield(P0, &GALLANT_FOWLKNIGHT).unwrap();
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(soldier), Some(2));
    assert_eq!(s.power(knight), Some(4));
    assert!(s.has_keyword(soldier, Keyword::FirstStrike));
    assert!(
        s.has_keyword(knight, Keyword::FirstStrike),
        "it's a Kithkin"
    );
    assert!(!s.has_keyword(cub, Keyword::FirstStrike));
}

/// Goldmeadow Nomad: "{W}, Exile this card from your graveyard: Create a
/// 1/1 green and white Kithkin creature token. Activate only as a sorcery."
#[test]
fn goldmeadow_nomad_exiles_itself_from_the_graveyard_for_a_kithkin() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .graveyard(P0, &[GOLDMEADOW_NOMAD])
        .build();
    let nomad = s.find_in_graveyard(P0, &GOLDMEADOW_NOMAD).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, nomad, "Exile this card");
    let s = resolve_top(&activate(&s, P0, nomad, index, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!(named_permanents(&s, P0, "Kithkin Token").len(), 1);
    assert_eq!(
        s.object(exiled(&s, &GOLDMEADOW_NOMAD)).unwrap().zone,
        Zone::Exile
    );
}

/// Keep Out: "Choose one — • Keep Out deals 4 damage to target tapped
/// creature. • Destroy target enchantment."
#[test]
fn keep_out_burns_a_tapped_creature_or_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, CLACHAN_FESTIVAL])
        .hand(P0, &[KEEP_OUT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let festival = s.find_on_battlefield(P1, &CLACHAN_FESTIVAL).unwrap();
    let keep_out = s.find_in_hand(P0, &KEEP_OUT).unwrap();
    let try_mode = |target: ObjectId, mode: usize| {
        apply(
            &s,
            GameAction::cast(P0, keep_out)
                .targets(vec![Target::Object(target)])
                .payment(Payment::tap(&plains))
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_mode(cub, 0).is_err(), "untapped");
    let burned = resolve_top(&try_mode(angel, 0).unwrap());
    assert!(burned.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let destroyed = resolve_top(&try_mode(festival, 1).unwrap());
    assert!(destroyed.find_in_graveyard(P1, &CLACHAN_FESTIVAL).is_some());
}

/// Kinbinding: "Creatures you control get +X/+X, where X is the number of
/// creatures that entered the battlefield under your control this turn."
#[test]
fn kinbinding_grows_creatures_for_each_creature_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KINBINDING, BEAR_CUB, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(cub), Some(2), "nothing entered yet");
    let s = cast_with_plains(&s, &SAVANNAH_LIONS, vec![]);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(3));
    assert_eq!(s.power(angel), Some(4), "yours only");
}

/// Kinbinding: a creature "entered the battlefield under your control" by
/// who controlled it as it entered (rule 110.2): one given away afterwards
/// still counts, though it no longer gets the bonus.
#[test]
fn kinbinding_counts_a_creature_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[KINBINDING, BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS, HARMLESS_OFFERING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = give_away(&s, P0, lions);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2), "Lions are P1's now");
}

/// Kinbinding: "At the beginning of combat on your turn, create a 1/1
/// green and white Kithkin creature token."
#[test]
fn kinbinding_makes_a_kithkin_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[KINBINDING, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let tokens = named_permanents(&s, P0, "Kithkin Token");
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(tokens[0]), Some(2));
}

/// Kinsbaile Aspirant: "As an additional cost to cast this spell, behold a
/// Kithkin or pay {2}."
#[test]
fn kinsbaile_aspirant_beholds_a_kithkin_or_costs_two_more() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .permanent(P0, kithkin("Kithkin Soldier"))
        .hand(P0, &[KINSBAILE_ASPIRANT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let soldier = s.find_on_battlefield_named(P0, "Kithkin Soldier").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &KINSBAILE_ASPIRANT,
            vec![],
            Payment::tap(&plains[..1])
        )
        .is_err(),
        "neither beheld nor paid"
    );
    let beheld = Payment {
        additional: vec![AdditionalCost::Behold(soldier)],
        ..Payment::tap(&plains[..1])
    };
    let s1 = resolve_top(&cast(&s, P0, &KINSBAILE_ASPIRANT, vec![], beheld));
    assert!(s1.find_on_battlefield(P0, &KINSBAILE_ASPIRANT).is_some());
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &KINSBAILE_ASPIRANT,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(s2.find_on_battlefield(P0, &KINSBAILE_ASPIRANT).is_some());
}

/// Kinsbaile Aspirant: "Whenever another creature you control enters, this
/// creature gets +1/+1 until end of turn."
#[test]
fn kinsbaile_aspirant_grows_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[KINSBAILE_ASPIRANT, PLAINS])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let aspirant = s.find_on_battlefield(P0, &KINSBAILE_ASPIRANT).unwrap();
    let s = resolve_top(&cast_with_plains(&s, &SAVANNAH_LIONS, vec![]));
    assert_eq!(
        (s.power(aspirant), s.toughness(aspirant)),
        (Some(3), Some(2))
    );
}

/// Kinscaer Sentry: "First strike, lifelink"; "Whenever this creature
/// attacks, you may put a creature card with mana value X or less from your
/// hand onto the battlefield tapped and attacking, where X is the number of
/// attacking creatures you control."
#[test]
fn kinscaer_sentry_puts_a_cheap_creature_in_tapped_and_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[KINSCAER_SENTRY, SAVANNAH_LIONS])
        .hand(P0, &[BEAR_CUB, ADEPT_WATERSHAPER])
        .build();
    let sentry = s.find_on_battlefield(P0, &KINSCAER_SENTRY).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        s.has_keyword(sentry, Keyword::FirstStrike) && s.has_keyword(sentry, Keyword::Lifelink)
    );
    let s = attack(&to_attackers(&s), P0, &[sentry, lions], P1);
    let s = resolve_top(&s);
    let shaper = s.find_in_hand(P0, &ADEPT_WATERSHAPER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shaper],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 with two attackers"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &BEAR_CUB).is_some());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cub = s.object(cub).unwrap();
    assert!(cub.tapped && cub.is_attacking());
}

/// Kithkeeper: "Vivid — When this creature enters, create X 1/1 green and
/// white Kithkin creature tokens, where X is the number of colors among
/// permanents you control."; "Tap three untapped creatures you control:
/// This creature gets +3/+0 and gains flying until end of turn."
#[test]
fn kithkeeper_makes_kithkin_per_color_and_taps_three_to_fly() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KITHKEEPER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_with_plains(&s, &KITHKEEPER, vec![]));
    // White (Kithkeeper) and green (Bear Cub); lands are colorless.
    let tokens = named_permanents(&s, P0, "Kithkin Token");
    assert_eq!(tokens.len(), 2);
    let keeper = s.find_on_battlefield(P0, &KITHKEEPER).unwrap();
    let index = ability_index(&s, keeper, "Tap three");
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![cub, tokens[0], tokens[1]])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, keeper, index, vec![], payment).unwrap());
    assert_eq!(s.power(keeper), Some(6));
    assert!(s.has_keyword(keeper, Keyword::Flying));
    assert!(s.object(cub).unwrap().tapped);
}

/// Liminal Hold: "When this enchantment enters, exile up to one target
/// nonland permanent an opponent controls until this enchantment leaves
/// the battlefield. You gain 2 life."
#[test]
fn liminal_hold_exiles_until_it_leaves_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIMINAL_HOLD])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIMINAL_HOLD,
        vec![],
        Payment::tap(&plains[..4]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 22);
    // Destroy the Hold with a Keep Out of our own: the Angel comes back.
    let hold = s.find_on_battlefield(P0, &LIMINAL_HOLD).unwrap();
    let s = Scenario::new().hand(P0, &[KEEP_OUT]).add_to(&s);
    let s = cast_mode(
        &s,
        P0,
        &KEEP_OUT,
        vec![Target::Object(hold)],
        Payment::tap(&plains[4..]),
        Some(1),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Meanders Guide: "Whenever this creature attacks, you may tap another
/// untapped Merfolk you control. When you do, return target creature card
/// with mana value 3 or less from your graveyard to the battlefield."
#[test]
fn meanders_guide_taps_a_merfolk_to_reanimate_a_cheap_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MEANDERS_GUIDE, ADEPT_WATERSHAPER])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let guide = s.find_on_battlefield(P0, &MEANDERS_GUIDE).unwrap();
    let shaper = s.find_on_battlefield(P0, &ADEPT_WATERSHAPER).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[guide], P1));
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty());
    assert!(!declined.object(shaper).unwrap().tapped);
    let s = option(&s, P0, 1);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![shaper])
    } else {
        s
    };
    assert!(s.object(shaper).unwrap().tapped);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Meanders Guide: with no other untapped Merfolk, there's nothing to tap
/// and no choice.
#[test]
fn meanders_guide_does_nothing_without_another_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[MEANDERS_GUIDE, BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .build();
    let guide = s.find_on_battlefield(P0, &MEANDERS_GUIDE).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[guide], P1));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

/// Moonlit Lamenter: "This creature enters with a -1/-1 counter on it.";
/// "{1}{W}, Remove a counter from this creature: Draw a card. Activate
/// only as a sorcery."
#[test]
fn moonlit_lamenter_removes_its_counter_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST])
        .hand(P0, &[MOONLIT_LAMENTER])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONLIT_LAMENTER,
        vec![],
        Payment::tap(&plains[..3]),
    ));
    let lamenter = s.find_on_battlefield(P0, &MOONLIT_LAMENTER).unwrap();
    assert_eq!(
        (s.power(lamenter), s.toughness(lamenter)),
        (Some(1), Some(4))
    );
    let index = ability_index(&s, lamenter, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            lamenter,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::tap(&plains[3..])
    };
    let s = resolve_top(&activate(&s, P0, lamenter, index, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(lamenter), Some(2));
}

/// Morningtide's Light: "Exile any number of target creatures. At the
/// beginning of the next end step, return those cards to the battlefield
/// tapped under their owners' control. Until your next turn, prevent all
/// damage that would be dealt to you. Exile Morningtide's Light."
#[test]
fn morningtides_light_exiles_creatures_until_the_end_step_and_shields_you() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[MORNINGTIDES_LIGHT, LIGHTNING_BOLT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_with_plains(
        &s,
        &MORNINGTIDES_LIGHT,
        vec![Target::Object(bear), Target::Object(angel)],
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.exile.len(), 3, "both creatures and the spell itself");
    assert!(s.player(P0).graveyard.is_empty());

    // All damage that would be dealt to you is prevented.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P0).life, 20);

    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("bear returns");
    let angel = s
        .find_on_battlefield(P1, &SERRA_ANGEL)
        .expect("angel returns");
    assert!(s.object(bear).unwrap().tapped && s.object(angel).unwrap().tapped);
    assert_eq!(s.object(angel).unwrap().controller, P1);
    assert_eq!(s.exile.len(), 1, "only the spell stays in exile");
}

/// Personify: "Exile target creature you control, then return that card to
/// the battlefield under its owner's control. Create a 1/1 colorless
/// Shapeshifter creature token with changeling."
#[test]
fn personify_flickers_a_creature_you_control_and_makes_a_shapeshifter() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PERSONIFY])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &PERSONIFY,
            vec![Target::Object(angel)],
            Payment::tap(&plains)
        )
        .is_err(),
        "only a creature you control"
    );
    let s = cast_with_plains(&s, &PERSONIFY, vec![Target::Object(cub)]);
    let returned = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(returned, cub, "a new object (rule 400.7)");
    assert_eq!(s.power(returned), Some(2), "its counter is gone");
    let shapeshifters = named_permanents(&s, P0, "Shapeshifter Token");
    assert_eq!(shapeshifters.len(), 1);
    assert!(s.has_keyword(shapeshifters[0], Keyword::Changeling));
}

/// Protective Response: "Convoke"; "Destroy target attacking or blocking
/// creature."
#[test]
fn protective_response_destroys_an_attacker_and_has_convoke() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P0, &[PLAINS, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .hand(P0, &[PROTECTIVE_RESPONSE])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_all_on_battlefield(P0, &SAVANNAH_LIONS);
    let convoke = || Payment {
        additional: vec![AdditionalCost::Convoke(lions.clone())],
        ..Payment::tap(&plains)
    };
    assert!(
        try_cast(
            &s,
            P0,
            &PROTECTIVE_RESPONSE,
            vec![Target::Object(angel)],
            convoke()
        )
        .is_err(),
        "not in combat"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROTECTIVE_RESPONSE,
        vec![Target::Object(cub)],
        convoke(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(lions.iter().all(|l| s.object(*l).unwrap().tapped));
}

/// Pyrrhic Strike: "As an additional cost to cast this spell, you may
/// blight 2."; "Choose one. If this spell's additional cost was paid,
/// choose both instead."
#[test]
fn pyrrhic_strike_chooses_one_mode_or_both_when_blighted() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &SERRA_ANGEL)
        .hand(P0, &[PYRRHIC_STRIKE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let strike = s.find_in_hand(P0, &PYRRHIC_STRIKE).unwrap();
    let cast = |targets: Vec<Target>, mode: Option<usize>, modes: Vec<usize>, blight: bool| {
        let payment = Payment {
            additional: if blight {
                vec![AdditionalCost::OptionalCost, AdditionalCost::Blight(mine)]
            } else {
                vec![]
            },
            ..Payment::tap(&plains)
        };
        apply(
            &s,
            GameAction::cast(P0, strike)
                .targets(targets)
                .payment(payment)
                .mode(mode)
                .modes(modes)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast(vec![Target::Object(cub)], Some(1), vec![], false).is_err(),
        "mana value 3 or greater"
    );
    assert!(
        cast(
            vec![Target::Object(pacifism), Target::Object(theirs)],
            None,
            vec![0, 1],
            false
        )
        .is_err(),
        "both only when blighted"
    );
    assert!(
        cast(vec![Target::Object(theirs)], Some(1), vec![], true).is_err(),
        "both when blighted"
    );
    let one = resolve_top(&cast(vec![Target::Object(theirs)], Some(1), vec![], false).unwrap());
    assert!(one.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(one.find_on_battlefield(P1, &PACIFISM).is_some());

    let both = resolve_top(
        &cast(
            vec![Target::Object(pacifism), Target::Object(theirs)],
            None,
            vec![0, 1],
            true,
        )
        .unwrap(),
    );
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(both.find_in_graveyard(P1, &PACIFISM).is_some());
    assert_eq!(
        both.object(mine)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Reluctant Dounguard: "This creature enters with two -1/-1 counters on
/// it."; "Whenever another creature you control enters while this creature
/// has a -1/-1 counter on it, remove a -1/-1 counter from this creature."
#[test]
fn reluctant_dounguard_sheds_a_counter_as_other_creatures_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[RELUCTANT_DOUNGUARD, SAVANNAH_LIONS])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELUCTANT_DOUNGUARD,
        vec![],
        Payment::tap(&plains[..3]),
    ));
    let guard = s.find_on_battlefield(P0, &RELUCTANT_DOUNGUARD).unwrap();
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(2), Some(2)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::tap(&plains[3..]),
    ));
    assert_eq!(s.stack.len(), 1, "the Lions entering triggers it");
    let s = resolve_top(&s);
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(3), Some(3)));

    // Without a -1/-1 counter it doesn't trigger.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, RELUCTANT_DOUNGUARD])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let s = cast_with_plains(&s, &SAVANNAH_LIONS, vec![]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty());
}

/// Rhys, the Evermore: "Flash"; "When Rhys enters, another target creature
/// you control gains persist until end of turn."
#[test]
fn rhys_gives_another_creature_you_control_persist() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RHYS_THE_EVERMORE])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_with_plains(&s, &RHYS_THE_EVERMORE, vec![]);
    let rhys = s.find_on_battlefield(P0, &RHYS_THE_EVERMORE).unwrap();
    assert!(s.has_keyword(rhys, Keyword::Flash));
    for wrong in [rhys, angel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another creature you control"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.abilities_of(cub).contains(&Ability::persist()));
    assert!(!s.abilities_of(rhys).contains(&Ability::persist()));
}

/// Rhys, the Evermore: "{W}, {T}: Remove any number of counters from
/// target creature you control. Activate only as a sorcery."
#[test]
fn rhys_removes_any_number_of_counters_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, RHYS_THE_EVERMORE, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 2)
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let rhys = s.find_on_battlefield(P0, &RHYS_THE_EVERMORE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, rhys, "Remove any number");
    // Not while a spell is on the stack.
    let busy = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(
        activate(
            &busy,
            P0,
            rhys,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rhys,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a counter choice, got {:?}", s.pending);
    };
    let both = options
        .iter()
        .position(|o| *o == vec![(CounterKind::MinusOneMinusOne, 2)])
        .expect("both counters");
    let s = option(&s, P0, both);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}

/// Riverguard's Reflexes: "Target creature gets +2/+2 and gains first
/// strike until end of turn. Untap it."
#[test]
fn riverguards_reflexes_pumps_grants_first_strike_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[RIVERGUARDS_REFLEXES])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_with_plains(&s, &RIVERGUARDS_REFLEXES, vec![Target::Object(cub)]);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(!s.object(cub).unwrap().tapped);
}

/// Shore Lurker: "Flying"; "When this creature enters, surveil 1."
#[test]
fn shore_lurker_surveils_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST, ISLAND])
        .hand(P0, &[SHORE_LURKER])
        .build();
    let s = resolve_top(&cast_with_plains(&s, &SHORE_LURKER, vec![]));
    let lurker = s.find_on_battlefield(P0, &SHORE_LURKER).unwrap();
    assert!(s.has_keyword(lurker, Keyword::Flying));
    let forest = in_library(&s, P0, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Slumbering Walker: "This creature enters with two -1/-1 counters on it."
#[test]
fn slumbering_walker_enters_with_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SLUMBERING_WALKER])
        .build();
    let s = cast_with_plains(&s, &SLUMBERING_WALKER, vec![]);
    let walker = s.find_on_battlefield(P0, &SLUMBERING_WALKER).unwrap();
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(2), Some(5)));
}

/// Slumbering Walker: "At the beginning of your end step, you may remove a
/// counter from this creature. When you do, return target creature card
/// with power 2 or less from your graveyard to the battlefield."
#[test]
fn slumbering_walker_trades_a_counter_for_a_small_creature_at_end_step() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SLUMBERING_WALKER])
        .counters(P0, &SLUMBERING_WALKER, CounterKind::MinusOneMinusOne, 2)
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let walker = s.find_on_battlefield(P0, &SLUMBERING_WALKER).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a counter choice, got {:?}", s.pending);
    };
    let none = options.iter().position(|o| o.is_empty()).unwrap();
    let one = options
        .iter()
        .position(|o| *o == vec![(CounterKind::MinusOneMinusOne, 1)])
        .unwrap();

    // Declining removes nothing and returns nothing.
    let declined = option(&s, P0, none);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    assert_eq!(declined.power(walker), Some(2));

    let s = option(&s, P0, one);
    assert_eq!(s.power(walker), Some(3));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 2 or less"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Sun-Dappled Celebrant: "Convoke"; "Vigilance".
#[test]
fn sun_dappled_celebrant_has_convoke_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .hand(P0, &[SUN_DAPPLED_CELEBRANT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_all_on_battlefield(P0, &SAVANNAH_LIONS);
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(lions)],
        ..Payment::tap(&plains)
    };
    let s = resolve_top(&cast(&s, P0, &SUN_DAPPLED_CELEBRANT, vec![], payment));
    let celebrant = s.find_on_battlefield(P0, &SUN_DAPPLED_CELEBRANT).unwrap();
    assert!(s.has_keyword(celebrant, Keyword::Vigilance));
}

/// Thoughtweft Imbuer: "Whenever a creature you control attacks alone, it
/// gets +X/+X until end of turn, where X is the number of Kithkin you
/// control."
#[test]
fn thoughtweft_imbuer_pumps_a_lone_attacker_per_kithkin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THOUGHTWEFT_IMBUER, BEAR_CUB])
        .permanent(P0, kithkin("Kithkin Scout"))
        .build();
    let imbuer = s.find_on_battlefield(P0, &THOUGHTWEFT_IMBUER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let together = attack(&s, P0, &[imbuer, cub], P1);
    assert!(together.stack.is_empty(), "not alone");
    // Two Kithkin: the Imbuer and the Scout.
    let s = resolve_top(&attack(&s, P0, &[cub], P1));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

/// Timid Shieldbearer: "{4}{W}: Creatures you control get +1/+1 until end
/// of turn."
#[test]
fn timid_shieldbearer_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P0, &[TIMID_SHIELDBEARER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bearer = s.find_on_battlefield(P0, &TIMID_SHIELDBEARER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, bearer, "Creatures you control");
    let s = resolve_top(&activate(&s, P0, bearer, index, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!(s.power(bearer), Some(3));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2));
}

/// Tributary Vaulter: "Flying"; "Whenever this creature becomes tapped,
/// another target Merfolk you control gets +2/+0 until end of turn."
#[test]
fn tributary_vaulter_pumps_another_merfolk_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TRIBUTARY_VAULTER, ADEPT_WATERSHAPER, BEAR_CUB])
        .build();
    let vaulter = s.find_on_battlefield(P0, &TRIBUTARY_VAULTER).unwrap();
    let shaper = s.find_on_battlefield(P0, &ADEPT_WATERSHAPER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(vaulter, Keyword::Flying));
    let power = s.power(shaper).unwrap();
    let s = attack(&s, P0, &[vaulter], P1);
    for wrong in [cub, vaulter] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another Merfolk you control"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shaper)]));
    assert_eq!(s.power(shaper), Some(power + 2));
}

/// Wanderbrine Preacher: "Whenever this creature becomes tapped, you gain 2
/// life."
#[test]
fn wanderbrine_preacher_gains_life_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERBRINE_PREACHER])
        .build();
    let preacher = s.find_on_battlefield(P0, &WANDERBRINE_PREACHER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[preacher], P1));
    assert_eq!(s.player(P0).life, 22);
}

/// Wanderbrine Trapper: "{1}, {T}, Tap another untapped creature you
/// control: Tap target creature an opponent controls."
#[test]
fn wanderbrine_trapper_taps_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, WANDERBRINE_TRAPPER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let trapper = s.find_on_battlefield(P0, &WANDERBRINE_TRAPPER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let index = ability_index(&s, trapper, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            trapper,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&plains)
        )
        .is_err(),
        "another creature must be tapped"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![cub])],
        ..Payment::tap(&plains)
    };
    let s = resolve_top(
        &activate(&s, P0, trapper, index, vec![Target::Object(angel)], payment).unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(cub).unwrap().tapped && s.object(trapper).unwrap().tapped);
}

/// Spiral into Solitude: "Enchanted creature can't attack or block";
/// "{1}{W}, Blight 1, Sacrifice this Aura: Exile enchanted creature."
#[test]
fn spiral_into_solitude_blights_and_exiles_the_creature_it_enchanted() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SPIRAL_INTO_SOLITUDE, P1, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.cant_attack(bear) && s.cant_block(bear));
    let aura = s.find_on_battlefield(P0, &SPIRAL_INTO_SOLITUDE).unwrap();
    let own = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, aura, "Blight 1");
    assert!(
        activate(&s, P0, aura, index, vec![], Payment::from_pool()).is_err(),
        "blight 1 is part of the cost"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(own)],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, aura, index, vec![], payment).unwrap();
    assert_eq!(
        s.object(own)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    let s = resolve_top(&s);
    exiled(&s, &BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &SPIRAL_INTO_SOLITUDE).is_some());
}

/// Winnowing: "For each player, you choose a creature that player
/// controls. Then each player sacrifices all other creatures they control
/// that don't share a creature type with the chosen creature they
/// control."
#[test]
fn winnowing_keeps_creatures_sharing_a_type_with_each_players_chosen_one() {
    let creature = |name: &str, types: &[&str]| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            types,
            1,
            1,
        )
    };
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[WINNOWING])
        .permanent(P0, kithkin("Kithkin Soldier"))
        .permanent(P0, kithkin("Kithkin Scout"))
        .permanent(P0, creature("Goblin", &["Goblin"]))
        .permanent(P1, creature("Cat Knight", &["Cat", "Knight"]))
        .permanent(P1, creature("Cat", &["Cat"]))
        .permanent(P1, creature("Knight", &["Knight"]))
        .permanent(P1, creature("Elf", &["Elf"]))
        .build();
    let s = resolve_top(&cast(&s, P0, &WINNOWING, vec![], Payment::from_pool()));
    // You choose for each player, in APNAP order.
    let soldier = s.find_on_battlefield_named(P0, "Kithkin Soldier").unwrap();
    let s = choose(&s, P0, vec![soldier]);
    let cat_knight = s.find_on_battlefield_named(P1, "Cat Knight").unwrap();
    let s = choose(&s, P0, vec![cat_knight]);
    for (player, name) in [
        (P0, "Kithkin Soldier"),
        (P0, "Kithkin Scout"),
        (P1, "Cat Knight"),
        (P1, "Cat"),
        (P1, "Knight"),
    ] {
        assert!(
            s.find_on_battlefield_named(player, name).is_some(),
            "{name}"
        );
    }
    assert!(s.find_in_graveyard_named(P0, "Goblin").is_some());
    assert!(s.find_in_graveyard_named(P1, "Elf").is_some());
}

/// Meanders Guide: "another untapped Merfolk you control" is any Merfolk
/// permanent, a noncreature changeling artifact too.
#[test]
fn meanders_guide_taps_a_noncreature_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[MEANDERS_GUIDE, FIRDOCH_CORE])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let guide = s.find_on_battlefield(P0, &MEANDERS_GUIDE).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[guide], P1));
    let s = option(&s, P0, 1);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![core])
    } else {
        s
    };
    assert!(s.object(core).unwrap().tapped);
}

/// Tributary Vaulter: "another target Merfolk you control" can be a
/// noncreature Merfolk permanent (a changeling artifact).
#[test]
fn tributary_vaulter_can_target_a_noncreature_merfolk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TRIBUTARY_VAULTER, FIRDOCH_CORE])
        .build();
    let vaulter = s.find_on_battlefield(P0, &TRIBUTARY_VAULTER).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = attack(&s, P0, &[vaulter], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(core)]));
    assert!(s.object(vaulter).unwrap().tapped);
}
