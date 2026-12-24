//! Dominaria (DOM): multicoloured cards.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;

use mtg_engine::*;

/// Firesong and Sunspeaker: Lightning Helix (red and white) has lifelink,
/// so it gains life twice, each gain caused by a white instant: two
/// triggers.
#[test]
fn firesong_and_sunspeaker_doubles_lightning_helix() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESONG_AND_SUNSPEAKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_HELIX])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_HELIX,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26, "3 from lifelink, 3 from the spell");
    assert_eq!(s.player(P1).life, 17);
    let triggers = s.stack.len() + usize::from(s.pending.is_some());
    assert!(triggers >= 1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    for _ in 0..4 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert_eq!(s.player(P1).life, 11, "two triggers of 3 damage");
    assert!(s.object(bears).is_some());
}

/// A green spell's life gain doesn't trigger it, nor a red spell without
/// a white part (whose lifelink gain is caused by a red spell).
#[test]
fn firesong_and_sunspeaker_ignores_a_red_spells_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESONG_AND_SUNSPEAKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23, "lifelink");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Darigaaz Reincarnated: dying, it's exiled with three egg counters; each
/// of its owner's upkeeps removes one, and with none left it returns.
#[test]
fn darigaaz_reincarnated_hatches_after_three_upkeeps() {
    let doom = CardDefinition::instant(OracleId::new("dom-m-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DARIGAAZ_REINCARNATED])
        .card_in_hand(P0, doom)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let dragon = s.find_on_battlefield(P0, &DARIGAAZ_REINCARNATED).unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(dragon)],
            Payment::default(),
        )
        .unwrap(),
    );
    let egg = CounterKind::Named("egg".to_string());
    let exiled = exiled(&s, &DARIGAAZ_REINCARNATED);
    assert_eq!(s.object(exiled).unwrap().counter(&egg), 3);
    let mut s = s;
    for left in [2, 1] {
        s = advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let e = exiled_id(&s);
        assert_eq!(s.object(e).unwrap().counter(&egg), left);
        s = act(&s, GameAction::pass(P0));
    }
    s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &DARIGAAZ_REINCARNATED).is_some(),
        "hatched"
    );
}

fn exiled_id(s: &GameState) -> ObjectId {
    exiled(s, &DARIGAAZ_REINCARNATED)
}

// ----- helpers for the cards below ---------------------------------------------------------

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn lib_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P0 }))
    })
}

fn free_instant(name: &str, id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), name, "{0}").spell(vec![], Effect::gain_life(1))
}

fn destroy_instant(id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), "Test Destroy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    )
}

// ----- Adeliz, the Cinder Wind -------------------------------------------------------------

#[test]
fn adeliz_pumps_the_wizards_you_control_when_you_cast_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ADELIZ_THE_CINDER_WIND, SAGES_ROW_SAVANT, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SAGES_ROW_SAVANT])
        .card_in_hand(P0, free_instant("Test Instant", "dom-m-inst"))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let adeliz = s.find_on_battlefield(P0, &ADELIZ_THE_CINDER_WIND).unwrap();
    let savant = s.find_on_battlefield(P0, &SAGES_ROW_SAVANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAGES_ROW_SAVANT).unwrap();
    // A creature spell doesn't trigger it.
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1);
    let i = s.find_in_hand_named(P0, "Test Instant").unwrap();
    let t = cast_from(&s, P0, i, vec![], Payment::default()).unwrap();
    assert_eq!(t.stack.len(), 2);
    let t = resolve_top(&t);
    assert_eq!(t.power(adeliz), Some(3), "itself too");
    assert_eq!(t.power(savant), Some(3));
    assert_eq!(t.power(bears), Some(2));
    assert_eq!(t.power(theirs), Some(2), "not their Wizard");
}

#[test]
fn adeliz_ignores_wizards_that_arrive_later() {
    let s = Scenario::new()
        .battlefield(P0, &[ADELIZ_THE_CINDER_WIND])
        .card_in_hand(P0, free_instant("Test Instant", "dom-m-inst2"))
        .hand(P0, &[SAGES_ROW_SAVANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let i = s.find_in_hand_named(P0, "Test Instant").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, i, vec![], Payment::default()).unwrap(),
    ));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAGES_ROW_SAVANT,
        vec![],
        Payment::from_pool(),
    )));
    let savant = s.find_on_battlefield(P0, &SAGES_ROW_SAVANT).unwrap();
    assert_eq!(s.power(savant), Some(2));
}

// ----- Arvad the Cursed --------------------------------------------------------------------

#[test]
fn arvad_pumps_other_legendary_creatures_only() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARVAD_THE_CURSED, ADELIZ_THE_CINDER_WIND, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HALLAR_THE_FIREFLETCHER])
        .build();
    let arvad = s.find_on_battlefield(P0, &ARVAD_THE_CURSED).unwrap();
    let adeliz = s.find_on_battlefield(P0, &ADELIZ_THE_CINDER_WIND).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hallar = s.find_on_battlefield(P1, &HALLAR_THE_FIREFLETCHER).unwrap();
    assert_eq!(s.power(arvad), Some(3));
    assert_eq!(s.power(adeliz), Some(4));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(hallar), Some(3));
    assert!(s.has_keyword(arvad, Keyword::Deathtouch));
    assert!(s.has_keyword(arvad, Keyword::Lifelink));
}

// ----- Aryel, Knight of Windgrace ----------------------------------------------------------

#[test]
fn aryel_makes_knights() {
    let s = Scenario::new()
        .battlefield(P0, &[ARYEL_KNIGHT_OF_WINDGRACE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s
        .find_on_battlefield(P0, &ARYEL_KNIGHT_OF_WINDGRACE)
        .unwrap();
    let idx = ability_index(&s, me, "Create a 2/2");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.permanents()
            .any(|o| o.card.oracle_id == Some(token_ids::KNIGHT_2_2_WHITE_VIGILANCE))
    );
}

#[test]
fn aryel_destroys_a_creature_with_power_x_or_less() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARYEL_KNIGHT_OF_WINDGRACE, KNIGHT_OF_GRACE, KNIGHT_OF_MALICE],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let me = s
        .find_on_battlefield(P0, &ARYEL_KNIGHT_OF_WINDGRACE)
        .unwrap();
    let grace = s.find_on_battlefield(P0, &KNIGHT_OF_GRACE).unwrap();
    let malice = s.find_on_battlefield(P0, &KNIGHT_OF_MALICE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let idx = ability_index(&s, me, "Destroy target creature with power X");
    let go = |knights: Vec<ObjectId>, target: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(target)],
            Payment {
                additional: vec![AdditionalCost::Tap(knights)],
                ..Payment::from_pool()
            },
            x,
        )
    };
    // X = 1 isn't enough for the Bears (power 2).
    assert!(go(vec![grace], bears, 1).is_err());
    // Aryel can't tap herself for the X part.
    assert!(go(vec![me], bears, 1).is_err());
    let s2 = resolve_top(&go(vec![grace, malice], bears, 2).unwrap());
    assert!(s2.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(go(vec![grace, malice], angel, 2).is_err(), "power 4 > 2");
}

// ----- Garna, the Bloodflame ---------------------------------------------------------------

#[test]
fn garna_returns_creature_cards_put_into_your_graveyard_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[GARNA_THE_BLOODFLAME])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GARNA_THE_BLOODFLAME,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "older card stays"
    );
}

#[test]
fn garna_gives_other_creatures_haste_and_has_flash() {
    let s = Scenario::new()
        .battlefield(P0, &[GARNA_THE_BLOODFLAME, GRIZZLY_BEARS])
        .build();
    let garna = s.find_on_battlefield(P0, &GARNA_THE_BLOODFLAME).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(garna, Keyword::Haste));
    assert!(s.has_keyword(garna, Keyword::Flash));
}

// ----- Grand Warlord Radha -----------------------------------------------------------------

#[test]
fn grand_warlord_radha_adds_mana_for_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_WARLORD_RADHA, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let radha = s.find_on_battlefield(P0, &GRAND_WARLORD_RADHA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = attack(&to_attackers(&s), P0, &[radha, bears, elves], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for the group");
    let s = resolve_top(&s);
    // Each mana is a choice of {R} or {G}.
    let mut s = s;
    let mut picks = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::HybridMana { .. },
        ..
    }) = s.pending
    {
        s = option(&s, P0, picks % 2);
        picks += 1;
    }
    assert_eq!(picks, 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    // It isn't lost as the step ends.
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

// ----- Hallar, the Firefletcher ------------------------------------------------------------

fn kicker_spell(id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), "Test Kicker", "{0}")
        .with_ability(Ability::kicker("{1}"))
        .spell(vec![], Effect::gain_life(1))
}

#[test]
fn hallar_grows_and_burns_when_you_cast_a_kicked_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLAR_THE_FIREFLETCHER])
        .card_in_hand(P0, kicker_spell("dom-m-k1"))
        .card_in_hand(P0, kicker_spell("dom-m-k2"))
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hallar = s.find_on_battlefield(P0, &HALLAR_THE_FIREFLETCHER).unwrap();
    let kicked_cast = |s: &GameState, kicked: bool| {
        let card = s.find_in_hand_named(P0, "Test Kicker").unwrap();
        cast_from(
            s,
            P0,
            card,
            vec![],
            Payment {
                additional: if kicked {
                    vec![AdditionalCost::Kicker { times: 1 }]
                } else {
                    vec![]
                },
                ..Payment::from_pool()
            },
        )
        .unwrap()
    };
    // Unkicked: nothing.
    let a = kicked_cast(&s, false);
    assert_eq!(a.stack.len(), 1);
    // Kicked: a counter, then damage equal to the counters.
    let b = kicked_cast(&s, true);
    assert_eq!(b.stack.len(), 2);
    let b = resolve_top(&b);
    assert_eq!(counters(&b, hallar), 1);
    assert_eq!(b.player(P1).life, 19);
    // A second one: two counters, two damage.
    let b = resolve_top(&b);
    let c = kicked_cast(&b, true);
    let c = resolve_top(&c);
    assert_eq!(counters(&c, hallar), 2);
    assert_eq!(c.player(P1).life, 17);
}

// ----- Jhoira, Weatherlight Captain --------------------------------------------------------

#[test]
fn jhoira_draws_for_historic_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOIRA_WEATHERLIGHT_CAPTAIN])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let a = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(a.stack.len(), 2);
    let a = resolve_top(&a);
    assert_eq!(hand_size(&a, P0), 2, "Bears and the drawn card");
    let b = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(b.stack.len(), 1);
}

// ----- Jodah, Archmage Eternal -------------------------------------------------------------

#[test]
fn jodah_lets_you_pay_wubrg_instead() {
    let setup = |colors: &[ManaType]| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[JODAH_ARCHMAGE_ETERNAL])
            .hand(P0, &[SERRA_ANGEL]);
        for c in colors {
            sc = sc.mana(P0, *c, 1);
        }
        sc.build()
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::from_pool()
    };
    let wubrg = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ];
    let s = setup(&wubrg);
    let s = resolve_top(&try_cast(&s, P0, &SERRA_ANGEL, vec![], alt.clone()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // Four of the five colours aren't enough.
    let s = setup(&wubrg[..4]);
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], alt).is_err());
}

// ----- Oath of Teferi ----------------------------------------------------------------------

#[test]
fn oath_of_teferi_blinks_a_permanent_at_the_next_end_step() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_TEFERI])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &OATH_OF_TEFERI, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&s, back), 0, "a new object");
}

#[test]
fn oath_of_teferi_allows_two_loyalty_activations() {
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_TEFERI, TEFERI_TIMEBENDER])
        .unknown_library(P0, 5)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIMEBENDER).unwrap();
    let idx = ability_index(&s, teferi, "+2: Untap");
    let once = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            idx,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    let twice = resolve_top(
        &activate(
            &once,
            P0,
            teferi,
            idx,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        twice.object(teferi).unwrap().counter(&CounterKind::Loyalty),
        9
    );
    assert!(
        activate(
            &twice,
            P0,
            teferi,
            idx,
            vec![Target::Unchosen],
            Payment::default()
        )
        .is_err()
    );
    // Without the Oath only once.
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIMEBENDER])
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIMEBENDER).unwrap();
    let once = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            idx,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        activate(
            &once,
            P0,
            teferi,
            idx,
            vec![Target::Unchosen],
            Payment::default()
        )
        .is_err()
    );
}

// ----- Primevals' Glorious Rebirth ---------------------------------------------------------

#[test]
fn primevals_glorious_rebirth_needs_a_legend_and_returns_legendary_permanents() {
    let position = |with_legend: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[PRIMEVALS_GLORIOUS_REBIRTH])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 5)
            .graveyard(P0, &[ARVAD_THE_CURSED, GRIZZLY_BEARS, SOL_RING, MOX_AMBER]);
        if with_legend {
            sc = sc.battlefield(P0, &[ADELIZ_THE_CINDER_WIND]);
        }
        sc.build()
    };
    let s = position(false);
    assert!(
        try_cast(
            &s,
            P0,
            &PRIMEVALS_GLORIOUS_REBIRTH,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "no legendary creature or planeswalker"
    );
    let s = position(true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMEVALS_GLORIOUS_REBIRTH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &ARVAD_THE_CURSED).is_some());
    assert!(s.find_on_battlefield(P0, &MOX_AMBER).is_some());
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_none(),
        "not legendary"
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Raff Capashen, Ship's Mage ----------------------------------------------------------

#[test]
fn raff_capashen_lets_you_flash_in_historic_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RAFF_CAPASHEN_SHIPS_MAGE])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

// ----- Rona, Disciple of Gix ---------------------------------------------------------------

#[test]
fn rona_exiles_a_historic_card_and_lets_you_cast_it() {
    let s = Scenario::new()
        .hand(P0, &[RONA_DISCIPLE_OF_GIX])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RONA_DISCIPLE_OF_GIX,
        vec![],
        Payment::from_pool(),
    ));
    // Bears aren't historic.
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
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let exiled_ring = exiled(&s, &SOL_RING);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let s = cast_from(&s, P0, exiled_ring, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

#[test]
fn rona_exiles_the_top_card_that_can_then_be_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[RONA_DISCIPLE_OF_GIX])
        .mana(P0, ManaType::Colorless, 4)
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &RONA_DISCIPLE_OF_GIX).unwrap();
    let idx = ability_index(&s, me, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Shanna, Sisay's Legacy --------------------------------------------------------------

#[test]
fn shanna_counts_your_creatures_and_ignores_opponents_abilities() {
    let pinger = CardDefinition::creature(
        OracleId::new("dom-m-pinger"),
        "Test Pinger",
        "{0}",
        &["Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![], vec![TargetSpec::creature()], Effect::damage(1, 0))
            .with_text("{0}: Test Pinger deals 1 damage to target creature."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SHANNA_SISAYS_LEGACY, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, pinger)
        .card_in_hand(P1, free_zap())
        .active_player(P1)
        .build();
    let shanna = s.find_on_battlefield(P0, &SHANNA_SISAYS_LEGACY).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    assert_eq!((s.power(shanna), s.toughness(shanna)), (Some(2), Some(2)));
    let idx = ability_index(&s, pinger, "1 damage to target creature");
    // An ability of theirs can't target her; it can target another creature.
    assert!(
        activate(
            &s,
            P1,
            pinger,
            idx,
            vec![Target::Object(shanna)],
            Payment::default()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P1,
            pinger,
            idx,
            vec![Target::Object(theirs)],
            Payment::default()
        )
        .is_ok()
    );
    // A spell of theirs can.
    let zap = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            zap,
            vec![Target::Object(shanna)],
            Payment::default()
        )
        .is_ok()
    );
    // Alone she counts herself.
    let alone = Scenario::new()
        .battlefield(P0, &[SHANNA_SISAYS_LEGACY])
        .build();
    let shanna = alone
        .find_on_battlefield(P0, &SHANNA_SISAYS_LEGACY)
        .unwrap();
    assert_eq!(alone.power(shanna), Some(1));
}

fn free_zap() -> CardDefinition {
    CardDefinition::instant(OracleId::new("dom-m-zap"), "Test Zap", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}

// ----- Slimefoot, the Stowaway -------------------------------------------------------------

#[test]
fn slimefoot_drains_when_a_saproling_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIMEFOOT_THE_STOWAWAY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .card_in_hand(P0, destroy_instant("dom-m-d1"))
        .build();
    let me = s.find_on_battlefield(P0, &SLIMEFOOT_THE_STOWAWAY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let sap = s
        .permanents()
        .find(|o| o.card.oracle_id == Some(token_ids::SAPROLING))
        .map(|o| o.id)
        .unwrap();
    let d = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    // A non-Saproling dying does nothing.
    let a = resolve_top(
        &cast_from(&s, P0, d, vec![Target::Object(bears)], Payment::default()).unwrap(),
    );
    assert_eq!(a.player(P1).life, 20);
    let b =
        resolve_top(&cast_from(&s, P0, d, vec![Target::Object(sap)], Payment::default()).unwrap());
    let b = resolve_top(&b);
    assert_eq!((b.player(P0).life, b.player(P1).life), (21, 19));
}

// ----- Teferi, Hero of Dominaria -----------------------------------------------------------

#[test]
fn teferi_hero_plus_one_draws_and_untaps_lands_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_HERO_OF_DOMINARIA])
        .battlefield_tapped(P0, &[FOREST, ISLAND, PLAINS])
        .unknown_library(P0, 5)
        .build();
    let me = s
        .find_on_battlefield(P0, &TEFERI_HERO_OF_DOMINARIA)
        .unwrap();
    let idx = ability_index(&s, me, "Draw a card");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let mut s = s;
    if let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Forest" || o.card.name == "Island")
            .map(|o| o.id)
            .collect();
        s = choose(&s, player, lands);
    }
    let untapped = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land) && !o.tapped)
        .count();
    assert_eq!(untapped, 2);
}

#[test]
fn teferi_hero_minus_three_puts_a_permanent_third_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_HERO_OF_DOMINARIA])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P1, 5)
        .build();
    let me = s
        .find_on_battlefield(P0, &TEFERI_HERO_OF_DOMINARIA)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let idx = ability_index(&s, me, "third from the top");
    assert!(
        activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "nonland only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(lib_size(&s, P1), 6);
    let third = s.player(P1).library[2];
    assert_eq!(s.object(third).unwrap().card.name, "Grizzly Bears");
}

#[test]
fn teferi_hero_emblem_exiles_a_permanent_whenever_you_draw() {
    let draw = CardDefinition::instant(OracleId::new("dom-m-draw"), "Test Draw", "{0}")
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_HERO_OF_DOMINARIA])
        .counters(P0, &TEFERI_HERO_OF_DOMINARIA, CounterKind::Loyalty, 4)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, draw)
        .unknown_library(P0, 5)
        .build();
    let me = s
        .find_on_battlefield(P0, &TEFERI_HERO_OF_DOMINARIA)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, me, "emblem");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    let d = s.find_in_hand_named(P0, "Test Draw").unwrap();
    let s = resolve_top(&cast_from(&s, P0, d, vec![], Payment::default()).unwrap());
    // The draw triggers the emblem; its target is chosen after.
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

// ----- Tiana, Ship's Caretaker -------------------------------------------------------------

#[test]
fn tiana_returns_an_equipment_that_was_destroyed_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TIANA_SHIPS_CARETAKER, JOUSTING_LANCE])
        .battlefield(P1, &[SOL_RING])
        .card_in_hand(P0, destroy_instant("dom-m-d3"))
        .build();
    let lance = s.find_on_battlefield(P0, &JOUSTING_LANCE).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let d = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    // Their artifact (not an Equipment) doesn't trigger it.
    let a =
        resolve_top(&cast_from(&s, P0, d, vec![Target::Object(ring)], Payment::default()).unwrap());
    assert!(a.stack.is_empty());
    let b = cast_from(&s, P0, d, vec![Target::Object(lance)], Payment::default()).unwrap();
    let b = resolve_top(&b);
    let b = resolve_top(&b);
    assert!(b.find_in_graveyard(P0, &JOUSTING_LANCE).is_some());
    let b = advance_until(&b, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let b = resolve_top(&b);
    let b = if matches!(b.pending, Some(Decision::EffectChoice { .. })) {
        option(&b, P0, 1)
    } else {
        b
    };
    assert!(b.find_in_hand(P0, &JOUSTING_LANCE).is_some());
}

// ----- Teferi, Timebender ------------------------------------------------------------------

#[test]
fn teferi_timebender_untaps_gains_and_takes_an_extra_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIMEBENDER])
        .battlefield_tapped(P0, &[SOL_RING])
        .counters(P0, &TEFERI_TIMEBENDER, CounterKind::Loyalty, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let me = s.find_on_battlefield(P0, &TEFERI_TIMEBENDER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let idx = ability_index(&s, me, "+2: Untap");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!a.object(ring).unwrap().tapped);
    let idx = ability_index(&s, me, "gain 2 life and draw two");
    let b = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    assert_eq!(b.player(P0).life, 22);
    assert_eq!(hand_size(&b, P0), 2);
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIMEBENDER])
        .counters(P0, &TEFERI_TIMEBENDER, CounterKind::Loyalty, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let me = s.find_on_battlefield(P0, &TEFERI_TIMEBENDER).unwrap();
    let idx = ability_index(&s, me, "extra turn");
    let c = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::default()).unwrap());
    let c = advance_until(&c, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert_eq!(c.turn.active_player, P0, "the extra turn is P0's");
}

// ----- Niambi, Faithful Healer -------------------------------------------------------------

#[test]
fn niambi_tutors_teferi_timebender() {
    let s = Scenario::new()
        .hand(P0, &[NIAMBI_FAITHFUL_HEALER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST, TEFERI_TIMEBENDER, ISLAND])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NIAMBI_FAITHFUL_HEALER,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let teferi = find_in_library(&s, P0, &TEFERI_TIMEBENDER).unwrap();
    let s = choose(&s, P0, vec![teferi]);
    assert!(s.find_in_hand(P0, &TEFERI_TIMEBENDER).is_some());
}
