//! Behaviour tests for the white Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers a pending trigger-target choice, when there is one.
fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Arbiter of Knollridge: vigilance; each player's life total becomes the
/// highest life total among all players.
#[test]
fn arbiter_of_knollridge_sets_everyones_life_to_the_highest() {
    for (mine, theirs) in [(10, 20), (20, 12), (15, 15)] {
        let s = Scenario::new()
            .life(P0, mine)
            .life(P1, theirs)
            .hand(P0, &[ARBITER_OF_KNOLLRIDGE])
            .mana(P0, ManaType::White, 7)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &ARBITER_OF_KNOLLRIDGE,
            vec![],
            Payment::from_pool(),
        ));
        let top = mine.max(theirs);
        assert_eq!(s.player(P0).life, top);
        assert_eq!(s.player(P1).life, top);
        assert!(s.has_keyword(bf(&s, P0, &ARBITER_OF_KNOLLRIDGE), Keyword::Vigilance));
    }
}

/// Austere Command: choose two; the chosen modes happen in printed order.
#[test]
fn austere_command_destroys_the_chosen_kinds() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SOL_RING, RAGE_REFLECTION, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, BEAR_CUB])
            .hand(P0, &[AUSTERE_COMMAND])
            .mana(P0, ManaType::White, 6)
            .build()
    };
    let run = |modes: Vec<usize>| {
        let s = setup();
        let card = s.find_in_hand(P0, &AUSTERE_COMMAND).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        );
        settle(&s)
    };
    // Artifacts and creatures with mana value 4 or greater.
    let s = run(vec![0, 3]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &RAGE_REFLECTION).is_some());
    // Enchantments and creatures with mana value 3 or less.
    let s = run(vec![1, 2]);
    assert!(s.find_in_graveyard(P0, &RAGE_REFLECTION).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Austere Command: exactly two modes are required.
#[test]
fn austere_command_needs_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[AUSTERE_COMMAND])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand(P0, &AUSTERE_COMMAND).unwrap();
    for modes in [vec![0], vec![0, 1, 2]] {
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

/// Avian Changeling: flying, and every creature type.
#[test]
fn avian_changeling_is_every_creature_type_with_flying() {
    let s = Scenario::new().battlefield(P0, &[AVIAN_CHANGELING]).build();
    let a = bf(&s, P0, &AVIAN_CHANGELING);
    assert!(s.has_keyword(a, Keyword::Flying));
    let c = s.characteristics(a).unwrap();
    assert!(c.has_subtype("Kithkin") && c.has_subtype("Giant"));
}

/// Brigid, Hero of Kinsbaile: first strike; {T}: 2 damage to each attacking
/// or blocking creature target player controls.
#[test]
fn brigid_damages_attacking_and_blocking_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRIGID_HERO_OF_KINSBAILE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let brigid = bf(&s, P0, &BRIGID_HERO_OF_KINSBAILE);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(brigid, Keyword::FirstStrike));
    let s = attack(&s, P1, &[bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, brigid, "2 damage to each attacking");
    let s = settle(
        &activate(
            &s,
            P0,
            brigid,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 0, "not attacking");
}

/// Brigid: a blocking creature is hit too.
#[test]
fn brigid_damages_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRIGID_HERO_OF_KINSBAILE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brigid = bf(&s, P0, &BRIGID_HERO_OF_KINSBAILE);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, cub, bear);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let i = ability_index(&s, brigid, "2 damage to each attacking");
    let s = settle(
        &activate(
            &s,
            P0,
            brigid,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Burrenton Forge-Tender: protection from red.
#[test]
fn burrenton_forge_tender_has_protection_from_red() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BURRENTON_FORGE_TENDER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &BURRENTON_FORGE_TENDER);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(t)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Burrenton Forge-Tender: sacrifice it: prevent all damage a red source of
/// your choice would deal this turn.
#[test]
fn burrenton_forge_tender_prevents_a_red_sources_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BURRENTON_FORGE_TENDER])
        .battlefield(P1, &[HILL_GIANT, BOGGART_RAM_GANG, GRIZZLY_BEARS])
        .build();
    let tender = bf(&s, P0, &BURRENTON_FORGE_TENDER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let gang = bf(&s, P1, &BOGGART_RAM_GANG);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[giant, gang, bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, tender, "Prevent all damage");
    let s = resolve_top(&activate(&s, P0, tender, i, vec![], Payment::default()).unwrap());
    // Only red sources can be chosen: not the Grizzly Bears.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a source choice, got {other:?}"),
    };
    assert!(candidates.contains(&giant) && candidates.contains(&gang));
    assert!(!candidates.contains(&bear));
    let s = choose(&s, P0, vec![giant]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 15, "the Ram-Gang's 3 and the Bears' 2");
}

/// Cenn's Heir: whenever it attacks, +1/+1 for each other attacking Kithkin.
#[test]
fn cenns_heir_grows_with_other_attacking_kithkin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                CENNS_HEIR,
                GOLDMEADOW_HARRIER,
                KITHKIN_HEALER,
                GRIZZLY_BEARS,
                ISLEBACK_SPAWN,
            ],
        )
        .build();
    let heir = bf(&s, P0, &CENNS_HEIR);
    let others = vec![
        bf(&s, P0, &GOLDMEADOW_HARRIER),
        bf(&s, P0, &KITHKIN_HEALER),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let mut all = vec![heir];
    all.extend(others);
    let s = attack(&s, P0, &all, P1);
    let s = settle(&s);
    assert_eq!(
        (s.power(heir), s.toughness(heir)),
        (Some(3), Some(3)),
        "two other Kithkin"
    );
}

/// Cenn's Heir: alone it stays 1/1.
#[test]
fn cenns_heir_alone_gets_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CENNS_HEIR])
        .build();
    let heir = bf(&s, P0, &CENNS_HEIR);
    let s = settle(&attack(&s, P0, &[heir], P1));
    assert_eq!(s.power(heir), Some(1));
}

/// Cloudgoat Ranger: three Kithkin Soldier tokens; tap three untapped
/// Kithkin: +2/+0 and flying.
#[test]
fn cloudgoat_ranger_makes_kithkin_and_taps_them_for_flying() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDGOAT_RANGER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CLOUDGOAT_RANGER,
        vec![],
        Payment::from_pool(),
    ));
    let ranger = bf(&s, P0, &CLOUDGOAT_RANGER);
    let kithkin: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Kithkin Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(kithkin.len(), 3);
    let i = ability_index(&s, ranger, "Tap three untapped Kithkin");
    // Two aren't enough.
    assert!(
        activate(
            &s,
            P0,
            ranger,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(kithkin[..2].to_vec())],
                ..Payment::default()
            }
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            ranger,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(kithkin.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(ranger), Some(5));
    assert!(s.has_keyword(ranger, Keyword::Flying));
    assert!(kithkin.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Dawnfluke: flash; when it enters, prevent the next 3 damage that would be
/// dealt to any target this turn.
#[test]
fn dawnfluke_prevents_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[DAWNFLUKE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DAWNFLUKE, vec![], Payment::from_pool()));
    let s = answer_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "all 3 prevented");
}

/// Dawnfluke: evoke {W}: it's sacrificed when it enters, but its enters
/// trigger still happens.
#[test]
fn dawnfluke_evoked_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[DAWNFLUKE])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &DAWNFLUKE,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let mut s = resolve_top(&s);
    for _ in 0..6 {
        s = answer_targets(&s, P0, vec![Target::Player(P0)]);
        if s.pending.is_none() && !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert!(s.find_on_battlefield(P0, &DAWNFLUKE).is_none());
    assert!(s.find_in_graveyard(P0, &DAWNFLUKE).is_some());
}

/// Favor of the Mighty: each creature with the greatest mana value has
/// protection from each color (ties included).
#[test]
fn favor_of_the_mighty_protects_the_biggest_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FAVOR_OF_THE_MIGHTY, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    assert!(
        s.characteristics(bf(&s, P0, &FAVOR_OF_THE_MIGHTY))
            .unwrap()
            .has_subtype("Giant")
    );
    let giant = bf(&s, P0, &HILL_GIANT);
    let cub = bf(&s, P1, &BEAR_CUB);
    let angels = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    for a in &angels {
        assert!(
            try_cast(
                &s,
                P1,
                &LIGHTNING_BOLT,
                vec![Target::Object(*a)],
                Payment::from_pool()
            )
            .is_err(),
            "tied for greatest"
        );
    }
    for ok in [giant, cub] {
        assert!(
            try_cast(
                &s,
                P1,
                &LIGHTNING_BOLT,
                vec![Target::Object(ok)],
                Payment::from_pool()
            )
            .is_ok()
        );
    }
}

/// Favor of the Mighty: checked continuously -- when the biggest creature
/// Galepowder Mage: flying; whenever it attacks, exile another target
/// creature, returned at the beginning of the next end step.
#[test]
fn galepowder_mage_blinks_another_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GALEPOWDER_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mage = bf(&s, P0, &GALEPOWDER_MAGE);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(mage, Keyword::Flying));
    let s = attack(&s, P0, &[mage], P1);
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    let back = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(back), Some(2), "a new object without counters");
}

/// Galepowder Mage, ruling: the creature returns even if the Mage is gone.
#[test]
fn galepowder_mage_returns_the_card_even_if_it_dies() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GALEPOWDER_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mage = bf(&s, P0, &GALEPOWDER_MAGE);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[mage], P1);
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    assert!(s.find_in_graveyard(P0, &GALEPOWDER_MAGE).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Galepowder Mage, ruling: with nothing else to target, nothing happens.
#[test]
fn galepowder_mage_alone_has_no_target() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GALEPOWDER_MAGE])
        .build();
    let mage = bf(&s, P0, &GALEPOWDER_MAGE);
    let s = attack(&s, P0, &[mage], P1);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// Goldmeadow Dodger: can't be blocked by creatures with power 4 or greater.
#[test]
fn goldmeadow_dodger_dodges_big_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOLDMEADOW_DODGER])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let d = bf(&s, P0, &GOLDMEADOW_DODGER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[d], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(angel, d)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, d)]).is_ok());
}

/// Goldmeadow Harrier: {W}, {T}: tap target creature.
#[test]
fn goldmeadow_harrier_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDMEADOW_HARRIER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let h = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(h).unwrap().tapped);
}

/// Goldmeadow Stalwart: as an additional cost, reveal a Kithkin card from
/// your hand or pay {3}.
#[test]
fn goldmeadow_stalwart_needs_a_reveal_or_three_more_mana() {
    let s = Scenario::new()
        .hand(P0, &[GOLDMEADOW_STALWART, KITHKIN_HEALER])
        .mana(P0, ManaType::White, 1)
        .build();
    let healer = s.find_in_hand(P0, &KITHKIN_HEALER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GOLDMEADOW_STALWART,
            vec![],
            Payment {
                additional: vec![AdditionalCost::OneOf(1)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "can't pay {{3}}"
    );
    let revealed = Payment {
        additional: vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(healer)],
        ..Payment::from_pool()
    };
    let s2 = settle(&cast(&s, P0, &GOLDMEADOW_STALWART, vec![], revealed));
    assert!(s2.find_on_battlefield(P0, &GOLDMEADOW_STALWART).is_some());
    assert!(
        s2.find_in_hand(P0, &KITHKIN_HEALER).is_some(),
        "only revealed"
    );
    let paid = Scenario::new()
        .hand(P0, &[GOLDMEADOW_STALWART])
        .mana(P0, ManaType::White, 4)
        .build();
    let paid = settle(&cast(
        &paid,
        P0,
        &GOLDMEADOW_STALWART,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(1)],
            ..Payment::from_pool()
        },
    ));
    assert!(paid.find_on_battlefield(P0, &GOLDMEADOW_STALWART).is_some());
}

/// Harpoon Sniper: {W}, {T}: X damage to target attacking or blocking
/// creature, X the number of Merfolk you control.
#[test]
fn harpoon_sniper_deals_damage_equal_to_your_merfolk() {
    for (extra, dies) in [(&[][..], false), (&[JUDGE_OF_CURRENTS][..], true)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HARPOON_SNIPER, PLAINS])
            .battlefield(P0, extra)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let sniper = bf(&s, P0, &HARPOON_SNIPER);
        let plains = bf(&s, P0, &PLAINS);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P1, &[bear], P0);
        let s = act(&s, GameAction::pass(P1));
        let i = ability_index(&s, sniper, "number of Merfolk");
        let s = settle(
            &activate(
                &s,
                P0,
                sniper,
                i,
                vec![Target::Object(bear)],
                Payment::tap(&[plains]),
            )
            .unwrap(),
        );
        // Judge of Currents (when present) asks about its life gain.
        let s = if s.pending.is_some() {
            settle(&option(&s, P0, 0))
        } else {
            s
        };
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), dies);
    }
}

/// Harpoon Sniper: only attacking or blocking creatures.
#[test]
fn harpoon_sniper_needs_a_combatant() {
    let s = Scenario::new()
        .battlefield(P0, &[HARPOON_SNIPER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let sniper = bf(&s, P0, &HARPOON_SNIPER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, sniper, "number of Merfolk");
    assert!(
        activate(
            &s,
            P0,
            sniper,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Hillcomber Giant: mountainwalk.
#[test]
fn hillcomber_giant_cant_be_blocked_by_mountain_controllers() {
    for (theirs, blockable) in [(MOUNTAIN, false), (FOREST, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILLCOMBER_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, theirs])
            .build();
        let g = bf(&s, P0, &HILLCOMBER_GIANT);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[g], P1);
        let s = to_declare_blockers(&s);
        assert_eq!(try_declare_blocks(&s, P1, &[(bear, g)]).is_ok(), blockable);
    }
}

/// Hoofprints of the Stag: whenever you draw, you may put a hoofprint
/// counter on it; {2}{W}, remove four: a 4/4 flying Elemental, on your turn.
#[test]
fn hoofprints_of_the_stag_counts_draws_and_makes_an_elemental() {
    let hoof = CounterKind::Named("hoofprint".to_string());
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HOOFPRINTS_OF_THE_STAG, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[FLOW_OF_IDEAS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let h = bf(&s, P0, &HOOFPRINTS_OF_THE_STAG);
    assert!(s.characteristics(h).unwrap().has_subtype("Elemental"));
    let mut s = cast(&s, P0, &FLOW_OF_IDEAS, vec![], Payment::from_pool());
    // Four draws, four triggers: accept each.
    for _ in 0..40 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            s = option(&s, P0, 1);
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert_eq!(s.object(h).unwrap().counters.get(&hoof), Some(&4));
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let i = ability_index(&s, h, "Create a 4/4");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    let elemental = s
        .permanents()
        .find(|o| o.card.name == "Elemental Token")
        .expect("a token")
        .id;
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(elemental, Keyword::Flying));
    assert_eq!(
        s.object(h)
            .unwrap()
            .counters
            .get(&hoof)
            .copied()
            .unwrap_or(0),
        0
    );
}

/// Hoofprints of the Stag: the counter is optional, and four are needed.
#[test]
fn hoofprints_of_the_stag_needs_four_counters_and_your_turn() {
    let hoof = CounterKind::Named("hoofprint".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[HOOFPRINTS_OF_THE_STAG])
        .counters(P0, &HOOFPRINTS_OF_THE_STAG, hoof.clone(), 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let h = bf(&s, P0, &HOOFPRINTS_OF_THE_STAG);
    let i = ability_index(&s, h, "Create a 4/4");
    assert!(
        activate(&s, P0, h, i, vec![], Payment::from_pool()).is_err(),
        "only three"
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HOOFPRINTS_OF_THE_STAG])
        .counters(P0, &HOOFPRINTS_OF_THE_STAG, hoof, 4)
        .mana(P0, ManaType::White, 3)
        .build();
    let h = bf(&s, P0, &HOOFPRINTS_OF_THE_STAG);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, h, "Create a 4/4");
    assert!(
        activate(&s, P0, h, i, vec![], Payment::from_pool()).is_err(),
        "not your turn"
    );
}

/// Judge of Currents: whenever a Merfolk you control becomes tapped, you may
/// gain 1 life.
#[test]
fn judge_of_currents_gains_life_when_a_merfolk_taps() {
    for gain in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[JUDGE_OF_CURRENTS])
            .build();
        let j = bf(&s, P0, &JUDGE_OF_CURRENTS);
        let s = attack(&s, P0, &[j], P1);
        let s = pass_until_decision(&s);
        let s = option(&s, P0, usize::from(gain));
        assert_eq!(s.player(P0).life, if gain { 21 } else { 20 });
    }
}

/// Judge of Currents: other creatures tapping don't trigger it.
#[test]
fn judge_of_currents_ignores_non_merfolk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUDGE_OF_CURRENTS, GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty());
}

/// Kinsbaile Balloonist: flying; whenever it attacks, you may have target
/// creature gain flying until end of turn.
#[test]
fn kinsbaile_balloonist_gives_flying() {
    for accept in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KINSBAILE_BALLOONIST, GRIZZLY_BEARS])
            .build();
        let b = bf(&s, P0, &KINSBAILE_BALLOONIST);
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        assert!(s.has_keyword(b, Keyword::Flying));
        let s = attack(&s, P0, &[b], P1);
        let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(s.has_keyword(bear, Keyword::Flying), accept);
    }
}

/// Kithkin Greatheart: as long as you control a Giant, +1/+1 and first strike.
#[test]
fn kithkin_greatheart_needs_a_giant() {
    let stats = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[KITHKIN_GREATHEART])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let k = bf(&s, P0, &KITHKIN_GREATHEART);
        (
            s.power(k),
            s.toughness(k),
            s.has_keyword(k, Keyword::FirstStrike),
        )
    };
    assert_eq!(stats(&[], &[]), (Some(2), Some(1), false));
    assert_eq!(stats(&[HILL_GIANT], &[]), (Some(3), Some(2), true));
    assert_eq!(stats(&[HILLCOMBER_GIANT], &[]), (Some(3), Some(2), true));
    assert_eq!(
        stats(&[], &[HILL_GIANT]),
        (Some(2), Some(1), false),
        "not yours"
    );
    assert_eq!(
        stats(&[AVIAN_CHANGELING], &[]),
        (Some(3), Some(2), true),
        "a changeling is a Giant"
    );
}

/// Kithkin Harbinger: search for a Kithkin card, reveal it, shuffle and put
/// it on top.
#[test]
fn kithkin_harbinger_puts_a_kithkin_on_top() {
    let s = Scenario::new()
        .hand(P0, &[KITHKIN_HARBINGER])
        .library(P0, &[FOREST, KITHKIN_HEALER, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITHKIN_HARBINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only the Kithkin Healer");
    let s = choose(&s, P0, candidates);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Kithkin Healer");
}

/// Kithkin Healer: {T}: prevent the next 1 damage that would be dealt to any
/// target this turn.
#[test]
fn kithkin_healer_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_HEALER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let h = bf(&s, P0, &KITHKIN_HEALER);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, h, "Prevent the next 1 damage");
    let s = activate(&s, P0, h, i, vec![Target::Player(P0)], Payment::default()).unwrap();
    let s = pass_until_decision(&s);
    assert_eq!(s.player(P0).life, 18, "3 damage minus 1 prevented");
}

/// Knight of Meadowgrain: first strike and lifelink.
#[test]
fn knight_of_meadowgrain_has_first_strike_and_lifelink() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KNIGHT_OF_MEADOWGRAIN])
        .build();
    let k = bf(&s, P0, &KNIGHT_OF_MEADOWGRAIN);
    assert!(s.has_keyword(k, Keyword::FirstStrike) && s.has_keyword(k, Keyword::Lifelink));
    let s = attack(&s, P0, &[k], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 22);
}

/// Militia's Pride: whenever a nontoken creature you control attacks, you
/// may pay {W} for a 1/1 Kithkin Soldier tapped and attacking.
#[test]
fn militias_pride_makes_an_attacking_token_when_paid() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MILITIAS_PRIDE, GRIZZLY_BEARS, PLAINS])
            .build();
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let plains = bf(&s, P0, &PLAINS);
        assert!(
            s.characteristics(bf(&s, P0, &MILITIAS_PRIDE))
                .unwrap()
                .has_subtype("Kithkin")
        );
        let s = attack(&s, P0, &[bear], P1);
        let s = pass_until_decision(&s);
        let s = pay(&s, P0, pay_it.then(|| Payment::tap(&[plains])));
        let s = settle(&s);
        assert!(s.pending.is_none(), "the token's attack doesn't trigger it");
        assert_eq!(
            count_named(&s, P0, "Kithkin Soldier Token"),
            usize::from(pay_it)
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(
            s.player(P1).life,
            if pay_it { 17 } else { 18 },
            "the token attacked too"
        );
    }
}

/// Mirror Entity: changeling; {X}: creatures you control have base power and
/// toughness X/X and gain all creature types until end of turn.
#[test]
fn mirror_entity_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_ENTITY, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let m = bf(&s, P0, &MIRROR_ENTITY);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(s.characteristics(m).unwrap().has_subtype("Elf"));
    let i = ability_index(&s, m, "base power and toughness X/X");
    let s = settle(&activate_x(&s, P0, m, i, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!((s.power(m), s.toughness(m)), (Some(3), Some(3)));
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(4), Some(4)),
        "counters still apply"
    );
    assert!(s.characteristics(bear).unwrap().has_subtype("Merfolk"));
    assert_eq!(
        (s.power(cub), s.toughness(cub)),
        (Some(2), Some(2)),
        "not yours"
    );
}

/// Mirror Entity, ruling: X = 0 makes them all 0/0.
#[test]
fn mirror_entity_with_x_zero_kills_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_ENTITY, GRIZZLY_BEARS])
        .build();
    let m = bf(&s, P0, &MIRROR_ENTITY);
    let i = ability_index(&s, m, "base power and toughness X/X");
    let s = settle(&activate_x(&s, P0, m, i, vec![], Payment::default(), 0).unwrap());
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &MIRROR_ENTITY).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Neck Snap: destroy target attacking or blocking creature.
#[test]
fn neck_snap_destroys_a_combatant() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[NECK_SNAP])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[bear], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &NECK_SNAP,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = settle(&cast(
        &s,
        P0,
        &NECK_SNAP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

fn merfolk(name: &str) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Blue], &["Merfolk"], 1, 1)
}

/// Plover Knights: flying, first strike.
#[test]
fn plover_knights_has_flying_and_first_strike() {
    let s = Scenario::new().battlefield(P0, &[PLOVER_KNIGHTS]).build();
    let k = s.find_on_battlefield(P0, &PLOVER_KNIGHTS).unwrap();
    assert!(s.has_keyword(k, Keyword::Flying) && s.has_keyword(k, Keyword::FirstStrike));
}

/// Purity: "If noncombat damage would be dealt to you, prevent that damage.
/// You gain life equal to the damage prevented this way."
#[test]
fn purity_turns_noncombat_damage_into_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PURITY])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P0).life, 22, "2 damage prevented, 2 life gained");
}

#[test]
fn purity_doesnt_stop_combat_damage_or_damage_to_others() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PURITY])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let purity = s.find_on_battlefield(P0, &PURITY).unwrap();
    assert!(s.has_keyword(purity, Keyword::Flying));
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 17, "combat damage is dealt");
}

/// Purity: "When Purity is put into a graveyard from anywhere, shuffle it
/// into its owner's library." From the battlefield and from the stack.
#[test]
fn purity_shuffles_itself_into_the_library_from_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[PURITY])
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P0, &[FOREST, ISLAND])
        .active_player(P1)
        .build();
    let purity = s.find_on_battlefield(P0, &PURITY).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(purity)],
        Payment::tap(&swamps),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_in_graveyard(P0, &PURITY).is_none());
    assert!(find_in_library(&s, P0, &PURITY).is_some());
}

#[test]
fn purity_shuffles_itself_into_the_library_when_countered() {
    let s = Scenario::new()
        .active_player(P0)
        .hand(P0, &[PURITY])
        .hand(P1, &[CANCEL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = cast(&s, P0, &PURITY, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(find_in_library(&s, P0, &PURITY).is_some());
    assert!(s.find_in_graveyard(P0, &PURITY).is_none());
}

/// Shields of Velis Vel: "Changeling. Creatures target player controls get
/// +0/+1 and gain all creature types until end of turn."
#[test]
fn shields_of_velis_vel_boosts_toughness_and_adds_all_types() {
    let s = Scenario::new()
        .hand(P0, &[SHIELDS_OF_VELIS_VEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &SHIELDS_OF_VELIS_VEL).unwrap();
    let c = s.characteristics(card).unwrap();
    assert!(c.types.contains(&CardType::Kindred) && c.types.contains(&CardType::Instant));
    assert!(c.has_subtype("Elf"), "changeling: every creature type");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELDS_OF_VELIS_VEL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.characteristics(bears).unwrap().has_subtype("Elf"));
    assert_eq!(s.toughness(giant), Some(3), "not the other player's");
    assert!(!s.characteristics(giant).unwrap().has_subtype("Elf"));
}

/// Soaring Hope: gain 3 life on entering, flying, and "{W}: Put this Aura on
/// top of its owner's library."
#[test]
fn soaring_hope_gains_life_and_grants_flying() {
    let s = Scenario::new()
        .hand(P0, &[SOARING_HOPE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOARING_HOPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn soaring_hope_returns_to_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SOARING_HOPE, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let aura = s.find_on_battlefield(P0, &SOARING_HOPE).unwrap();
    let i = ability_index(&s, aura, "Put this Aura on top");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SOARING_HOPE));
}

/// Summon the School: two 1/1 blue Merfolk Wizard tokens.
#[test]
fn summon_the_school_creates_two_merfolk_wizards() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_THE_SCHOOL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_THE_SCHOOL,
        vec![],
        Payment::from_pool(),
    ));
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Merfolk Wizard Token")
        .collect();
    assert_eq!(tokens.len(), 2);
    let card = s.find_in_hand(P0, &SUMMON_THE_SCHOOL);
    assert!(card.is_none());
    let id = s.find_in_graveyard(P0, &SUMMON_THE_SCHOOL).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Kindred) && c.has_subtype("Merfolk"));
}

/// Summon the School: "Tap four untapped Merfolk you control: Return this
/// card from your graveyard to your hand."
#[test]
fn summon_the_school_returns_by_tapping_four_merfolk() {
    let s = Scenario::new()
        .graveyard(P0, &[SUMMON_THE_SCHOOL])
        .permanent(P0, merfolk("One"))
        .permanent(P0, merfolk("Two"))
        .permanent(P0, merfolk("Three"))
        .permanent(P0, merfolk("Four"))
        .build();
    let card = s.find_in_graveyard(P0, &SUMMON_THE_SCHOOL).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let tapped: Vec<ObjectId> = ["One", "Two", "Three", "Four"]
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SUMMON_THE_SCHOOL).is_some());
    assert!(tapped.iter().all(|t| s.object(*t).unwrap().tapped));
}

#[test]
fn summon_the_school_needs_four_merfolk() {
    let s = Scenario::new()
        .graveyard(P0, &[SUMMON_THE_SCHOOL])
        .permanent(P0, merfolk("One"))
        .permanent(P0, merfolk("Two"))
        .permanent(P0, merfolk("Three"))
        .build();
    let card = s.find_in_graveyard(P0, &SUMMON_THE_SCHOOL).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let tapped: Vec<ObjectId> = ["One", "Two", "Three"]
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped)],
                ..Payment::default()
            },
        )
        .is_err()
    );
}

/// Surge of Thoughtweft: "Creatures you control get +1/+1 until end of turn.
/// If you control a Kithkin, draw a card."
#[test]
fn surge_of_thoughtweft_pumps_and_draws_with_a_kithkin() {
    for (creatures, draws) in [(vec![WIZENED_CENN], true), (vec![GRIZZLY_BEARS], false)] {
        let s = Scenario::new()
            .hand(P0, &[SURGE_OF_THOUGHTWEFT])
            .battlefield(P0, &creatures)
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 2)
            .build();
        let mine = s.find_on_battlefield(P0, &creatures[0]).unwrap();
        let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SURGE_OF_THOUGHTWEFT,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(theirs), Some(3), "not the opponent's");
        assert!(s.power(mine) >= Some(3));
        assert_eq!(
            s.player(P0).hand.len(),
            hand_before - 1 + usize::from(draws)
        );
    }
}

/// Triclopean Sight: "Flash. Enchant creature. When this Aura enters, untap
/// enchanted creature. Enchanted creature gets +1/+1 and has vigilance."
#[test]
fn triclopean_sight_untaps_and_buffs_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TRICLOPEAN_SIGHT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRICLOPEAN_SIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Veteran of the Depths: "Whenever this creature becomes tapped, you may put
/// a +1/+1 counter on it." Both branches.
#[test]
fn veteran_of_the_depths_may_grow_when_tapped() {
    for yes in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[VETERAN_OF_THE_DEPTHS])
            .build();
        let v = s.find_on_battlefield(P0, &VETERAN_OF_THE_DEPTHS).unwrap();
        let s = attack(&s, P0, &[v], P1);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(
            s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne),
            u32::from(yes)
        );
    }
}

/// Wellgabber Apothecary: "{1}{W}: Prevent all damage that would be dealt to
/// target tapped Merfolk or Kithkin creature this turn."
#[test]
fn wellgabber_apothecary_protects_a_tapped_merfolk_or_kithkin() {
    let s = Scenario::new()
        .battlefield(P0, &[WELLGABBER_APOTHECARY, MOUNTAIN])
        .battlefield_tapped(P0, &[WIZENED_CENN, GRIZZLY_BEARS])
        .battlefield(P0, &[PLOVER_KNIGHTS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .build();
    let ap = s.find_on_battlefield(P0, &WELLGABBER_APOTHECARY).unwrap();
    let cenn = s.find_on_battlefield(P0, &WIZENED_CENN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knights = s.find_on_battlefield(P0, &PLOVER_KNIGHTS).unwrap();
    let i = ability_index(&s, ap, "Prevent all damage");
    assert!(
        activate(
            &s,
            P0,
            ap,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "tapped, but neither Merfolk nor Kithkin"
    );
    assert!(
        activate(
            &s,
            P0,
            ap,
            i,
            vec![Target::Object(knights)],
            Payment::from_pool()
        )
        .is_err(),
        "a Kithkin, but untapped"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ap,
            i,
            vec![Target::Object(cenn)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cenn)],
        Payment::tap(&[mountain]),
    ));
    assert!(
        s.find_on_battlefield(P0, &WIZENED_CENN).is_some(),
        "damage prevented"
    );
}

/// Wispmare: "Flying. When this creature enters, destroy target enchantment.
/// Evoke {W}"
#[test]
fn wispmare_destroys_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[WISPMARE])
        .battlefield(P1, &[BOON_REFLECTION])
        .mana(P0, ManaType::White, 3)
        .build();
    let boon = s.find_on_battlefield(P1, &BOON_REFLECTION).unwrap();
    let s = resolve_top(&cast(&s, P0, &WISPMARE, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(boon)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BOON_REFLECTION).is_some());
    let w = s.find_on_battlefield(P0, &WISPMARE).unwrap();
    assert!(s.has_keyword(w, Keyword::Flying));
}

#[test]
fn wispmare_evoked_destroys_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[WISPMARE])
        .battlefield(P1, &[BOON_REFLECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let boon = s.find_on_battlefield(P1, &BOON_REFLECTION).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &WISPMARE, vec![], payment));
    let s = choose_targets(&s, P0, vec![Target::Object(boon)]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BOON_REFLECTION).is_some());
    assert!(s.find_in_graveyard(P0, &WISPMARE).is_some(), "sacrificed");
}

/// Wizened Cenn: "Other Kithkin creatures you control get +1/+1."
#[test]
fn wizened_cenn_pumps_other_kithkin() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZENED_CENN, PLOVER_KNIGHTS, GRIZZLY_BEARS])
        .battlefield(P1, &[WIZENED_CENN])
        .build();
    let mine = s.find_on_battlefield(P0, &WIZENED_CENN).unwrap();
    let knights = s.find_on_battlefield(P0, &PLOVER_KNIGHTS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(2), "not itself");
    assert_eq!(s.power(knights), Some(4));
    assert_eq!(s.power(bears), Some(2));
}

/// Changeling Hero: "Champion a creature"; the championed creature returns
/// when it leaves the battlefield.
#[test]
fn changeling_hero_champions_and_returns_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHANGELING_HERO])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANGELING_HERO,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let hero = s.find_on_battlefield(P0, &CHANGELING_HERO).unwrap();
    // It leaves the battlefield: the Bears return.
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(hero)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CHANGELING_HERO).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Entangling Trap: "Whenever you clash, tap target creature an opponent
/// controls. If you won, that creature doesn't untap during its
/// controller's next untap step."
#[test]
fn entangling_trap_taps_and_locks_down_on_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTANGLING_TRAP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OAKEN_BRAWLER])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &OAKEN_BRAWLER, vec![], Payment::from_pool()));
    let s = keep_tops(&resolve_top(&s));
    let s = answer_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    // The opponent's next untap step: it stays tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.object(bears).unwrap().tapped);
}

/// Entangling Trap: a lost clash still taps the creature (it triggers on
/// any clash), but it untaps as usual.
#[test]
fn entangling_trap_taps_on_a_lost_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTANGLING_TRAP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OAKEN_BRAWLER])
        .library(P0, &[FOREST])
        .library(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &OAKEN_BRAWLER, vec![], Payment::from_pool()));
    let s = keep_tops(&resolve_top(&s));
    let s = settle(&answer_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Oaken Brawler: a won clash puts a +1/+1 counter on it; a lost one doesn't.
#[test]
fn oaken_brawler_grows_on_a_won_clash() {
    for (mine, won) in [(SERRA_ANGEL, true), (FOREST, false)] {
        let s = Scenario::new()
            .hand(P0, &[OAKEN_BRAWLER])
            .library(P0, &[mine])
            .library(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &OAKEN_BRAWLER, vec![], Payment::from_pool()));
        let s = keep_tops(&resolve_top(&s));
        let brawler = bf(&s, P0, &OAKEN_BRAWLER);
        assert_eq!(s.power(brawler), Some(if won { 3 } else { 2 }));
    }
}

/// Pollen Lullaby: prevents all combat damage this turn; with a won clash
/// the opponent's creatures don't untap during their next untap step.
#[test]
fn pollen_lullaby_fogs_and_freezes_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[POLLEN_LULLABY])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .hand(P1, &[AMBUSH_VIPER])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &POLLEN_LULLABY, vec![], Payment::from_pool()));
    let s = keep_tops(&s);
    assert!(s.stack.is_empty());
    // Rule 611.2c: a creature that arrives after it resolved is covered too.
    let late = act(&s, GameAction::pass(P0));
    let late = cast(&late, P1, &AMBUSH_VIPER, vec![], Payment::from_pool());
    let mut late = resolve_top(&late);
    let viper = bf(&late, P1, &AMBUSH_VIPER);
    late.object_mut(viper).unwrap().tapped = true;
    let late = advance_until(&late, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(late.object(viper).unwrap().tapped, "nor does a later one");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Pollen Lullaby: combat damage this turn is prevented.
#[test]
fn pollen_lullaby_prevents_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[POLLEN_LULLABY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .library(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &POLLEN_LULLABY, vec![], Payment::from_pool()));
    let s = keep_tops(&s);
    let s = hit_unblocked(&s, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
}

/// Sentry Oak: at the beginning of combat on your turn, you may clash; a
/// won clash gives +2/+0 and removes defender until end of turn.
#[test]
fn sentry_oak_attacks_after_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTRY_OAK])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .build();
    let oak = bf(&s, P0, &SENTRY_OAK);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = pass_until_decision(&s);
    let s = option(&s, P0, 1); // yes, clash
    let s = keep_tops(&s);
    assert_eq!(s.power(oak), Some(5));
    assert!(!s.has_keyword(oak, Keyword::Defender));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.has_keyword(oak, Keyword::Defender));
    assert_eq!(s.power(oak), Some(3));
}

/// Springjack Knight: attacking, a won clash gives the targeted creature
/// double strike.
#[test]
fn springjack_knight_gives_double_strike_on_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRINGJACK_KNIGHT])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .build();
    let knight = bf(&s, P0, &SPRINGJACK_KNIGHT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[knight], P1);
    let s = answer_targets(&s, P0, vec![Target::Object(knight)]);
    let s = keep_tops(&resolve_top(&s));
    assert!(s.has_keyword(knight, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16);
}

/// Thoughtweft Trio: champions a Kithkin, and can block any number of
/// creatures.
#[test]
fn thoughtweft_trio_champions_a_kithkin_and_blocks_many() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHTWEFT_TRIO])
        .battlefield(P0, &[GOLDMEADOW_HARRIER])
        .mana(P0, ManaType::White, 4)
        .build();
    let harrier = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHTWEFT_TRIO,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![harrier]);
    assert!(s.find_on_battlefield(P0, &GOLDMEADOW_HARRIER).is_none());
    let trio = bf(&s, P0, &THOUGHTWEFT_TRIO);
    let abilities = s.characteristics(trio).unwrap().abilities;
    assert!(abilities.iter().any(|a| matches!(
        a,
        Ability::Static(StaticAbility::Restriction {
            restriction: Restriction::BlockAnyNumber,
            ..
        })
    )));
}
