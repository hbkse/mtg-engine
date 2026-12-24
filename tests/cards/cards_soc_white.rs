//! Behaviour tests for the white Secrets of Strixhaven Commander (SOC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// Augusta attacks beside `others` with those graveyards; the attack trigger
/// is on the stack.
fn augusta_attacks(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AUGUSTA_ORDER_RETURNED, GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, mine)
        .graveyard(P1, theirs)
        .build();
    let augusta = bf(&s, P0, &AUGUSTA_ORDER_RETURNED);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[augusta, bears], P1);
    assert!(s.pending.is_none(), "no target yet (ruling)");
    s
}

/// Each player chooses, the active player first, the cards are exiled
/// together, and each nonland one is a counter on a target attacking
/// creature.
#[test]
fn augusta_exiles_a_card_from_each_graveyard() {
    let s = resolve_top(&augusta_attacks(
        &[FOREST, SERRA_ANGEL],
        &[LIGHTNING_BOLT, SWAMP],
    ));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.exile.is_empty(), "exiled together, after both chose");
    let s = choose(&s, P1, vec![bolt]);
    assert_eq!(s.exile.len(), 2);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the giant isn't attacking"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (4, 4));
}

/// A land and a nonland: one counter. Two lands, or empty graveyards: no
/// reflexive trigger.
#[test]
fn augusta_counts_only_nonland_cards() {
    // Resolves the trigger; each player with a card exiles their only one.
    let resolved = |mine: &[OracleId], theirs: &[OracleId]| {
        let mut s = resolve_top(&augusta_attacks(mine, theirs));
        for player in [P0, P1] {
            if let Some(&card) = s.player(player).graveyard.first() {
                s = choose(&s, player, vec![card]);
            }
        }
        assert_eq!(s.exile.len(), mine.len() + theirs.len());
        s
    };
    for (mine, theirs) in [
        (&[FOREST][..], &[LIGHTNING_BOLT][..]),
        (&[], &[LIGHTNING_BOLT]),
    ] {
        let s = resolved(mine, theirs);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        assert_eq!(pt(&s, bears), (3, 3));
    }
    for (mine, theirs) in [(&[FOREST][..], &[SWAMP][..]), (&[], &[])] {
        let s = resolved(mine, theirs);
        assert!(s.pending.is_none() && s.stack.is_empty());
    }
}

/// Ceaseless Conflict: a Spirit for each nontoken creature you controlled
/// that was destroyed: not for tokens, the opponent's, or an indestructible
/// one.
#[test]
fn ceaseless_conflict_makes_a_spirit_for_each_nontoken_creature_destroyed() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, DARKSTEEL_MYR])
            .permanent(
                P0,
                mtg_engine::cards::tokens::token(
                    &mtg_engine::cards::token_ids::INKLING_2_1_WHITE_BLACK,
                )
                .unwrap(),
            )
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CEASELESS_CONFLICT]),
        P0,
    )
    .build();
    assert_eq!(tokens(&s, P0).len(), 1);
    let s = play(&s, P0, &CEASELESS_CONFLICT, vec![]);
    let spirits = tokens(&s, P0);
    assert_eq!(spirits.len(), 2);
    for t in &spirits {
        let c = s.characteristics(*t).unwrap();
        assert_eq!((c.power, c.toughness), (Some(3), Some(2)));
        assert!(c.has_subtype("Spirit"));
        assert!(c.colors.contains(&Color::Red) && c.colors.contains(&Color::White));
    }
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_MYR).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(tokens(&s, P1).is_empty());
}

/// Eiganjo Dynastorian: attacking with two creatures prepares it, with one
/// doesn't; its Replenish returns every enchantment card, and an Aura goes
/// onto a creature.
#[test]
fn eiganjo_dynastorian_is_prepared_by_a_two_creature_attack() {
    let start = plenty(
        Scenario::new()
            .battlefield(P0, &[EIGANJO_DYNASTORIAN_REPLENISH, GRIZZLY_BEARS])
            .graveyard(P0, &[GLORIOUS_ANTHEM, HOLY_STRENGTH, SOL_RING])
            .graveyard(P1, &[UNHOLY_STRENGTH]),
        P0,
    )
    .step(Step::DeclareAttackers)
    .build();
    let fox = bf(&start, P0, &EIGANJO_DYNASTORIAN_REPLENISH);
    let bears = bf(&start, P0, &GRIZZLY_BEARS);
    let s = attack(&start, P0, &[fox], P1);
    assert!(s.stack.is_empty());
    assert!(!s.object(fox).unwrap().tapped, "vigilance");

    let s = resolve_top(&attack(&start, P0, &[fox, bears], P1));
    assert!(is_prepared(&s, fox));
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    s.players[0].mana_pool.add(ManaType::White, 4);
    let s = resolve_top(&cast_prepared(&s, P0, fox, vec![], Payment::from_pool()).unwrap());
    assert!(!is_prepared(&s, fox));
    // Rule 613.7m: the order of the two enchantments' timestamps, then what
    // the Aura enchants (303.4f).
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderTimestamps { objects, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    let s = choose(&s, P0, objects);
    assert!(matches!(s.pending, Some(Decision::ChooseEnchanted { .. })));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &UNHOLY_STRENGTH).is_some());
}

/// Forum Filibuster at your upkeep with the token made: the reflexive
/// trigger's target is being chosen.
fn filibuster(graveyard: &[OracleId]) -> GameState {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[FORUM_FILIBUSTER])
            .graveyard(P0, graveyard),
        P0,
    );
    assert!(s.pending.is_none(), "no target as it triggers (ruling)");
    resolve_top(&s)
}

#[test]
fn forum_filibuster_attaches_an_aura_or_equipment_to_the_token() {
    for (card, power) in [(BONESPLITTER, 4), (HOLY_STRENGTH, 3)] {
        let s = filibuster(&[card.clone(), SOL_RING]);
        let token = tokens(&s, P0)[0];
        assert_eq!(pt(&s, token), (2, 1));
        assert!(s.has_keyword(token, Keyword::Flying));
        let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(ring)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        let back = bf(&s, P0, &card);
        assert_eq!(s.object(back).unwrap().attached_to, Some(token));
        assert_eq!(s.power(token), Some(power));
    }
}

/// "Up to one": none may be chosen, and the token is still made.
#[test]
fn forum_filibuster_target_is_optional() {
    let s = filibuster(&[BONESPLITTER]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(tokens(&s, P0).len(), 1);
    assert!(s.find_in_graveyard(P0, &BONESPLITTER).is_some());
}

/// The token dies before the reflexive trigger resolves: the Equipment enters
/// unattached (301.5e), an Aura stays in the graveyard (303.4i).
#[test]
fn forum_filibuster_when_the_token_is_gone() {
    for (card, enters) in [(BONESPLITTER, true), (HOLY_STRENGTH, false)] {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[FORUM_FILIBUSTER, FOREST, MOUNTAIN])
                .hand(P0, &[LIGHTNING_BOLT])
                .graveyard(P0, std::slice::from_ref(&card)),
            P0,
        );
        let s = resolve_top(&s);
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let s = choose_targets(&s, P0, vec![Target::Object(id)]);
        let token = tokens(&s, P0)[0];
        let mountain = bf(&s, P0, &MOUNTAIN);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(token)],
            Payment::tap(&[mountain]),
        );
        let s = resolve_stack(&s);
        assert!(tokens(&s, P0).is_empty());
        assert_eq!(s.find_on_battlefield(P0, &card).is_some(), enters);
        assert_eq!(s.find_in_graveyard(P0, &card).is_some(), !enters);
    }
}

fn herald_enters() -> GameState {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[HERALD_OF_AMITY])
            .library(
                P0,
                &[
                    FOREST,
                    PACIFISM,
                    SERRA_ANGEL,
                    HOLY_STRENGTH,
                    GLORIOUS_ANTHEM,
                    ISLAND,
                    SWAMP,
                    PLAINS,
                    MOUNTAIN,
                ],
            ),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &HERALD_OF_AMITY, vec![]));
    assert_eq!(s.exile.len(), 8);
    s
}

/// Herald of Amity: one Aura spell among the eight, free; the rest go to the
/// bottom.
#[test]
fn herald_of_amity_casts_an_aura_from_the_top_eight() {
    let s = herald_enters();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let aura = exiled(&s, &HOLY_STRENGTH);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => assert_eq!(
            *candidates,
            vec![exiled(&s, &PACIFISM), aura],
            "no Glorious Anthem"
        ),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![aura]);
    let s = cast_from(&s, P0, aura, vec![Target::Object(bears)], free()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "one spell only: {:?}", s.pending);
    assert!(s.exile.is_empty());
    assert_eq!(pt(&s, bears), (3, 4));
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 8);
    assert_eq!(
        s.object(library[0]).unwrap().card.name,
        "Mountain",
        "the ninth card is on top now"
    );
}

#[test]
fn herald_of_amity_may_decline() {
    let s = choose(&herald_enters(), P0, vec![]);
    let s = resolve_stack(&s);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 9);
}

/// "It gets +X/+X, where X is the number of Auras you control": yours only,
/// counted as the ability resolves.
#[test]
fn herald_of_amity_counts_your_auras_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HERALD_OF_AMITY, GRIZZLY_BEARS, GLORIOUS_ANTHEM])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P1, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let herald = bf(&s, P0, &HERALD_OF_AMITY);
    let s = resolve_top(&attack(&s, P0, &[herald], P1));
    assert_eq!(pt(&s, herald), (5, 5), "2/2, the Anthem and two Auras");
}

/// Vanguard of the Restless: no commander was cast, so Spirits get +0/+0; a
/// Spirit entering offers {2}{W} to return it.
#[test]
fn vanguard_of_the_restless_returns_when_a_spirit_enters() {
    let build = || {
        let s = plenty(
            Scenario::new()
                .graveyard(P0, &[VANGUARD_OF_THE_RESTLESS])
                .hand(P0, &[AUGUSTA_ORDER_RETURNED, GRIZZLY_BEARS]),
            P0,
        )
        .build();
        let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
        assert!(s.stack.is_empty(), "no Spirit");
        resolve_top(&play(&s, P0, &AUGUSTA_ORDER_RETURNED, vec![]))
    };
    let s = pay(&build(), P0, Some(Payment::from_pool()));
    let s = resolve_stack(&s);
    let vanguard = bf(&s, P0, &VANGUARD_OF_THE_RESTLESS);
    assert_eq!(pt(&s, vanguard), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &AUGUSTA_ORDER_RETURNED)), (1, 3));
    let s = pay(&build(), P0, None);
    assert!(s.find_in_graveyard(P0, &VANGUARD_OF_THE_RESTLESS).is_some());
}

/// It triggers only from the graveyard, and only for your Spirits.
#[test]
fn vanguard_of_the_restless_ignores_the_opponents_spirits() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .graveyard(P0, &[VANGUARD_OF_THE_RESTLESS])
            .hand(P1, &[AUGUSTA_ORDER_RETURNED]),
        P1,
    )
    .build();
    let s = play(&s, P1, &AUGUSTA_ORDER_RETURNED, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Vanguard of the Restless: were every spell a commander, your Spirits get
/// +1/+1 for each cast from the command zone.
#[test]
fn vanguard_of_the_restless_counts_commander_casts() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&VANGUARD_OF_THE_RESTLESS))
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P1, test_commander())
        .build();
    let vanguard = bf(&s, P0, &VANGUARD_OF_THE_RESTLESS);
    assert_eq!(pt(&s, vanguard), (2, 2));
    let s = cast_test_commanders(&s, P0, 1);
    assert_eq!(pt(&s, vanguard), (3, 3));
}
