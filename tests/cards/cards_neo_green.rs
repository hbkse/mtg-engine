//! Kamigawa: Neon Dynasty, green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Webspinner Cuff: the equipped creature gets +1/+4 and has reach.
#[test]
fn webspinner_cuff_gives_plus_one_plus_four_and_reach() {
    let plain = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let cub = plain.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WEBSPINNER_CUFF, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(plain.power(cub).unwrap() + 1));
    assert_eq!(s.toughness(bear), Some(plain.toughness(cub).unwrap() + 4));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

/// Harmonious Emergence: the enchanted land is a 4/5 green Spirit with
/// vigilance and haste; "if enchanted land would be destroyed, instead
/// sacrifice this Aura and that land gains indestructible until end of
/// turn" (also for lethal damage, per the ruling).
#[test]
fn harmonious_emergence_animates_the_land_and_saves_it_from_lethal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &HARMONIOUS_EMERGENCE, P0, &FOREST)
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(4), Some(5)));
    assert!(s.has_keyword(forest, Keyword::Vigilance) && s.has_keyword(forest, Keyword::Haste));
    assert_eq!(
        s.characteristics(forest).unwrap().colors,
        vec![Color::Green]
    );
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(forest)],
        Payment::tap(&mountains[..1]),
    ));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(forest)],
        Payment::tap(&mountains[1..2]),
    ));
    assert!(s.object(forest).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &HARMONIOUS_EMERGENCE).is_some());
    assert!(s.has_keyword(forest, Keyword::Indestructible));
    assert!(!s.is_creature(forest));
}

/// March of Burgeoning Life: "Choose target creature with mana value less
/// than X. Search your library for a creature card with the same name as
/// that creature, put it onto the battlefield tapped, then shuffle", {2}
/// less for each green card exiled from hand.
#[test]
fn march_of_burgeoning_life_fetches_a_copy_of_a_smaller_creature() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_BURGEONING_LIFE, BEAR_CUB])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .library(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let march = s.find_in_hand(P0, &MARCH_OF_BURGEONING_LIFE).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let cast = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, march)
                .targets(vec![Target::Object(elves)])
                .x(x)
                .payment(Payment {
                    additional: vec![AdditionalCost::Exile(cub)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(1).is_err(), "mana value 1 isn't less than 1");
    // {2}{G} less {2}.
    let s = resolve_top(&cast(2).unwrap());
    let s = match &s.pending {
        Some(_) => {
            let other = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
            choose(&s, P0, vec![other])
        }
        None => s,
    };
    let all = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    assert_eq!(all.len(), 2);
    assert!(all.iter().any(|e| s.object(*e).unwrap().tapped));
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
}

// ----- Helpers ---------------------------------------------------------------

fn named(counter: &str) -> CounterKind {
    CounterKind::Named(counter.into())
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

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

/// The cards of a pending card choice.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// The objects of a pending object choice.
fn object_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

/// Casts a permanent from hand paying from the pool and resolves it.
fn cast_permanent(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

// ----- Simple creatures and spells --------------------------------------------

/// Fang of Shigeki: a 1/1 enchantment creature with deathtouch.
#[test]
fn fang_of_shigeki_is_a_deathtouch_enchantment_creature() {
    let s = Scenario::new().battlefield(P0, &[FANG_OF_SHIGEKI]).build();
    let fang = s.find_on_battlefield(P0, &FANG_OF_SHIGEKI).unwrap();
    assert!(s.is_creature(fang));
    assert!(
        s.characteristics(fang)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
    assert!(s.has_keyword(fang, Keyword::Deathtouch));
}

/// Generous Visitor: an enchantment spell puts a +1/+1 counter on target
/// creature; another spell doesn't.
#[test]
fn generous_visitor_counts_enchantment_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GENEROUS_VISITOR, BEAR_CUB])
        .hand(P0, &[FANG_OF_SHIGEKI, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A creature spell that isn't an enchantment: no trigger.
    let plain = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1);
    assert!(plain.pending.is_none());
    // An enchantment creature spell: the trigger.
    let s = cast(&s, P0, &FANG_OF_SHIGEKI, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bear), 1);
}

/// Jukai Trainee: +1/+1 when it blocks and when it becomes blocked.
#[test]
fn jukai_trainee_grows_when_blocking_and_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[JUKAI_TRAINEE])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let trainee = s.find_on_battlefield(P1, &JUKAI_TRAINEE).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = resolve_top(&blocks(&s, &[(trainee, cub)]));
    assert_eq!((s.power(trainee), s.toughness(trainee)), (Some(3), Some(3)));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUKAI_TRAINEE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let trainee = s.find_on_battlefield(P0, &JUKAI_TRAINEE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[trainee], P1));
    let s = resolve_top(&blocks(&s, &[(cub, trainee)]));
    assert_eq!((s.power(trainee), s.toughness(trainee)), (Some(3), Some(3)));
}

/// Fade into Antiquity: exiles an artifact or an enchantment, nothing else.
#[test]
fn fade_into_antiquity_exiles_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[FADE_INTO_ANTIQUITY])
        .battlefield(P1, &[FANG_OF_SHIGEKI, BEAR_CUB, WEBSPINNER_CUFF])
        .mana(P0, ManaType::Green, 3)
        .build();
    let fang = s.find_on_battlefield(P1, &FANG_OF_SHIGEKI).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cuff = s.find_on_battlefield(P1, &WEBSPINNER_CUFF).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FADE_INTO_ANTIQUITY,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &FADE_INTO_ANTIQUITY,
        vec![Target::Object(fang)],
        Payment::from_pool(),
    ));
    exiled(&s1, &FANG_OF_SHIGEKI);
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &FADE_INTO_ANTIQUITY,
        vec![Target::Object(cuff)],
        Payment::from_pool(),
    ));
    exiled(&s2, &WEBSPINNER_CUFF);
}

/// Tamiyo's Safekeeping: hexproof and indestructible until end of turn, and
/// 2 life; only your own permanents.
#[test]
fn tamiyos_safekeeping_protects_a_permanent_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_SAFEKEEPING])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TAMIYOS_SAFEKEEPING,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAMIYOS_SAFEKEEPING,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
    assert_eq!(s.player(P0).life, 22);
}

/// Boon of Boseiju: +X/+X for the greatest mana value among your
/// permanents, and untap it.
#[test]
fn boon_of_boseiju_pumps_by_greatest_mana_value_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[BOON_OF_BOSEIJU])
        .battlefield(P0, &[GRIZZLY_BEARS, GENEROUS_VISITOR])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tapped = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(tapped).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOON_OF_BOSEIJU,
        vec![Target::Object(tapped)],
        Payment::from_pool(),
    ));
    // The greatest mana value among the permanents is 2.
    assert_eq!((s.power(tapped), s.toughness(tapped)), (Some(4), Some(4)));
    assert!(!s.object(tapped).unwrap().tapped);
}

/// Master's Rebuke: your creature deals damage equal to its power to a
/// creature or planeswalker you don't control.
#[test]
fn masters_rebuke_deals_damage_equal_to_power() {
    let s = Scenario::new()
        .hand(P0, &[MASTERS_REBUKE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine2 = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MASTERS_REBUKE,
            vec![Target::Object(mine), Target::Object(mine2)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature you don't control"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &MASTERS_REBUKE,
            vec![Target::Object(theirs), Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASTERS_REBUKE,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // It dealt the damage; it took none.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Commune with Spirits: look at four, take an enchantment or land, the
/// rest go to the bottom; nothing is forced.
#[test]
fn commune_with_spirits_takes_an_enchantment_or_land() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_SPIRITS])
        .library(
            P0,
            &[GRIZZLY_BEARS, FANG_OF_SHIGEKI, FOREST, BEAR_CUB, ISLAND],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &COMMUNE_WITH_SPIRITS,
        vec![],
        Payment::from_pool(),
    ));
    let fang = find_in_library(&s1, P0, &FANG_OF_SHIGEKI).unwrap();
    let forest = find_in_library(&s1, P0, &FOREST).unwrap();
    let mut candidates = card_candidates(&s1);
    candidates.sort();
    let mut expected = vec![fang, forest];
    expected.sort();
    assert_eq!(
        candidates, expected,
        "only the top four, only enchantments or lands"
    );
    let s2 = choose(&s1, P0, vec![forest]);
    assert!(s2.find_in_hand(P0, &FOREST).is_some());
    // The fifth card (Island) is still above the bottom-placed rest.
    assert_eq!(s2.player(P0).library.len(), 4);
    assert_eq!(
        s2.object(s2.player(P0).library[0]).unwrap().card.oracle_id,
        Some(ISLAND)
    );
    let s3 = choose(&s1, P0, vec![]);
    assert_eq!(s3.player(P0).hand.len(), 0);
}

fn cast_modes(s: &GameState, card: &OracleId, targets: Vec<Target>, modes: &[usize]) -> GameState {
    let card = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes.to_vec())
            .build(),
    )
}

/// Season of Renewal: either or both modes.
#[test]
fn season_of_renewal_returns_a_creature_and_or_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_RENEWAL])
        .graveyard(P0, &[GRIZZLY_BEARS, FANG_OF_SHIGEKI, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let fang = s.find_in_graveyard(P0, &FANG_OF_SHIGEKI).unwrap();
    // Both modes.
    let both = resolve_top(&cast_modes(
        &s,
        &SEASON_OF_RENEWAL,
        vec![Target::Object(bears), Target::Object(fang)],
        &[0, 1],
    ));
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_hand(P0, &FANG_OF_SHIGEKI).is_some());
    // Only the first.
    let one = resolve_top(&cast_modes(
        &s,
        &SEASON_OF_RENEWAL,
        vec![Target::Object(bears)],
        &[0],
    ));
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(one.find_in_graveyard(P0, &FANG_OF_SHIGEKI).is_some());
}

/// Heir of the Ancient Fang: a +1/+1 counter only if you control a
/// modified creature.
#[test]
fn heir_of_the_ancient_fang_enters_with_a_counter_if_you_control_a_modified_creature() {
    let base = || {
        Scenario::new()
            .hand(P0, &[HEIR_OF_THE_ANCIENT_FANG])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 3)
    };
    let s = cast_permanent(&base().build(), &HEIR_OF_THE_ANCIENT_FANG);
    let heir = s
        .find_on_battlefield(P0, &HEIR_OF_THE_ANCIENT_FANG)
        .unwrap();
    assert_eq!(counters(&s, heir), 0);
    let s = cast_permanent(
        &base()
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .build(),
        &HEIR_OF_THE_ANCIENT_FANG,
    );
    let heir = s
        .find_on_battlefield(P0, &HEIR_OF_THE_ANCIENT_FANG)
        .unwrap();
    assert_eq!(counters(&s, heir), 1);
    assert_eq!((s.power(heir), s.toughness(heir)), (Some(3), Some(4)));
}

/// Geothermal Kami: may return an enchantment you control; if you do, gain
/// 3 life.
#[test]
fn geothermal_kami_returns_an_enchantment_for_life() {
    let s = Scenario::new()
        .hand(P0, &[GEOTHERMAL_KAMI])
        .battlefield(P0, &[FANG_OF_SHIGEKI, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let fang = s.find_on_battlefield(P0, &FANG_OF_SHIGEKI).unwrap();
    let s = cast_permanent(&s, &GEOTHERMAL_KAMI);
    let s = resolve_top(&s);
    assert_eq!(object_candidates(&s), vec![fang]);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FANG_OF_SHIGEKI).is_some());
    assert_eq!(declined.player(P0).life, 20);
    let s = choose(&s, P0, vec![fang]);
    assert!(s.find_in_hand(P0, &FANG_OF_SHIGEKI).is_some());
    assert_eq!(s.player(P0).life, 23);
}

/// Without an enchantment nothing is returned and no life gained.
#[test]
fn geothermal_kami_does_nothing_without_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[GEOTHERMAL_KAMI])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_permanent(&s, &GEOTHERMAL_KAMI));
    assert_eq!(s.player(P0).life, 20);
}

/// Kami of Transience: trample, grows on enchantment spells.
#[test]
fn kami_of_transience_grows_on_enchantment_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_TRANSIENCE])
        .hand(P0, &[FANG_OF_SHIGEKI, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let kami = s.find_on_battlefield(P0, &KAMI_OF_TRANSIENCE).unwrap();
    assert!(s.has_keyword(kami, Keyword::Trample));
    let plain = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 1);
    let s = cast(&s, P0, &FANG_OF_SHIGEKI, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, kami), 1);
}

/// Kami of Transience: it returns from the graveyard at an end step after
/// an enchantment was put into your graveyard from the battlefield.
#[test]
fn kami_of_transience_returns_after_an_enchantment_went_to_your_graveyard() {
    let base = || {
        Scenario::new()
            .graveyard(P0, &[KAMI_OF_TRANSIENCE])
            .battlefield(P0, &[FANG_OF_SHIGEKI])
            .hand(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Red, 1)
    };
    let s = base().build();
    let fang = s.find_on_battlefield(P0, &FANG_OF_SHIGEKI).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(fang)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &FANG_OF_SHIGEKI).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "{:?} / stack {}",
        s.pending,
        s.stack.len()
    );
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_in_graveyard(P0, &KAMI_OF_TRANSIENCE)
            .is_some()
    );
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &KAMI_OF_TRANSIENCE).is_some());

    // No enchantment went to a graveyard: nothing triggers.
    let s = base().build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &KAMI_OF_TRANSIENCE).is_some());
}

/// Orochi Merge-Keeper: {T}: Add {G}, and {G}{G} while it is modified.
#[test]
fn orochi_merge_keeper_taps_for_two_while_modified() {
    let mana_abilities = |s: &GameState, id: ObjectId| -> Vec<usize> {
        s.abilities_of(id)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
            .map(|(i, _)| i)
            .collect()
    };
    let s = Scenario::new()
        .battlefield(P0, &[OROCHI_MERGE_KEEPER])
        .build();
    let orochi = s.find_on_battlefield(P0, &OROCHI_MERGE_KEEPER).unwrap();
    let abilities = mana_abilities(&s, orochi);
    assert_eq!(abilities.len(), 1);
    let s = activate(&s, P0, orochi, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[OROCHI_MERGE_KEEPER])
        .counters(P0, &OROCHI_MERGE_KEEPER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let orochi = s.find_on_battlefield(P0, &OROCHI_MERGE_KEEPER).unwrap();
    let abilities = mana_abilities(&s, orochi);
    assert_eq!(abilities.len(), 2);
    let s = activate(&s, P0, orochi, abilities[1], vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Bearer of Memory: {5}{G}: +1/+1 counter on target enchantment creature,
/// which gains trample; only enchantment creatures.
#[test]
fn bearer_of_memory_pumps_an_enchantment_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEARER_OF_MEMORY, FANG_OF_SHIGEKI, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bearer = s.find_on_battlefield(P0, &BEARER_OF_MEMORY).unwrap();
    let fang = s.find_on_battlefield(P0, &FANG_OF_SHIGEKI).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bearer, "{5}{G}");
    assert!(
        activate(
            &s,
            P0,
            bearer,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bearer,
            index,
            vec![Target::Object(fang)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, fang), 1);
    assert!(s.has_keyword(fang, Keyword::Trample));
}

// ----- Channel creatures and Auras --------------------------------------------

/// The indices of `id`'s mana abilities.
fn mana_ability_indices(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Bamboo Grove Archer: defender, reach; channel destroys a creature with
/// flying only.
#[test]
fn bamboo_grove_archer_channel_destroys_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[BAMBOO_GROVE_ARCHER])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let archer = s.find_in_hand(P0, &BAMBOO_GROVE_ARCHER).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, archer, "Channel");
    assert!(
        activate(
            &s,
            P0,
            archer,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archer,
            index,
            vec![Target::Object(air)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
    assert!(s.find_in_graveyard(P0, &BAMBOO_GROVE_ARCHER).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[BAMBOO_GROVE_ARCHER])
        .build();
    let archer = s.find_on_battlefield(P0, &BAMBOO_GROVE_ARCHER).unwrap();
    assert!(s.has_keyword(archer, Keyword::Defender) && s.has_keyword(archer, Keyword::Reach));
}

/// Careful Cultivation: on a creature +1/+3, reach and "{T}: Add {G}{G}";
/// on a noncreature artifact nothing; channel makes a Human Monk.
#[test]
fn careful_cultivation_helps_only_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CAREFUL_CULTIVATION, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(5)));
    assert!(s.has_keyword(cub, Keyword::Reach));
    let abilities = mana_ability_indices(&s, cub);
    assert_eq!(abilities.len(), 1);
    let s = activate(&s, P0, cub, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .attached(P0, &CAREFUL_CULTIVATION, P0, &SOL_RING)
        .build();
    let cuff = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(!s.is_creature(cuff));
    // Sol Ring's own ability only.
    assert_eq!(mana_ability_indices(&s, cuff).len(), 1);

    let s = Scenario::new()
        .hand(P0, &[CAREFUL_CULTIVATION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let aura = s.find_in_hand(P0, &CAREFUL_CULTIVATION).unwrap();
    let index = ability_index(&s, aura, "Channel");
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    let monk = s
        .permanents()
        .find(|o| o.card.name == "Human Monk Token")
        .unwrap();
    assert!(mana_ability_indices(&s, monk.id).len() == 1);
}

/// Favor of Jukai: +3/+3 and reach on a creature; channel pumps until end
/// of turn.
#[test]
fn favor_of_jukai_pumps_a_creature_and_channels() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FAVOR_OF_JUKAI, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
    assert!(s.has_keyword(cub, Keyword::Reach));

    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .attached(P0, &FAVOR_OF_JUKAI, P0, &SOL_RING)
        .build();
    let cuff = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(!s.is_creature(cuff));

    let s = Scenario::new()
        .hand(P0, &[FAVOR_OF_JUKAI])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let aura = s.find_in_hand(P0, &FAVOR_OF_JUKAI).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, aura, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            aura,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
    assert!(s.has_keyword(cub, Keyword::Reach));
}

/// Greater Tanuki: trample; channel puts a basic land onto the battlefield
/// tapped.
#[test]
fn greater_tanuki_channel_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .hand(P0, &[GREATER_TANUKI])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let tanuki = s.find_in_hand(P0, &GREATER_TANUKI).unwrap();
    let index = ability_index(&s, tanuki, "Channel");
    let s = resolve_top(&activate(&s, P0, tanuki, index, vec![], Payment::from_pool()).unwrap());
    let forest = card_candidates(&s);
    assert_eq!(forest.len(), 1);
    let s = choose(&s, P0, forest);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &GREATER_TANUKI).is_some());
}

/// Jukai Preserver: enters with a counter on a creature you control;
/// channel: counters on up to two.
#[test]
fn jukai_preserver_counters() {
    let s = Scenario::new()
        .hand(P0, &[JUKAI_PRESERVER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_permanent(&s, &JUKAI_PRESERVER);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(counters(&s, cub), 1);

    let s = Scenario::new()
        .hand(P0, &[JUKAI_PRESERVER])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let preserver = s.find_in_hand(P0, &JUKAI_PRESERVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, preserver, "Channel");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            preserver,
            index,
            vec![Target::Object(cub), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((counters(&s, cub), counters(&s, bears)), (1, 1));
}

/// Historian's Wisdom: +2/+1 on a creature; draws only if the enchanted
/// permanent is a creature with the greatest power (ties count).
#[test]
fn historians_wisdom_draws_for_the_greatest_power() {
    let position = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[HISTORIANS_WISDOM])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let wisdom = |s: &GameState, who: &OracleId, p: PlayerId| {
        let target = s.find_on_battlefield(p, who).unwrap();
        let s = cast(
            s,
            P0,
            &HISTORIANS_WISDOM,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        let mut s = resolve_top(&s);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        (s, target)
    };
    // Bear Cub 2/2 becomes 4/3: more than Hill Giant's 3.
    let s = position(&[BEAR_CUB], &[HILL_GIANT]);
    let (s, cub) = wisdom(&s, &BEAR_CUB, P0);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(3)));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Tied for the greatest power.
    let s = position(&[FANG_OF_SHIGEKI], &[HILL_GIANT]);
    let (s, _) = wisdom(&s, &FANG_OF_SHIGEKI, P0);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Not the greatest.
    let s = position(&[BEAR_CUB], &[BEANSTALK_WURM_PLANT_BEANS]);
    let (s, _) = wisdom(&s, &BEAR_CUB, P0);
    assert_eq!(s.player(P0).hand.len(), 0);
    // A noncreature artifact: no bonus, no card.
    let s = position(&[SOL_RING], &[HILL_GIANT]);
    let (s, cuff) = wisdom(&s, &SOL_RING, P0);
    assert!(!s.is_creature(cuff));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Grafted Growth: a counter on a creature or Vehicle you control, and the
/// enchanted land taps for two mana of one color.
#[test]
fn grafted_growth_counters_and_doubles_the_land() {
    let s = Scenario::new()
        .hand(P0, &[GRAFTED_GROWTH])
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GRAFTED_GROWTH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(counters(&s, cub), 1);
    let abilities = mana_ability_indices(&s, forest);
    let last = *abilities.last().unwrap();
    assert_eq!(abilities.len(), 2);
    let s = activate_for_mana(&s, P0, forest, last, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

// ----- Ninjas, Kodama, Shrine, Shigeki, Kura and friends ---------------------

/// P0 (attacking from the declare attackers step) attacks P1 with
/// `attackers`, unblocked; stops at the first trigger on the stack or
/// decision after combat damage.
fn unblocked_attack(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = to_blockers(&attack(s, P0, attackers, P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty())
}

fn illegal_targets(s: &GameState, targets: Vec<Target>) {
    assert!(
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Coiling Stalker: a +1/+1 counter on a creature you control without one.
#[test]
fn coiling_stalker_counters_a_creature_without_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COILING_STALKER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let stalker = s.find_on_battlefield(P0, &COILING_STALKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = unblocked_attack(&s, &[stalker]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    illegal_targets(&s, vec![Target::Object(bears)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(stalker)]));
    assert_eq!(counters(&s, stalker), 1);
    assert_eq!(counters(&s, bears), 1);
}

/// Kappa Tech-Wrecker: enters with a deathtouch counter; on combat damage
/// you may remove it, and when you do exile an artifact or enchantment the
/// player controls.
#[test]
fn kappa_tech_wrecker_enters_with_a_deathtouch_counter() {
    let s = Scenario::new()
        .hand(P0, &[KAPPA_TECH_WRECKER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_permanent(&s, &KAPPA_TECH_WRECKER);
    let kappa = s.find_on_battlefield(P0, &KAPPA_TECH_WRECKER).unwrap();
    assert_eq!(s.object(kappa).unwrap().counter(&named("deathtouch")), 1);
    assert!(s.has_keyword(kappa, Keyword::Deathtouch));
}

#[test]
fn kappa_tech_wrecker_trades_its_counter_for_an_exile() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KAPPA_TECH_WRECKER])
            .counters(P0, &KAPPA_TECH_WRECKER, named("deathtouch"), 1)
            .battlefield(P1, &[FANG_OF_SHIGEKI, BEAR_CUB])
            .build()
    };
    let s = position();
    let kappa = s.find_on_battlefield(P0, &KAPPA_TECH_WRECKER).unwrap();
    let fang = s.find_on_battlefield(P1, &FANG_OF_SHIGEKI).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let hit = unblocked_attack(&s, &[kappa]);
    let declined = option(&resolve_top(&hit), P0, 0);
    assert_eq!(
        declined
            .object(kappa)
            .unwrap()
            .counter(&named("deathtouch")),
        1
    );
    assert!(declined.find_on_battlefield(P1, &FANG_OF_SHIGEKI).is_some());
    let s = option(&resolve_top(&hit), P0, 1);
    assert_eq!(s.object(kappa).unwrap().counter(&named("deathtouch")), 0);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    illegal_targets(&s, vec![Target::Object(cub)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(fang)]));
    exiled(&s, &FANG_OF_SHIGEKI);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Kappa Tech-Wrecker: ninjutsu {1}{G} puts it onto the battlefield
/// attacking, with its counter.
#[test]
fn kappa_tech_wrecker_ninjutsu_enters_attacking_with_a_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .hand(P0, &[KAPPA_TECH_WRECKER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let kappa = s.find_in_hand(P0, &KAPPA_TECH_WRECKER).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, kappa, "Ninjutsu");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kappa,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Return(cub)],
                ..Payment::tap(&forests)
            },
        )
        .unwrap(),
    );
    let kappa = s.find_on_battlefield(P0, &KAPPA_TECH_WRECKER).unwrap();
    assert!(s.object(kappa).unwrap().attacking.is_some());
    assert_eq!(s.object(kappa).unwrap().counter(&named("deathtouch")), 1);
}

/// Spring-Leaf Avenger: return target permanent card from your graveyard.
#[test]
fn spring_leaf_avenger_returns_a_permanent_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPRING_LEAF_AVENGER])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .build();
    let avenger = s.find_on_battlefield(P0, &SPRING_LEAF_AVENGER).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = unblocked_attack(&s, &[avenger]);
    illegal_targets(&s, vec![Target::Object(bolt)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Kodama of the West Tree: modified creatures have trample, and each
/// modified creature dealing combat damage to a player fetches a land.
#[test]
fn kodama_of_the_west_tree_rewards_modified_creatures() {
    let position = |counter: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KODAMA_OF_THE_WEST_TREE, BEAR_CUB])
            .library(P0, &[FOREST, FOREST]);
        if counter {
            s.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
                .build()
        } else {
            s.build()
        }
    };
    let s = position(true);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = unblocked_attack(&s, &[cub]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let candidates = card_candidates(&s);
        choose(&s, P0, vec![candidates[0]])
    } else {
        s
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);

    let s = position(false);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::Trample));
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "the damage was dealt");
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Go-Shintai of Boundless Vigor: pay {1} at your end step; when you do,
/// a +1/+1 counter on target Shrine for each Shrine you control.
#[test]
fn go_shintai_of_boundless_vigor_pumps_a_shrine_per_shrine() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    GO_SHINTAI_OF_BOUNDLESS_VIGOR,
                    CRESCENT_ISLAND_TEMPLE,
                    FOREST,
                ],
            )
            .build()
    };
    let s = position();
    let shintai = s
        .find_on_battlefield(P0, &GO_SHINTAI_OF_BOUNDLESS_VIGOR)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = position();
    let _ = cub;
    let at_end = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(at_end.stack.len(), 1);
    // Declined.
    let declined = pay(&resolve_top(&at_end), P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert_eq!(counters(&declined, shintai), 0);
    // Paid.
    let paid = pay(&resolve_top(&at_end), P0, Some(Payment::tap(&[forest])));
    assert!(matches!(
        paid.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    illegal_targets(&paid, vec![Target::Object(forest)]);
    let paid = resolve_top(&choose_targets(&paid, P0, vec![Target::Object(shintai)]));
    assert_eq!(counters(&paid, shintai), 2);
}

/// Shigeki, Jukai Visionary: the first ability returns it and may put a
/// land from the top four onto the battlefield tapped, the rest into the
/// graveyard; channel returns X nonlegendary cards.
#[test]
fn shigeki_digs_for_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIGEKI_JUKAI_VISIONARY, FOREST, FOREST])
        .library(P0, &[FOREST, BEAR_CUB, GRIZZLY_BEARS, ISLAND, MOUNTAIN])
        .build();
    let shigeki = s.find_on_battlefield(P0, &SHIGEKI_JUKAI_VISIONARY).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, shigeki, "Reveal the top four");
    let s = resolve_top(&activate(&s, P0, shigeki, index, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_in_hand(P0, &SHIGEKI_JUKAI_VISIONARY).is_some());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(find_in_library(&s, P0, &MOUNTAIN).is_some());
}

#[test]
fn shigeki_channel_returns_x_nonlegendary_cards() {
    let s = Scenario::new()
        .hand(P0, &[SHIGEKI_JUKAI_VISIONARY])
        .graveyard(P0, &[BEAR_CUB, KODAMA_OF_THE_WEST_TREE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let shigeki = s.find_in_hand(P0, &SHIGEKI_JUKAI_VISIONARY).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let kodama = s.find_in_graveyard(P0, &KODAMA_OF_THE_WEST_TREE).unwrap();
    let index = ability_index(&s, shigeki, "Channel");
    assert!(
        activate_x(
            &s,
            P0,
            shigeki,
            index,
            vec![Target::Object(kodama)],
            Payment::from_pool(),
            1
        )
        .is_err()
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            shigeki,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Kura, the Boundless Sky: when it dies, either fetch up to three lands or
/// create an X/X Spirit, X the lands you control.
#[test]
fn kura_dies_into_either_mode() {
    let position = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[KURA_THE_BOUNDLESS_SKY, FOREST, FOREST, FOREST])
            .library(P0, &[FOREST, MOUNTAIN, ISLAND, BEAR_CUB])
            .hand(P1, &[DOOM_BLADE])
            .mana(P1, ManaType::Black, 2)
            .build()
    };
    let kill = |s: &GameState| {
        let kura = s.find_on_battlefield(P0, &KURA_THE_BOUNDLESS_SKY).unwrap();
        let s = cast(
            s,
            P1,
            &DOOM_BLADE,
            vec![Target::Object(kura)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = kill(&position());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let search = option(&s, P0, 0);
    let search = resolve_top(&search);
    let lands = card_candidates(&search);
    assert_eq!(lands.len(), 3, "the three lands, not the creature");
    let search = choose(&search, P0, lands);
    assert_eq!(search.player(P0).hand.len(), 3);

    let s = kill(&position());
    let s = resolve_top(&option(&s, P0, 1));
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token" && o.controller == P0)
        .unwrap()
        .id;
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(3)));
}

/// Blossom Prancer: take a creature or enchantment from the top five, or
/// gain 4 life if you don't.
#[test]
fn blossom_prancer_takes_a_card_or_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[BLOSSOM_PRANCER])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                FANG_OF_SHIGEKI,
                ISLAND,
                MOUNTAIN,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_permanent(&s, &BLOSSOM_PRANCER));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let fang = find_in_library(&s, P0, &FANG_OF_SHIGEKI).unwrap();
    let mut candidates = card_candidates(&s);
    candidates.sort();
    let mut expected = vec![bears, fang];
    expected.sort();
    assert_eq!(candidates, expected);
    let took = choose(&s, P0, vec![bears]);
    assert!(took.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(took.player(P0).life, 20);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).life, 24);
    assert_eq!(none.player(P0).hand.len(), 0);
}

/// Weaver of Harmony: other enchantment creatures you control get +1/+1;
/// it copies an ability from an enchantment source you control.
#[test]
fn weaver_of_harmony_pumps_and_copies_enchantment_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                WEAVER_OF_HARMONY,
                BEARER_OF_MEMORY,
                FANG_OF_SHIGEKI,
                BEAR_CUB,
                SOL_RING,
            ],
        )
        .mana(P0, ManaType::Green, 7)
        .build();
    let weaver = s.find_on_battlefield(P0, &WEAVER_OF_HARMONY).unwrap();
    let bearer = s.find_on_battlefield(P0, &BEARER_OF_MEMORY).unwrap();
    let fang = s.find_on_battlefield(P0, &FANG_OF_SHIGEKI).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(fang), s.toughness(fang)), (Some(2), Some(2)));
    assert_eq!((s.power(bearer), s.toughness(bearer)), (Some(4), Some(3)));
    assert_eq!((s.power(weaver), s.toughness(weaver)), (Some(2), Some(2)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
    let bearer_ability = ability_index(&s, bearer, "{5}{G}");
    let s = activate(
        &s,
        P0,
        bearer,
        bearer_ability,
        vec![Target::Object(fang)],
        Payment::from_pool(),
    )
    .unwrap();
    let on_stack = s.stack.last().unwrap().ability_id.expect("an ability");
    let copy = ability_index(&s, weaver, "Copy target");
    let mut s = activate(
        &s,
        P0,
        weaver,
        copy,
        vec![Target::Object(on_stack)],
        Payment::from_pool(),
    )
    .unwrap();
    // The copy resolves (it may ask for new targets), then the original.
    let mut guard = 0;
    while !s.stack.is_empty() || s.pending.is_some() {
        guard += 1;
        assert!(guard < 10);
        s = match &s.pending {
            // The copy's new targets: the Weaver itself.
            Some(_) => choose_targets(&s, P0, vec![Target::Object(weaver)]),
            None => resolve_top(&s),
        };
    }
    assert_eq!(counters(&s, fang), 1);
    assert_eq!(counters(&s, weaver), 1);
}

/// Weaver of Harmony: an ability from a nonenchantment source can't be
/// copied.
#[test]
fn weaver_of_harmony_refuses_a_nonenchantment_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_HARMONY, WEBSPINNER_CUFF, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let weaver = s.find_on_battlefield(P0, &WEAVER_OF_HARMONY).unwrap();
    let cuff = s.find_on_battlefield(P0, &WEBSPINNER_CUFF).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let reconfigure = ability_index(&s, cuff, "Reconfigure");
    let s = activate(
        &s,
        P0,
        cuff,
        reconfigure,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    let on_stack = s.stack.last().unwrap().ability_id.expect("an ability");
    let copy = ability_index(&s, weaver, "Copy target");
    assert!(
        activate(
            &s,
            P0,
            weaver,
            copy,
            vec![Target::Object(on_stack)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Roaring Earth: landfall counter; channel animates a land.
#[test]
fn roaring_earth_landfall_and_channel() {
    let s = Scenario::new()
        .battlefield(P0, &[ROARING_EARTH, BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(counters(&s, cub), 1);

    let s = Scenario::new()
        .hand(P0, &[ROARING_EARTH])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let earth = s.find_in_hand(P0, &ROARING_EARTH).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, earth, "Channel");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            earth,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let characteristics = s.characteristics(forest).unwrap();
    assert!(characteristics.types.contains(&CardType::Land));
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert!(characteristics.has_subtype("Spirit"));
}

/// Invoke the Ancients: two 4/5 Spirits, each with its own choice of a
/// reach, vigilance or trample counter.
#[test]
fn invoke_the_ancients_gives_each_spirit_a_counter_of_its_choice() {
    let s = Scenario::new()
        .hand(P0, &[INVOKE_THE_ANCIENTS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_THE_ANCIENTS,
        vec![],
        Payment::from_pool(),
    ));
    let tokens = object_candidates(&s);
    assert_eq!(tokens.len(), 2);
    let s = choose(&s, P0, vec![tokens[0]]);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 2);
    assert!(s.pending.is_none());
    for t in &tokens {
        assert_eq!((s.power(*t), s.toughness(*t)), (Some(4), Some(5)));
    }
    assert!(s.has_keyword(tokens[0], Keyword::Reach));
    assert!(!s.has_keyword(tokens[0], Keyword::Trample));
    assert!(s.has_keyword(tokens[1], Keyword::Trample));
    assert!(!s.has_keyword(tokens[1], Keyword::Reach));
}

/// Invoke the Ancients with Doubling Season: four Spirits, and "for each of
/// them" each one gets its own choice of counter (ruling: every token
/// created, not just two; the counters doubled too).
#[test]
fn invoke_the_ancients_gives_each_doubled_spirit_its_own_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[INVOKE_THE_ANCIENTS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_THE_ANCIENTS,
        vec![],
        Payment::from_pool(),
    ));
    let spirits = object_candidates(&s);
    assert_eq!(spirits.len(), 4);
    let kinds = [
        (0, Keyword::Reach),
        (1, Keyword::Vigilance),
        (2, Keyword::Trample),
        (0, Keyword::Reach),
    ];
    for (spirit, (option_index, _)) in spirits.iter().zip(kinds) {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        ) {
            s = choose(&s, P0, vec![*spirit]);
        }
        s = option(&s, P0, option_index);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    for (spirit, (_, keyword)) in spirits.iter().zip(kinds) {
        assert!(s.has_keyword(*spirit, keyword), "{keyword:?}");
        let counters: u32 = ["reach", "vigilance", "trample"]
            .iter()
            .map(|k| s.object(*spirit).unwrap().counter(&named(k)))
            .sum();
        assert_eq!(counters, 2, "one choice, doubled");
    }
}

// ----- Sagas ------------------------------------------------------------------

/// Advances to the next trigger on the stack or decision (a Saga's lore
/// counter is added as the precombat main phase begins).
fn next_chapter(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

/// Resolves everything on the stack, stopping at a decision.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A position at the draw step with `saga` having `lore` lore counters
/// (they are added to its first), so its next chapter triggers in main.
fn saga_position(saga: &OracleId, lore: u32) -> Scenario {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga))
        .library(P0, &[FOREST, FOREST, FOREST]);
    if lore > 0 {
        s.counters(P0, saga, CounterKind::lore(), lore)
    } else {
        s
    }
}

/// Azusa's Many Journeys I: an additional land this turn.
#[test]
fn azusas_many_journeys_chapter_one_allows_an_additional_land() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Azusa's Many Journeys II gains 3 life; III transforms it into Likeness of
/// the Seeker, which untaps up to three lands when it becomes blocked.
#[test]
fn azusas_many_journeys_gains_life_then_becomes_likeness_of_the_seeker() {
    let s = saga_position(&AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER, 0).build();
    let s = resolve_all(&next_chapter(&s));
    assert_eq!(s.player(P0).life, 23);

    let s = saga_position(&AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER, 1).build();
    let s = resolve_all(&next_chapter(&s));
    let likeness = s
        .find_on_battlefield(P0, &AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER)
        .unwrap();
    assert_eq!(face_name(&s, likeness), "Likeness of the Seeker");
    assert_eq!(
        (s.power(likeness), s.toughness(likeness)),
        (Some(3), Some(3))
    );

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER])
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let likeness = s
        .find_on_battlefield(P0, &AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[likeness], P1));
    let s = blocks(&s, &[(cub, likeness)]);
    let s = resolve_top(&s);
    let lands = object_candidates(&s);
    assert_eq!(lands.len(), 4);
    let s = choose(&s, P0, lands[..3].to_vec());
    let untapped = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .count();
    assert_eq!(untapped, 3);
}

/// Boseiju Reaches Skyward I and II.
#[test]
fn boseiju_reaches_skyward_searches_forests_and_stacks_the_library() {
    let s = Scenario::new()
        .hand(P0, &[BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU])
        .library(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = card_candidates(&s);
    assert_eq!(candidates.len(), 3, "basic Forests only");
    let s = choose(&s, P0, candidates[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    // Chapter II: up to one land card from the graveyard on top.
    let s = saga_position(&BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU, 0)
        .graveyard(P0, &[MOUNTAIN, BEAR_CUB])
        .build();
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = next_chapter(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    illegal_targets(&s, vec![Target::Object(cub)]);
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(mountain)]));
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(MOUNTAIN));
}

/// Boseiju Reaches Skyward III: Branch of Boseiju gets +1/+1 for each land
/// you control and has reach.
#[test]
fn branch_of_boseiju_counts_lands() {
    let s = saga_position(&BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU, 1)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_all(&next_chapter(&s));
    let branch = s
        .find_on_battlefield(P0, &BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU)
        .unwrap();
    assert_eq!(face_name(&s, branch), "Branch of Boseiju");
    assert_eq!((s.power(branch), s.toughness(branch)), (Some(3), Some(3)));
    assert!(s.has_keyword(branch, Keyword::Reach));
}

/// The Dragon-Kami Reborn II exiles a card face down with a hatching
/// counter and gains 2 life; III turns it into Dragon-Kami's Egg, whose
/// death lets you cast a creature card exiled that way for free.
#[test]
fn the_dragon_kami_reborn_hatches_an_exiled_creature() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(
            P0,
            &[FOREST, FOREST, GRIZZLY_BEARS, ISLAND, MOUNTAIN, FOREST],
        )
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    // Chapter II.
    let s = next_chapter(&s);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 22);
    let candidates = card_candidates(&s);
    let bears = candidates
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
        .expect("Grizzly Bears is among the top three");
    let s = choose(&s, P0, vec![bears]);
    // "In any order": the rest, ordered as given.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    let hatched = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
        .unwrap();
    assert!(s.object(hatched).unwrap().face_down);
    assert_eq!(s.object(hatched).unwrap().counter(&named("hatching")), 1);
    // Chapter III on P0's next turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = resolve_all(&s);
    let egg = s
        .find_on_battlefield(P0, &THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG)
        .unwrap();
    assert_eq!(face_name(&s, egg), "Dragon-Kami's Egg");
    // The Egg dies to a Lightning Bolt: cast the creature for free.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(egg)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_all(&s);
    assert!(
        s.pending.is_some(),
        "egg alive: {}, stack {}, log {:?}",
        s.find_on_battlefield(P0, &THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG)
            .is_some(),
        s.stack.len(),
        s.log
            .iter()
            .map(|l| l.render())
            .rev()
            .take(8)
            .collect::<Vec<_>>()
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a cast offer, got {:?}", s.pending);
    };
    assert_eq!(cards, &vec![hatched]);
    let s = act(
        &s,
        GameAction::cast(P0, hatched)
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Default::default()
            })
            .build(),
    );
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Jugan Defends the Temple I makes a Human Monk; II puts counters on up to
/// two creatures.
#[test]
fn jugan_defends_the_temple_chapters_one_and_two() {
    let s = Scenario::new()
        .hand(P0, &[JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.permanents().any(|o| o.card.name == "Human Monk Token"));

    let s = saga_position(&JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR, 0)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = next_chapter(&s);
    let s = resolve_all(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(giant)],
    ));
    assert_eq!(
        (counters(&s, cub), counters(&s, bears), counters(&s, giant)),
        (1, 0, 1)
    );
}

/// Remnant of the Rising Star: flying; pay {X} when another creature enters
/// to put X counters on it; +5/+5 and trample with five modified creatures.
#[test]
fn remnant_of_the_rising_star() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let remnant = s
        .find_on_battlefield(P0, &JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR)
        .unwrap();
    assert_eq!((s.power(remnant), s.toughness(remnant)), (Some(2), Some(2)));
    assert!(s.has_keyword(remnant, Keyword::Flying) && !s.has_keyword(remnant, Keyword::Trample));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    // Cast the bears with two Forests, then pay X = 1 with the third.
    let s = act(
        &s,
        GameAction::cast(P0, bears)
            .payment(Payment::tap(&forests[..2]))
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = act(
        &s,
        GameAction::PayCost {
            player: P0,
            payment: Some(Payment::tap(&forests[2..])),
        },
    );
    let s = resolve_all(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters(&s, bears), 1);

    // Four modified creatures: nothing; five: +5/+5 and trample.
    let others = [
        BEAR_CUB,
        GRIZZLY_BEARS,
        HILL_GIANT,
        FANG_OF_SHIGEKI,
        GENEROUS_VISITOR,
    ];
    for (n, bonus) in [(4, false), (5, true)] {
        let mut scenario = Scenario::new()
            .battlefield_transformed(P0, &[JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR])
            .battlefield(P0, &others);
        for card in &others[..n] {
            scenario = scenario.counters(P0, card, CounterKind::PlusOnePlusOne, 1);
        }
        let s = scenario.build();
        let remnant = s
            .find_on_battlefield(P0, &JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR)
            .unwrap();
        let expected = if bonus {
            (Some(7), Some(7))
        } else {
            (Some(2), Some(2))
        };
        assert_eq!((s.power(remnant), s.toughness(remnant)), expected);
        assert_eq!(s.has_keyword(remnant, Keyword::Trample), bonus);
    }
}

/// Tales of Master Seshiro I/II and Seshiro's Living Legacy.
#[test]
fn tales_of_master_seshiro_counters_and_becomes_a_big_creature() {
    let s = saga_position(&TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY, 0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = next_chapter(&s);
    illegal_targets(&s, vec![Target::Object(giant)]);
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(counters(&s, cub), 1);
    assert!(s.has_keyword(cub, Keyword::Vigilance));

    let s = saga_position(&TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY, 1).build();
    let s = resolve_all(&next_chapter(&s));
    let legacy = s
        .find_on_battlefield(P0, &TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY)
        .unwrap();
    assert_eq!(face_name(&s, legacy), "Seshiro's Living Legacy");
    assert_eq!((s.power(legacy), s.toughness(legacy)), (Some(5), Some(5)));
    assert!(s.has_keyword(legacy, Keyword::Vigilance) && s.has_keyword(legacy, Keyword::Haste));
}

/// Teachings of the Kirin I and II.
#[test]
fn teachings_of_the_kirin_mills_makes_a_spirit_and_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(s.permanents().any(|o| o.card.name == "Spirit Token"));

    let s = saga_position(&TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI, 0)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&choose_targets(
        &next_chapter(&s),
        P0,
        vec![Target::Object(cub)],
    ));
    assert_eq!(counters(&s, cub), 1);
}

/// Kirin-Touched Orochi: on attacking, exile a creature card from a
/// graveyard for a Spirit, or a noncreature card for a counter.
#[test]
fn kirin_touched_orochi_attack_modes() {
    let position = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield_transformed(P0, &[TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI])
            .graveyard(P1, &[BEAR_CUB])
            .graveyard(P0, &[LIGHTNING_BOLT])
            .build()
    };
    let s = position();
    let orochi = s
        .find_on_battlefield(P0, &TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI)
        .unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let attacked = attack(&s, P0, &[orochi], P1);
    assert!(matches!(
        attacked.pending,
        Some(Decision::TriggerMode { .. })
    ));
    // Mode one: the creature card, then a Spirit.
    let mode = option(&attacked, P0, 0);
    illegal_targets(&mode, vec![Target::Object(bolt)]);
    let s = resolve_all(&choose_targets(&mode, P0, vec![Target::Object(cub)]));
    exiled(&s, &BEAR_CUB);
    assert!(s.permanents().any(|o| o.card.name == "Spirit Token"));
    // Mode two: the noncreature card, then a counter on a creature you control.
    let mode = option(&attacked, P0, 1);
    illegal_targets(&mode, vec![Target::Object(cub)]);
    let s = resolve_top(&choose_targets(&mode, P0, vec![Target::Object(bolt)]));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(orochi)]));
    exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(counters(&s, orochi), 1);
}

// ----- END -----

// ----- Storyweave -----------------------------------------------------------------

/// Storyweave, first mode: two +1/+1 counters on target creature you
/// control.
#[test]
fn storyweave_puts_two_counters_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STORYWEAVE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &STORYWEAVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Storyweave, second mode: two lore counters on a Saga — Inventive
/// Iteration's chapters II and III trigger, and Living Breakthrough, an
/// enchantment creature entering that turn, enters with two additional
/// +1/+1 counters. The effect is then used up.
#[test]
fn storyweave_advances_a_saga_and_its_creature_enters_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[INVENTIVE_ITERATION_LIVING_BREAKTHROUGH])
        .hand(P0, &[STORYWEAVE])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let saga = s
        .find_on_battlefield(P0, &INVENTIVE_ITERATION_LIVING_BREAKTHROUGH)
        .unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &STORYWEAVE,
        vec![Target::Object(saga)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.stack.len(), 2, "chapters II and III");
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let breakthrough = s
        .find_on_battlefield(P0, &INVENTIVE_ITERATION_LIVING_BREAKTHROUGH)
        .unwrap();
    assert_eq!(face_name(&s, breakthrough), "Living Breakthrough");
    assert_eq!(
        s.object(breakthrough)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(breakthrough), Some(5));
    assert!(
        !s.command.iter().any(|c| s
            .object(*c)
            .is_some_and(|o| o.card.name == "Until end of turn")),
        "used up"
    );
}

// ----- Spinning Wheel Kick ------------------------------------------------------

/// Spinning Wheel Kick: X = 2, your creature deals damage equal to its
/// power to each of the two other targets; it isn't dealt damage itself.
#[test]
fn spinning_wheel_kick_hits_each_of_x_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, COLOSSAL_DREADMAW])
        .hand(P0, &[SPINNING_WHEEL_KICK])
        .mana(P0, ManaType::Green, 6)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SPINNING_WHEEL_KICK,
        vec![
            Target::Object(giant),
            Target::Object(bears),
            Target::Object(cub),
        ],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(dreadmaw).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Spinning Wheel Kick: the creature you control may also be one of the X
/// targets (a different "target" word), and is then dealt damage too.
#[test]
fn spinning_wheel_kick_may_target_its_own_creature_again() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[SPINNING_WHEEL_KICK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SPINNING_WHEEL_KICK,
        vec![Target::Object(giant), Target::Object(giant)],
        1,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}
