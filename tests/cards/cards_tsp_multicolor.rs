//! Behaviour tests for the multicolor Time Spiral (TSP) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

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

/// Dementia Sliver: every Sliver has "{T}: Choose a card name. Target
/// opponent reveals a card at random from their hand. If that card has the
/// chosen name, that player discards it. Activate only during your turn."
#[test]
fn dementia_sliver_discards_a_named_card() {
    let run = |named: &str| {
        let s = Scenario::new()
            .battlefield(P0, &[DEMENTIA_SLIVER])
            .hand(P1, &[GRIZZLY_BEARS])
            .build();
        let sliver = bf(&s, P0, &DEMENTIA_SLIVER);
        let i = ability_index(&s, sliver, "Choose a card name");
        let s = activate(
            &s,
            P0,
            sliver,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let s = name(&s, P0, named);
        settle(&s)
    };
    let hit = run("Grizzly Bears");
    assert!(hit.player(P1).hand.is_empty());
    assert!(hit.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let miss = run("Hill Giant");
    assert_eq!(miss.player(P1).hand.len(), 1);
}

/// Dementia Sliver: "Activate only during your turn": the opponent's Sliver
/// (which has the ability too) can't use it during P0's turn, but can during
/// its own.
#[test]
fn dementia_sliver_works_only_on_its_controllers_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMENTIA_SLIVER])
        .battlefield(P1, &[MIGHT_SLIVER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = bf(&s, P1, &MIGHT_SLIVER);
    let j = ability_index(&s, theirs, "Choose a card name");
    // P0 casts a spell and passes, so P1 has priority during P0's turn.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    assert!(
        activate(
            &s,
            P1,
            theirs,
            j,
            vec![Target::Player(P0)],
            Payment::default()
        )
        .is_err(),
        "not P1's turn"
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEMENTIA_SLIVER])
        .battlefield(P1, &[MIGHT_SLIVER])
        .build();
    let theirs = bf(&s, P1, &MIGHT_SLIVER);
    assert!(
        activate(
            &s,
            P1,
            theirs,
            j,
            vec![Target::Player(P0)],
            Payment::default()
        )
        .is_ok(),
        "the opponent's Sliver on their own turn"
    );
}

/// Firewake Sliver: all Sliver creatures have haste; "All Slivers have '{1},
/// Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of
/// turn.'"
#[test]
fn firewake_sliver_gives_haste_and_a_sacrifice_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREWAKE_SLIVER, TWO_HEADED_SLIVER])
        .battlefield(P1, &[MIGHT_SLIVER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let firewake = bf(&s, P0, &FIREWAKE_SLIVER);
    let other = bf(&s, P0, &TWO_HEADED_SLIVER);
    let theirs = bf(&s, P1, &MIGHT_SLIVER);
    assert!(s.has_keyword(other, Keyword::Haste));
    assert!(s.has_keyword(theirs, Keyword::Haste));
    let i = ability_index(&s, firewake, "Sacrifice this permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            firewake,
            i,
            vec![Target::Object(other)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(other), s.toughness(other)), (Some(5), Some(5)));
    assert!(s.find_in_graveyard(P0, &FIREWAKE_SLIVER).is_some());
}

/// Ghostflame Sliver: all Slivers are colorless (a Sliver of any player);
/// other creatures keep their colors.
#[test]
fn ghostflame_sliver_makes_slivers_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOSTFLAME_SLIVER, AIR_ELEMENTAL])
        .battlefield(P1, &[MIGHT_SLIVER])
        .build();
    let me = bf(&s, P0, &GHOSTFLAME_SLIVER);
    let theirs = bf(&s, P1, &MIGHT_SLIVER);
    let air = bf(&s, P0, &AIR_ELEMENTAL);
    assert!(s.characteristics(me).unwrap().colors.is_empty());
    assert!(s.characteristics(theirs).unwrap().colors.is_empty());
    assert!(!s.characteristics(air).unwrap().colors.is_empty());
}

/// Harmonic Sliver: all Slivers have "When this permanent enters, destroy
/// target artifact or enchantment" (itself included).
#[test]
fn harmonic_sliver_destroys_an_artifact_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[HARMONIC_SLIVER])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARMONIC_SLIVER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = settle(&s);
    assert!(s.object(ring).is_none());
}

/// Ith, High Arcanist: vigilance; suspend 4—{W}{U}.
#[test]
fn ith_can_be_suspended() {
    let s = Scenario::new()
        .hand(P0, &[ITH_HIGH_ARCANIST])
        .battlefield(P0, &[ITH_HIGH_ARCANIST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let on_bf = bf(&s, P0, &ITH_HIGH_ARCANIST);
    assert!(s.has_keyword(on_bf, Keyword::Vigilance));
    let card = s.find_in_hand(P0, &ITH_HIGH_ARCANIST).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{W}{U}")
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &ITH_HIGH_ARCANIST);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 4);
}

/// Ith, High Arcanist: "{T}: Untap target attacking creature. Prevent all
/// combat damage that would be dealt to and dealt by that creature this
/// turn."
#[test]
fn ith_untaps_an_attacker_and_prevents_its_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ITH_HIGH_ARCANIST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let ith = bf(&s, P0, &ITH_HIGH_ARCANIST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, bears)]).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    let i = ability_index(&s, ith, "Untap target attacking creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ith,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Kaervek the Merciless: whenever an opponent casts a spell, it deals
/// damage equal to that spell's mana value to any target; not for your own
/// spells.
#[test]
fn kaervek_burns_for_an_opponents_spells_mana_value() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAERVEK_THE_MERCILESS])
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
    let s = Scenario::new()
        .battlefield(P0, &[KAERVEK_THE_MERCILESS])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for your own spell");
}

/// Mishra, Artificer Prodigy: whenever you cast an artifact spell, you may
/// search your graveyard, hand and/or library for a card with the same name
/// and put it onto the battlefield.
#[test]
fn mishra_fetches_a_copy_from_hand_or_library() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MISHRA_ARTIFICER_PRODIGY])
            .hand(P0, &[SOL_RING, SOL_RING])
            .library(P0, &[SOL_RING, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    // From the hand (the second choice among single zones).
    let s = build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    let other = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![other]);
    let s = settle(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert!(s.find_in_hand(P0, &SOL_RING).is_none());
    // From the library.
    let s = build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 2);
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    let s = settle(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert!(find_in_library(&s, P0, &SOL_RING).is_none());
}

/// Opaline Sliver: every Sliver has "Whenever this permanent becomes the
/// target of a spell an opponent controls, you may draw a card."
#[test]
fn opaline_sliver_draws_when_an_opponents_spell_targets_a_sliver() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OPALINE_SLIVER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let sliver = bf(&s, P0, &OPALINE_SLIVER);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(sliver)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Opaline Sliver: your own spell targeting a Sliver doesn't trigger it.
#[test]
fn opaline_sliver_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[OPALINE_SLIVER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let sliver = bf(&s, P0, &OPALINE_SLIVER);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sliver)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Saffi Eriksdotter: sacrifice it: when target creature is put into your
/// graveyard this turn, return that card to the battlefield; once only.
#[test]
fn saffi_returns_a_creature_that_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFFI_ERIKSDOTTER, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let saffi = bf(&s, P0, &SAFFI_ERIKSDOTTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, saffi, "Sacrifice Saffi");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            saffi,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    // Only once: the new Bears dies for good.
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(back)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Saffi Eriksdotter: an opponent's creature goes to its owner's graveyard,
/// not yours, so it isn't returned.
#[test]
fn saffi_ignores_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFFI_ERIKSDOTTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let saffi = bf(&s, P0, &SAFFI_ERIKSDOTTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, saffi, "Sacrifice Saffi");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            saffi,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Dralnu, Lich Lord -----

/// The permanents Dralnu's controller is asked to sacrifice, and how many.
fn dralnu_sacrifice(s: &GameState, player: PlayerId) -> (usize, Vec<ObjectId>) {
    match &s.pending {
        Some(Decision::ReplacementEffectChoice {
            player: p,
            choice: EffectChoice::Sacrifice {
                count, candidates, ..
            },
            ..
        }) if *p == player => (*count, candidates.clone()),
        other => panic!("expected {player:?} to sacrifice, got {other:?}"),
    }
}

/// Combat damage to Dralnu is replaced: its controller sacrifices that many
/// permanents of their choice (asked before the damage), and Dralnu is
/// dealt no damage; it still deals its own.
#[test]
fn dralnu_sacrifices_that_many_permanents_instead_of_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DRALNU_LICH_LORD, ISLAND, SWAMP, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let dralnu = s.find_on_battlefield(P0, &DRALNU_LICH_LORD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[dralnu], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, dralnu);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::ReplacementEffectChoice { .. }))
    });
    let (count, candidates) = dralnu_sacrifice(&s, P0);
    assert_eq!(count, 2, "the Bears' 2 damage");
    assert_eq!(candidates.len(), 4, "Dralnu and three lands");
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![island, swamp]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
    assert!(s.find_on_battlefield(P0, &SWAMP).is_none());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert_eq!(s.object(dralnu).unwrap().damage, 0);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "Dralnu's 3 damage"
    );
}

/// Ruling: Dralnu may be one of the permanents sacrificed.
#[test]
fn dralnu_may_sacrifice_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[DRALNU_LICH_LORD, ISLAND, SWAMP, PLAINS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let dralnu = s.find_on_battlefield(P0, &DRALNU_LICH_LORD).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolt,
            vec![Target::Object(dralnu)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let (count, _) = dralnu_sacrifice(&s, P0);
    assert_eq!(count, 3);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![dralnu, island, swamp]);
    assert!(s.find_in_graveyard(P0, &DRALNU_LICH_LORD).is_some());
    assert!(s.find_all_on_battlefield(P0, &ISLAND).is_empty());
    assert!(s.find_all_on_battlefield(P0, &SWAMP).is_empty());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some(), "the one kept");
}

/// Ruling: dealt more damage than the permanents its controller controls,
/// they sacrifice them all; nothing to choose.
#[test]
fn dralnu_sacrifices_everything_when_dealt_more_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DRALNU_LICH_LORD, ISLAND])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let dralnu = s.find_on_battlefield(P0, &DRALNU_LICH_LORD).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolt,
            vec![Target::Object(dralnu)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &DRALNU_LICH_LORD).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// "{T}: Target instant or sorcery card in your graveyard gains flashback
/// until end of turn. The flashback cost is equal to its mana cost": cast
/// from the graveyard for its mana cost, then exiled.
#[test]
fn dralnu_gives_a_card_in_your_graveyard_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[DRALNU_LICH_LORD])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let dralnu = s.find_on_battlefield(P0, &DRALNU_LICH_LORD).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dralnu,
            1,
            vec![Target::Object(bolt)],
            Payment::default(),
        )
        .unwrap(),
    );
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, bolt)
                .targets(vec![Target::Player(P1)])
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(), "exiled");
}

/// Mishra, Artificer Prodigy: the copy can also come from the graveyard.
#[test]
fn mishra_fetches_a_copy_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRA_ARTIFICER_PRODIGY])
        .hand(P0, &[SOL_RING])
        .graveyard(P0, &[SOL_RING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    let s = settle(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none());
}

/// Scion of the Ur-Dragon: "{2}: Search your library for a Dragon permanent
/// card and put it into your graveyard. If you do, [it] becomes a copy of
/// that card until end of turn. Then shuffle." (ruling: as the copy it has
/// lost this ability.)
#[test]
fn scion_of_the_ur_dragon_becomes_a_copy_of_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_THE_UR_DRAGON])
        .library(P0, &[GRIZZLY_BEARS, PARDIC_DRAGON, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scion = bf(&s, P0, &SCION_OF_THE_UR_DRAGON);
    let i = ability_index(&s, scion, "Search your library for a Dragon");
    let s = resolve_top(&activate(&s, P0, scion, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("search: {:?}", s.pending)
    };
    assert_eq!(candidates.len(), 1, "only the Dragon permanent card");
    let dragon = find_in_library(&s, P0, &PARDIC_DRAGON).unwrap();
    let s = settle(&choose(&s, P0, vec![dragon]));
    assert!(s.find_in_graveyard(P0, &PARDIC_DRAGON).is_some());
    let id = bf(&s, P0, &PARDIC_DRAGON);
    assert_eq!(s.object(id).unwrap().card.name, "Pardic Dragon");
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    assert!(
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .all(|a| !matches!(a, Ability::Activated(ActivatedAbility { text: Some(t), .. }) if t.contains("Search your library")))
    );
}

/// Scion of the Ur-Dragon: with no Dragon permanent card in the library
/// it stays itself.
#[test]
fn scion_of_the_ur_dragon_stays_itself_without_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_THE_UR_DRAGON])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scion = bf(&s, P0, &SCION_OF_THE_UR_DRAGON);
    let i = ability_index(&s, scion, "Search your library for a Dragon");
    let s = resolve_top(&activate(&s, P0, scion, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    assert_eq!(s.object(scion).unwrap().card.name, "Scion of the Ur-Dragon");
}

/// Stonebrow, Krosan Hero: trample; whenever a creature you control with
/// trample attacks, it gets +2/+2 until end of turn (not a creature
/// without trample).
#[test]
fn stonebrow_pumps_attacking_tramplers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STONEBROW_KROSAN_HERO, HAVENWOOD_WURM, GRIZZLY_BEARS])
        .build();
    let stonebrow = bf(&s, P0, &STONEBROW_KROSAN_HERO);
    let wurm = bf(&s, P0, &HAVENWOOD_WURM);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P0, &[stonebrow, wurm, bears], P1));
    assert_eq!(
        (s.power(stonebrow), s.toughness(stonebrow)),
        (Some(6), Some(6))
    );
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(7), Some(8)));
    assert_eq!(s.power(bears), Some(2));
}
