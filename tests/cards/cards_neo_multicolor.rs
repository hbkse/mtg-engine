//! Kamigawa: Neon Dynasty, multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Hinata, Dawn-Crowned: "Spells you cast cost {1} less to cast for each
/// target. Spells your opponents cast cost {1} more to cast for each
/// target."
#[test]
fn hinata_changes_costs_for_each_target() {
    let s = Scenario::new()
        .battlefield(P0, &[HINATA_DAWN_CROWNED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // {1}{W} less {1}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_some());

    let board = |red: u32| {
        Scenario::new()
            .battlefield(P0, &[HINATA_DAWN_CROWNED])
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, red)
            .build()
    };
    let shock = |s: &GameState| {
        try_cast(
            s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    assert!(shock(&board(1)).is_err(), "{{R}} more {{1}}");
    assert!(shock(&board(2)).is_ok());
}

/// The attack of Bear Cub and Llanowar Elves against P1, unblocked, with P0
/// to act in the declare blockers step.
fn unblocked_attack(s: GameState) -> GameState {
    let attackers: Vec<ObjectId> = [BEAR_CUB, LLANOWAR_ELVES]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    act(&s, GameAction::declare_blockers(P1, vec![]).build())
}

/// Activates the ninjutsu of `ninja` (in P0's hand), returning `returned`
/// and tapping `lands`.
fn ninjutsu(
    s: &GameState,
    ninja: &OracleId,
    returned: &OracleId,
    lands: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, ninja).unwrap();
    let returned = s.find_on_battlefield(P0, returned).unwrap();
    let index = ability_index(s, card, "Ninjutsu");
    activate(
        s,
        P0,
        card,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(returned)],
            ..Payment::tap(lands)
        },
    )
}

/// Satoru Umezawa: each creature card in hand has ninjutsu {2}{U}{B};
/// "Whenever you activate a ninjutsu ability, look at the top three cards
/// ... This ability triggers only once each turn."
#[test]
fn satoru_grants_ninjutsu_and_digs_once_each_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SATORU_UMEZAWA, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, SWAMP, SWAMP, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .library(P0, &[OPT, SHOCK, PACIFISM, MOUNTAIN])
        .build();
    let s = unblocked_attack(s);
    let lands = |s: &GameState, kinds: &[OracleId]| -> Vec<ObjectId> {
        let mut used = vec![];
        for k in kinds {
            let land = s
                .find_all_on_battlefield(P0, k)
                .into_iter()
                .find(|l| !s.object(*l).unwrap().tapped && !used.contains(l))
                .unwrap();
            used.push(land);
        }
        used
    };
    let paying = lands(&s, &[ISLAND, SWAMP, PLAINS, PLAINS]);
    let s = ninjutsu(&s, &GRIZZLY_BEARS, &BEAR_CUB, &paying).unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and Satoru's trigger");
    let s = resolve_top(&s);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected to order the rest: {:?}", s.pending);
    };
    let s = resolve_top(&choose(&s, P0, cards));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The second activation this turn doesn't trigger it.
    let paying = lands(&s, &[ISLAND, SWAMP, PLAINS, PLAINS]);
    let s = ninjutsu(&s, &SAVANNAH_LIONS, &LLANOWAR_ELVES, &paying).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Silver-Fur Master: "Ninjutsu {U}{B}"; "Ninjutsu abilities you activate
/// cost {1} less to activate"; "Other Ninja and Rogue creatures you control
/// get +1/+1."
#[test]
fn silver_fur_master_cheapens_ninjutsu_and_pumps_ninjas() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[SATORU_UMEZAWA, BEAR_CUB, LLANOWAR_ELVES, ISLAND, SWAMP],
        )
        .battlefield(P0, &[ISLAND, SWAMP, PLAINS])
        .hand(P0, &[SILVER_FUR_MASTER, GRIZZLY_BEARS])
        .library(P0, &[OPT, SHOCK, PACIFISM])
        .build();
    let satoru = s.find_on_battlefield(P0, &SATORU_UMEZAWA).unwrap();
    assert_eq!((s.power(satoru), s.toughness(satoru)), (Some(2), Some(4)));
    let s = unblocked_attack(s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    // Its own ninjutsu: {U}{B} (no generic mana to take off).
    let s = ninjutsu(&s, &SILVER_FUR_MASTER, &BEAR_CUB, &[islands[0], swamps[0]]).unwrap();
    let mut s = s;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => choose(&s, P0, cards.clone()),
            Some(_) => {
                let top = find_in_library(&s, P0, &OPT).unwrap();
                choose(&s, P0, vec![top])
            }
            None => resolve_top(&s),
        };
    }
    assert!(s.find_on_battlefield(P0, &SILVER_FUR_MASTER).is_some());
    assert_eq!((s.power(satoru), s.toughness(satoru)), (Some(3), Some(5)));
    // Satoru's {2}{U}{B} for Grizzly Bears costs {1}{U}{B} now.
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = ninjutsu(
        &s,
        &GRIZZLY_BEARS,
        &LLANOWAR_ELVES,
        &[islands[1], swamps[1], plains],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// The permanents `player` controls with this name (tokens).
fn named_on_battlefield(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Two libraries so a turn can pass (and P1 can draw).
fn with_libraries(s: Scenario) -> Scenario {
    s.unknown_library(P0, 8).unknown_library(P1, 8)
}

// ----- "Attacks alone" Samurai and Warriors --------------------------------

/// Asari Captain: whenever a Samurai or Warrior you control attacks alone,
/// it gets +1/+0 for each Samurai or Warrior you control.
#[test]
fn asari_captain_pumps_a_lone_attacker_by_the_samurai_and_warriors() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASARI_CAPTAIN, ELVISH_WARRIOR, BEAR_CUB])
        .build();
    let captain = s.find_on_battlefield(P0, &ASARI_CAPTAIN).unwrap();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(captain, Keyword::Haste));
    let base = s.power(warrior).unwrap();
    // The Captain and the Warrior count: +2/+0 for the lone Warrior.
    let alone = resolve_top(&attack(&s, P0, &[warrior], P1));
    assert_eq!(alone.power(warrior), Some(base + 2));
    assert_eq!(alone.toughness(warrior), s.toughness(warrior));
    assert_eq!(alone.power(captain), Some(4), "only the attacker");
    let alone = resolve_top(&attack(&s, P0, &[captain], P1));
    assert_eq!(alone.power(captain), Some(6));
    // Not alone, or not a Samurai or Warrior: nothing.
    assert!(attack(&s, P0, &[captain, warrior], P1).stack.is_empty());
    assert!(attack(&s, P0, &[bear], P1).stack.is_empty());
}

/// Raiyuu, Storm's Edge: a Samurai or Warrior attacking alone untaps; in
/// the first combat phase only, there is an additional combat phase.
#[test]
fn raiyuu_untaps_the_lone_attacker_and_adds_a_combat_in_the_first_only() {
    let s = with_libraries(
        Scenario::new().battlefield(P0, &[RAIYUU_STORMS_EDGE, ELVISH_WARRIOR, BEAR_CUB]),
    )
    .build();
    let raiyuu = s.find_on_battlefield(P0, &RAIYUU_STORMS_EDGE).unwrap();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(raiyuu, Keyword::FirstStrike));
    let attack_declaration = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = attack(&attack_declaration(&s), P0, &[warrior], P1);
    assert!(s.object(warrior).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(warrior).unwrap().tapped, "untapped");
    // The additional combat phase: another declare attackers.
    let s = attack_declaration(&s);
    assert_eq!(s.turn.step, Step::DeclareAttackers);
    let s = attack(&s, P0, &[warrior], P1);
    let s = resolve_top(&s);
    assert!(!s.object(warrior).unwrap().tapped, "untaps in every combat");
    // No third combat: the turn moves on to the second main phase.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.turn.step, Step::PostcombatMain);
    // Another creature attacking alone, or two attackers, don't trigger it.
    let s = with_libraries(
        Scenario::new().battlefield(P0, &[RAIYUU_STORMS_EDGE, ELVISH_WARRIOR, BEAR_CUB]),
    )
    .build();
    let s2 = attack(&attack_declaration(&s), P0, &[bear], P1);
    assert!(s2.stack.is_empty());
    let raiyuu = s.find_on_battlefield(P0, &RAIYUU_STORMS_EDGE).unwrap();
    let s3 = attack(&attack_declaration(&s), P0, &[raiyuu, warrior], P1);
    assert!(s3.stack.is_empty());
}

// ----- Channel and cost reducers --------------------------------------------

/// Colossal Skyturtle: "Channel — {2}{G}, Discard this card: Return target
/// card from your graveyard to your hand."
#[test]
fn colossal_skyturtle_channel_returns_a_card_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSAL_SKYTURTLE])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[OPT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let turtle = s.find_in_hand(P0, &COLOSSAL_SKYTURTLE).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &OPT).unwrap();
    let index = ability_index(&s, turtle, "Return target card from your graveyard");
    let refused = activate(
        &s,
        P0,
        turtle,
        index,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "not a card in your graveyard");
    let s = activate(
        &s,
        P0,
        turtle,
        index,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &COLOSSAL_SKYTURTLE).is_some());
}

/// Colossal Skyturtle: "Channel — {1}{U}, Discard this card: Return target
/// creature to its owner's hand."
#[test]
fn colossal_skyturtle_channel_bounces_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSAL_SKYTURTLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let turtle = s.find_in_hand(P0, &COLOSSAL_SKYTURTLE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, turtle, "Return target creature");
    let s = activate(
        &s,
        P0,
        turtle,
        index,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &COLOSSAL_SKYTURTLE).is_some());
}

/// Enthusiastic Mechanaut: "Artifact spells you cast cost {1} less to
/// cast." Only artifact spells, only yours.
#[test]
fn enthusiastic_mechanaut_makes_your_artifact_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTHUSIASTIC_MECHANAUT])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mechanaut = s.find_on_battlefield(P0, &ENTHUSIASTIC_MECHANAUT).unwrap();
    assert!(s.has_keyword(mechanaut, Keyword::Flying));
    // Mind Stone ({2}) for {1}.
    let cast_stone = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    assert!(cast_stone.find_on_battlefield(P0, &MIND_STONE).is_some());
    // A creature spell isn't cheaper.
    let s = Scenario::new()
        .battlefield(P0, &[ENTHUSIASTIC_MECHANAUT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // The opponent's artifact spells aren't.
    let s = Scenario::new()
        .battlefield(P0, &[ENTHUSIASTIC_MECHANAUT])
        .active_player(P1)
        .hand(P1, &[MIND_STONE])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    assert!(try_cast(&s, P1, &MIND_STONE, vec![], Payment::from_pool()).is_err());
}

/// Jukai Naturalist: "Enchantment spells you cast cost {1} less to cast."
#[test]
fn jukai_naturalist_makes_your_enchantment_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[JUKAI_NATURALIST])
        .hand(P0, &[REST_IN_PEACE, MIND_STONE])
        .mana(P0, ManaType::White, 1)
        .build();
    let naturalist = s.find_on_battlefield(P0, &JUKAI_NATURALIST).unwrap();
    assert!(s.has_keyword(naturalist, Keyword::Lifelink));
    // Rest in Peace ({1}{W}) for {W}.
    let s2 = resolve_top(&cast(&s, P0, &REST_IN_PEACE, vec![], Payment::from_pool()));
    assert!(s2.find_on_battlefield(P0, &REST_IN_PEACE).is_some());
    // An artifact spell isn't cheaper.
    assert!(try_cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()).is_err());
    // The opponent's enchantment spells aren't.
    let s = Scenario::new()
        .battlefield(P0, &[JUKAI_NATURALIST])
        .active_player(P1)
        .hand(P1, &[REST_IN_PEACE])
        .mana(P1, ManaType::White, 1)
        .build();
    assert!(try_cast(&s, P1, &REST_IN_PEACE, vec![], Payment::from_pool()).is_err());
}

// ----- Gloomshrieker, Naomi, Eiganjo Uprising -------------------------------

/// Gloomshrieker: "When this creature enters, return target permanent card
/// from your graveyard to your hand." (Menace; not an instant or an
/// opponent's card.)
#[test]
fn gloomshrieker_returns_a_permanent_card_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GLOOMSHRIEKER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &GLOOMSHRIEKER, vec![], Payment::from_pool()));
    let shrieker = s.find_on_battlefield(P0, &GLOOMSHRIEKER).unwrap();
    assert!(s.has_keyword(shrieker, Keyword::Menace));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for illegal in [shock, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an instant or an opponent's card isn't a legal target"
        );
    }
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Gloomshrieker: "If this creature would die, exile it instead."
#[test]
fn gloomshrieker_is_exiled_instead_of_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[GLOOMSHRIEKER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shrieker = s.find_on_battlefield(P0, &GLOOMSHRIEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(shrieker)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GLOOMSHRIEKER).is_none());
    assert!(s.find_in_graveyard(P0, &GLOOMSHRIEKER).is_none());
    exiled(&s, &GLOOMSHRIEKER);
}

/// Naomi, Pillar of Order: "Whenever Naomi enters or attacks, if you control
/// an artifact and an enchantment, create a 2/2 white Samurai creature token
/// with vigilance." On entering, with and without the pair.
#[test]
fn naomi_makes_a_samurai_on_entering_with_an_artifact_and_an_enchantment() {
    let board = |permanents: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[NAOMI_PILLAR_OF_ORDER])
            .battlefield(P0, permanents)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = board(&[SOL_RING, REST_IN_PEACE]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAOMI_PILLAR_OF_ORDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let tokens = named_on_battlefield(&s, P0, "Samurai Token");
    assert_eq!(tokens.len(), 1);
    assert!(s.has_keyword(tokens[0], Keyword::Vigilance));
    for missing in [&[SOL_RING][..], &[REST_IN_PEACE][..], &[][..]] {
        let s = board(missing);
        let s = resolve_top(&cast(
            &s,
            P0,
            &NAOMI_PILLAR_OF_ORDER,
            vec![],
            Payment::from_pool(),
        ));
        assert!(
            s.stack.is_empty(),
            "needs both an artifact and an enchantment"
        );
        assert!(named_on_battlefield(&s, P0, "Samurai Token").is_empty());
    }
}

/// Naomi, Pillar of Order: the same trigger on attacking.
#[test]
fn naomi_makes_a_samurai_when_attacking_with_an_artifact_and_an_enchantment() {
    let board = |permanents: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NAOMI_PILLAR_OF_ORDER])
            .battlefield(P0, permanents)
            .build()
    };
    let s = board(&[SOL_RING, REST_IN_PEACE]);
    let naomi = s.find_on_battlefield(P0, &NAOMI_PILLAR_OF_ORDER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[naomi], P1));
    assert_eq!(named_on_battlefield(&s, P0, "Samurai Token").len(), 1);
    let s = board(&[SOL_RING]);
    let naomi = s.find_on_battlefield(P0, &NAOMI_PILLAR_OF_ORDER).unwrap();
    let s = attack(&s, P0, &[naomi], P1);
    assert!(s.stack.is_empty());
}

/// Eiganjo Uprising: X Samurai for you that gain menace and haste until end
/// of turn, X minus one for each opponent (who gets neither).
#[test]
fn eiganjo_uprising_makes_x_samurai_for_you_and_x_minus_one_for_them() {
    let s = Scenario::new()
        .hand(P0, &[EIGANJO_UPRISING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EIGANJO_UPRISING,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let mine = named_on_battlefield(&s, P0, "Samurai Token");
    let theirs = named_on_battlefield(&s, P1, "Samurai Token");
    assert_eq!((mine.len(), theirs.len()), (3, 2));
    for t in &mine {
        assert!(s.has_keyword(*t, Keyword::Menace) && s.has_keyword(*t, Keyword::Haste));
        assert!(s.has_keyword(*t, Keyword::Vigilance));
    }
    for t in &theirs {
        assert!(!s.has_keyword(*t, Keyword::Menace) && !s.has_keyword(*t, Keyword::Haste));
        assert!(s.has_keyword(*t, Keyword::Vigilance));
        assert_eq!((s.power(*t), s.toughness(*t)), (Some(2), Some(2)));
    }
    // X = 0: no tokens, not even a negative number for them.
    let s = Scenario::new()
        .hand(P0, &[EIGANJO_UPRISING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EIGANJO_UPRISING,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(named_on_battlefield(&s, P0, "Samurai Token").is_empty());
    assert!(named_on_battlefield(&s, P1, "Samurai Token").is_empty());
}

// ----- Vehicles and artifacts -----------------------------------------------

/// Crews `vehicle` by tapping `with` (P0, main phase), resolved.
fn crew_with(s: &GameState, vehicle: ObjectId, with: ObjectId) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = activate(
        s,
        P0,
        vehicle,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![with])],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Prodigy's Prototype: "Whenever one or more Vehicles you control attack,
/// create a 1/1 colorless Pilot creature token ..." (any Vehicle of yours,
/// once for the group; not a plain creature attacking).
#[test]
fn prodigys_prototype_makes_a_pilot_when_vehicles_attack() {
    let s = with_libraries(Scenario::new().battlefield(
        P0,
        &[
            PRODIGYS_PROTOTYPE,
            AIR_RESPONSE_UNIT,
            BEAR_CUB,
            LLANOWAR_ELVES,
        ],
    ))
    .build();
    let prototype = s.find_on_battlefield(P0, &PRODIGYS_PROTOTYPE).unwrap();
    let unit = s.find_on_battlefield(P0, &AIR_RESPONSE_UNIT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    // Crew 2 by a power 2 creature.
    let crewed = crew_with(&s, prototype, cub);
    let crewed = crew_with(&crewed, unit, elves);
    let declare = advance_until(&crewed, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Both Vehicles attack: one trigger (the Prototype's).
    let both = attack(&declare, P0, &[prototype, unit], P1);
    assert_eq!(both.stack.len(), 1);
    let both = resolve_top(&both);
    let pilots = named_on_battlefield(&both, P0, "Pilot Token");
    assert_eq!(pilots.len(), 1);
    assert_eq!(
        (both.power(pilots[0]), both.toughness(pilots[0])),
        (Some(1), Some(1))
    );
    // Another Vehicle attacking alone triggers it too.
    let other = resolve_top(&attack(&declare, P0, &[unit], P1));
    assert_eq!(named_on_battlefield(&other, P0, "Pilot Token").len(), 1);
    // A plain creature attacking doesn't.
    let s =
        with_libraries(Scenario::new().battlefield(P0, &[PRODIGYS_PROTOTYPE, BEAR_CUB])).build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(attack(&s, P0, &[cub], P1).stack.is_empty());
}

/// Oni-Cult Anvil: "{T}, Sacrifice an artifact: This artifact deals 1 damage
/// to each opponent. You gain 1 life." Sacrificing your artifact on your
/// turn also makes a Construct.
#[test]
fn oni_cult_anvil_drains_and_makes_a_construct_for_the_sacrificed_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ONI_CULT_ANVIL, SOL_RING])
        .build();
    let anvil = s.find_on_battlefield(P0, &ONI_CULT_ANVIL).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, anvil, "Sacrifice an artifact");
    let s = activate(
        &s,
        P0,
        anvil,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(ring)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and the leaves trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let constructs = named_on_battlefield(&s, P0, "Construct Token");
    assert_eq!(constructs.len(), 1);
    assert!(s.is_creature(constructs[0]));
}

/// Oni-Cult Anvil: the Construct trigger is once each turn, only for your
/// artifacts, only during your turn.
#[test]
fn oni_cult_anvil_triggers_once_each_turn_for_your_artifacts_on_your_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ONI_CULT_ANVIL,
                SOL_RING,
                MIND_STONE,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[DISENCHANT, DISENCHANT])
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::tap(&plains[..2]),
    ));
    assert_eq!(s.stack.len(), 1, "the leaves trigger");
    let s = resolve_top(&s);
    assert_eq!(named_on_battlefield(&s, P0, "Construct Token").len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(stone)],
        Payment::tap(&plains[2..]),
    ));
    assert!(s.stack.is_empty(), "no second trigger");
    assert_eq!(
        named_on_battlefield(&s, P0, "Construct Token").len(),
        1,
        "only once each turn"
    );
    // An opponent's artifact leaving on your turn doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[ONI_CULT_ANVIL, PLAINS, PLAINS])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[DISENCHANT])
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::tap(&plains),
    ));
    assert!(named_on_battlefield(&s, P0, "Construct Token").is_empty());
    // Your artifact leaving during the opponent's turn doesn't count either
    // (and doesn't use up the once-each-turn).
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ONI_CULT_ANVIL, SOL_RING])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(named_on_battlefield(&s, P0, "Construct Token").is_empty());
}

/// Greasefang, Okiba Boss: at the beginning of combat on your turn, return
/// target Vehicle card from your graveyard to the battlefield; it gains haste
/// and returns to its owner's hand at the beginning of your next end step.
#[test]
fn greasefang_borrows_a_vehicle_for_the_turn() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[GREASEFANG_OKIBA_BOSS])
            .graveyard(P0, &[AIR_RESPONSE_UNIT, BEAR_CUB]),
    )
    .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let unit = s.find_in_graveyard(P0, &AIR_RESPONSE_UNIT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Vehicle card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(unit)]));
    let unit = s.find_on_battlefield(P0, &AIR_RESPONSE_UNIT).unwrap();
    assert!(s.has_keyword(unit, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &AIR_RESPONSE_UNIT).is_none());
    assert!(s.find_in_hand(P0, &AIR_RESPONSE_UNIT).is_some());
}

/// Greasefang, Okiba Boss: only on your own turn's combat, and only a
/// Vehicle card.
#[test]
fn greasefang_needs_a_vehicle_card_and_your_turn() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[GREASEFANG_OKIBA_BOSS])
            .graveyard(P0, &[BEAR_CUB]),
    )
    .build();
    // No legal target: the trigger is not put on the stack.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = with_libraries(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GREASEFANG_OKIBA_BOSS])
            .graveyard(P0, &[AIR_RESPONSE_UNIT]),
    )
    .build();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P0, &AIR_RESPONSE_UNIT).is_some());
}

/// Isshin, Two Heavens as One: a triggered ability of a permanent you
/// control that an attacking creature caused triggers an additional time;
/// other triggers (a creature entering) don't.
#[test]
fn isshin_doubles_attack_triggers_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ISSHIN_TWO_HEAVENS_AS_ONE, ASARI_CAPTAIN, ELVISH_WARRIOR],
        )
        .build();
    let warrior = s.find_on_battlefield(P0, &ELVISH_WARRIOR).unwrap();
    let base = s.power(warrior).unwrap();
    let s = attack(&s, P0, &[warrior], P1);
    assert_eq!(s.stack.len(), 2, "Asari Captain triggers twice");
    // Isshin, the Captain and the Warrior: +3/+0 each time.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(warrior), Some(base + 6));
    // Naomi entering isn't an attacking creature causing a trigger.
    let s = Scenario::new()
        .battlefield(P0, &[ISSHIN_TWO_HEAVENS_AS_ONE, SOL_RING, REST_IN_PEACE])
        .hand(P0, &[NAOMI_PILLAR_OF_ORDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAOMI_PILLAR_OF_ORDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(named_on_battlefield(&s, P0, "Samurai Token").len(), 1);
}

// ----- Counters -------------------------------------------------------------

fn indestructible() -> CounterKind {
    CounterKind::Named("indestructible".into())
}

/// Risona, Asari Commander: combat damage to a player puts an indestructible
/// counter on it, if it doesn't have one.
#[test]
fn risona_gets_one_indestructible_counter_from_combat_damage() {
    let s = with_libraries(Scenario::new().battlefield(P0, &[RISONA_ASARI_COMMANDER])).build();
    let risona = s.find_on_battlefield(P0, &RISONA_ASARI_COMMANDER).unwrap();
    assert!(s.has_keyword(risona, Keyword::Haste));
    assert!(!s.has_keyword(risona, Keyword::Indestructible));
    let s = hit_unblocked(&s, risona);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(risona).unwrap().counter(&indestructible()), 1);
    assert!(s.has_keyword(risona, Keyword::Indestructible));
    // Already has one: no trigger.
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[RISONA_ASARI_COMMANDER])
            .counters(P0, &RISONA_ASARI_COMMANDER, indestructible(), 1),
    )
    .build();
    let risona = s.find_on_battlefield(P0, &RISONA_ASARI_COMMANDER).unwrap();
    let s = hit_unblocked(&s, risona);
    assert!(
        s.stack.is_empty(),
        "it already has an indestructible counter"
    );
    assert_eq!(s.object(risona).unwrap().counter(&indestructible()), 1);
}

/// Risona, Asari Commander: "Whenever combat damage is dealt to you, remove
/// an indestructible counter from Risona." Not noncombat damage.
#[test]
fn risona_loses_the_counter_when_combat_damage_is_dealt_to_you() {
    let board = || {
        with_libraries(
            Scenario::new()
                .active_player(P1)
                .battlefield(P0, &[RISONA_ASARI_COMMANDER])
                .counters(P0, &RISONA_ASARI_COMMANDER, indestructible(), 1)
                .battlefield(P1, &[BEAR_CUB])
                .hand(P1, &[SHOCK])
                .mana(P1, ManaType::Red, 1),
        )
        .build()
    };
    let s = board();
    let risona = s.find_on_battlefield(P0, &RISONA_ASARI_COMMANDER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Noncombat damage to you: the counter stays.
    let burnt = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(burnt.stack.len(), 0);
    assert_eq!(burnt.object(risona).unwrap().counter(&indestructible()), 1);
    // Combat damage to you: it goes.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.object(risona).unwrap().counter(&indestructible()), 0);
    assert!(!s.has_keyword(risona, Keyword::Indestructible));
}

/// Invigorating Hot Spring: enters with four +1/+1 counters; modified
/// creatures you control have haste.
#[test]
fn invigorating_hot_spring_enters_with_counters_and_hastens_modified_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INVIGORATING_HOT_SPRING])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let modified = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVIGORATING_HOT_SPRING,
        vec![],
        Payment::from_pool(),
    ));
    let spring = s.find_on_battlefield(P0, &INVIGORATING_HOT_SPRING).unwrap();
    assert_eq!(
        s.object(spring)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert!(s.has_keyword(modified, Keyword::Haste));
    assert!(!s.has_keyword(plain, Keyword::Haste), "not modified");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        !s.has_keyword(giant, Keyword::Haste),
        "only creatures you control"
    );
}

/// Invigorating Hot Spring: "Remove a +1/+1 counter from this enchantment:
/// Put a +1/+1 counter on target creature you control. Activate only as a
/// sorcery and only once each turn."
#[test]
fn invigorating_hot_spring_moves_a_counter_once_each_turn_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[INVIGORATING_HOT_SPRING, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &INVIGORATING_HOT_SPRING, CounterKind::PlusOnePlusOne, 4)
        .build();
    let spring = s.find_on_battlefield(P0, &INVIGORATING_HOT_SPRING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, spring, "Remove a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            spring,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spring,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(spring)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.has_keyword(bears, Keyword::Haste), "now modified");
    assert!(
        activate(
            &s,
            P0,
            spring,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "once each turn"
    );
}

// ----- Hidetsugu Consumes All -----------------------------------------------

/// Hidetsugu Consumes All I: destroy each nonland permanent with mana value
/// 1 or less (the Saga itself has 3).
#[test]
fn hidetsugu_consumes_all_chapter_one_destroys_cheap_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING])
        .battlefield(P0, &[SOL_RING, BEAR_CUB, MOUNTAIN])
        .battlefield(P1, &[SOL_RING, MIND_STONE, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    for kept in [BEAR_CUB, MOUNTAIN] {
        assert!(s.find_on_battlefield(P0, &kept).is_some());
    }
    for kept in [MIND_STONE, FOREST] {
        assert!(s.find_on_battlefield(P1, &kept).is_some());
    }
    assert!(
        s.find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
            .is_some()
    );
}

/// A position at the draw step with the Saga at lore 1 (so the next lore
/// counter makes chapter II) or lore `lore + 1`.
fn saga_at_draw_step(
    saga: OracleId,
    extra_lore: u32,
    setup: impl Fn(Scenario) -> Scenario,
) -> GameState {
    let mut s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(&saga))
        .library(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 4);
    if extra_lore > 0 {
        s = s.counters(P0, &saga, CounterKind::lore(), extra_lore);
    }
    let s = setup(s).build();
    advance_until(&s, |s| {
        !s.stack.is_empty() || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Hidetsugu Consumes All II: exile all graveyards.
#[test]
fn hidetsugu_consumes_all_chapter_two_exiles_all_graveyards() {
    let s = saga_at_draw_step(HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING, 0, |s| {
        s.graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
            .graveyard(P1, &[OPT])
    });
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    exiled(&s, &SHOCK);
    exiled(&s, &OPT);
}

/// Hidetsugu Consumes All III: it returns as Vessel of the All-Consuming, a
/// 3/3 black and red Ogre Shaman enchantment creature with trample.
#[test]
fn hidetsugu_consumes_all_becomes_vessel_of_the_all_consuming() {
    let s = saga_at_draw_step(HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING, 1, |s| s);
    let s = resolve_top(&s);
    let vessel = s
        .find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
        .unwrap();
    assert_eq!(face_name(&s, vessel), "Vessel of the All-Consuming");
    assert!(s.is_creature(vessel));
    assert!(s.has_keyword(vessel, Keyword::Trample));
    assert_eq!((s.power(vessel), s.toughness(vessel)), (Some(3), Some(3)));
    let colors = s.characteristics(vessel).unwrap().colors;
    assert!(colors.contains(&Color::Black) && colors.contains(&Color::Red));
    assert_eq!(colors.len(), 2);
}

/// Vessel of the All-Consuming: whenever it deals damage it gets a +1/+1
/// counter.
#[test]
fn vessel_of_the_all_consuming_grows_when_it_deals_damage() {
    let s = with_libraries(
        Scenario::new()
            .battlefield_transformed(P0, &[HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING]),
    )
    .build();
    let vessel = s
        .find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
        .unwrap();
    let s = hit_unblocked(&s, vessel);
    assert_eq!(s.stack.len(), 1, "only the counter: under 10 damage");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(
        s.object(vessel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.player(P1).in_game());
}

/// Vessel of the All-Consuming: dealing 10 or more damage to a player in a
/// turn makes them lose the game; 9 isn't enough.
#[test]
fn vessel_of_the_all_consuming_makes_a_player_lose_at_ten_damage() {
    let hit_with = |counters: u32| {
        let s = with_libraries(
            Scenario::new()
                .battlefield_transformed(P0, &[HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING])
                .counters(
                    P0,
                    &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
                    CounterKind::PlusOnePlusOne,
                    counters,
                ),
        )
        .build();
        let vessel = s
            .find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
            .unwrap();
        let mut s = hit_unblocked(&s, vessel);
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
        s
    };
    let s = hit_with(7);
    assert!(!s.player(P1).in_game(), "10 damage this turn");
    let s = hit_with(6);
    assert!(s.player(P1).in_game(), "only 9");
    assert_eq!(s.player(P1).life, 11);
}

// ----- The Kami War -----------------------------------------------------------

/// The Kami War I: exile target nonland permanent an opponent controls.
#[test]
fn the_kami_war_chapter_one_exiles_an_opponents_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let land = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [mine, land] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a nonland permanent an opponent controls"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    exiled(&s, &GRIZZLY_BEARS);
}

/// The Kami War II: return up to one other target nonland permanent to its
/// owner's hand, then each opponent discards a card (also with no target).
#[test]
fn the_kami_war_chapter_two_bounces_and_makes_each_opponent_discard() {
    let setup = |s: Scenario| s.battlefield(P0, &[BEAR_CUB, MOUNTAIN]).hand(P1, &[SHOCK]);
    let s = saga_at_draw_step(THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST, 0, setup);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let saga = s
        .find_on_battlefield(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    for bad in [saga, land] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another nonland permanent"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some(), "discarded");
    // Up to one: no target, the discard still happens.
    let s = saga_at_draw_step(THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST, 0, setup);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// The Kami War III: it returns as O-Kagachi Made Manifest, a 6/6 Dragon
/// Spirit enchantment creature that is all colors, with flying and trample.
#[test]
fn the_kami_war_becomes_o_kagachi_made_manifest() {
    let s = saga_at_draw_step(THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST, 1, |s| s);
    let s = resolve_top(&s);
    let dragon = s
        .find_on_battlefield(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    assert_eq!(face_name(&s, dragon), "O-Kagachi Made Manifest");
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(6), Some(6)));
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Trample));
    assert_eq!(s.characteristics(dragon).unwrap().colors.len(), 5);
}

/// O-Kagachi Made Manifest: whenever it attacks, the defending player
/// chooses a nonland card in your graveyard; you return it to your hand and
/// O-Kagachi gets +X/+0, X being its mana value.
#[test]
fn o_kagachi_returns_the_card_the_defender_chooses_and_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS, MOUNTAIN])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let land = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    // The defending player chooses; a land isn't among the options.
    assert!(
        matches!(&s.pending, Some(d) if d.player() == P1),
        "the defending player chooses: {:?}",
        s.pending
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![land],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.power(dragon), Some(8), "+2/+0: Grizzly Bears' mana value");
    let _ = shock;
    // An empty graveyard: nothing to choose, no bonus.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    assert!(s.pending.is_none());
    assert_eq!(s.power(dragon), Some(6));
}

// ----- Planeswalkers --------------------------------------------------------

/// Kaito Shizuki: "At the beginning of your end step, if Kaito entered this
/// turn, he phases out." Not when he was already there.
#[test]
fn kaito_shizuki_phases_out_at_the_end_step_only_the_turn_he_entered() {
    let s = with_libraries(
        Scenario::new()
            .hand(P0, &[KAITO_SHIZUKI])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1),
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &KAITO_SHIZUKI, vec![], Payment::from_pool()));
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    assert!(s.object(kaito).unwrap().phased_out.is_none());
    let s = through_end_step(&s);
    assert!(s.object(kaito).unwrap().phased_out.is_some(), "phased out");
    // Already on the battlefield: he stays.
    let s = with_libraries(Scenario::new().battlefield(P0, &[KAITO_SHIZUKI])).build();
    let s = through_end_step(&s);
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    assert!(s.object(kaito).unwrap().phased_out.is_none());
}

/// Kaito Shizuki +1: draw a card, then discard a card unless you attacked
/// this turn.
#[test]
fn kaito_shizuki_plus_one_loots_unless_you_attacked() {
    let board = |attacked: bool| {
        Scenario::new()
            .battlefield(P0, &[KAITO_SHIZUKI])
            .hand(P0, &[BEAR_CUB])
            .unknown_library(P0, 3)
            .attacked_this_turn(attacked)
            .build()
    };
    let s = board(false);
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    let i = ability_index(&s, kaito, "Draw a card. Then discard");
    let s = resolve_top(&activate(&s, P0, kaito, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "drew, not yet discarded");
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(kaito).unwrap().counter(&CounterKind::Loyalty), 4);
    // Having attacked: no discard.
    let s = board(true);
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    let s = resolve_top(&activate(&s, P0, kaito, i, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Kaito Shizuki -2: a 1/1 blue Ninja that can't be blocked.
#[test]
fn kaito_shizuki_minus_two_makes_an_unblockable_ninja() {
    let s = Scenario::new().battlefield(P0, &[KAITO_SHIZUKI]).build();
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    let i = ability_index(&s, kaito, "Create a 1/1 blue Ninja");
    let s = resolve_top(&activate(&s, P0, kaito, i, vec![], Payment::default()).unwrap());
    let ninjas = named_on_battlefield(&s, P0, "Ninja Token");
    assert_eq!(ninjas.len(), 1);
    assert_eq!(
        (s.power(ninjas[0]), s.toughness(ninjas[0])),
        (Some(1), Some(1))
    );
    assert_eq!(s.object(kaito).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// Kaito Shizuki -7: the emblem searches for a blue or black creature card
/// whenever a creature you control deals combat damage to a player.
#[test]
fn kaito_shizuki_emblem_fetches_a_blue_or_black_creature_on_combat_damage() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[KAITO_SHIZUKI, BEAR_CUB])
            .counters(P0, &KAITO_SHIZUKI, CounterKind::Loyalty, 4)
            .library(P0, &[GRIZZLY_BEARS, WIND_DRAKE, GIANT_COCKROACH]),
    )
    .build();
    let kaito = s.find_on_battlefield(P0, &KAITO_SHIZUKI).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, kaito, "You get an emblem");
    let s = resolve_top(&activate(&s, P0, kaito, i, vec![], Payment::default()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &KAITO_SHIZUKI).is_none(),
        "no loyalty left"
    );
    let s = hit_unblocked(&s, cub);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a green creature isn't blue or black"
    );
    let drake = find_in_library(&s, P0, &WIND_DRAKE).unwrap();
    let s = choose(&s, P0, vec![drake]);
    assert!(s.find_on_battlefield(P0, &WIND_DRAKE).is_some());
}

/// Tamiyo, Compleated Sage +1: tap up to one target artifact or creature;
/// it doesn't untap during its controller's next untap step.
#[test]
fn tamiyo_compleated_sage_plus_one_taps_and_freezes() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[TAMIYO_COMPLEATED_SAGE])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST]),
    )
    .build();
    let tamiyo = s.find_on_battlefield(P0, &TAMIYO_COMPLEATED_SAGE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, tamiyo, "Tap up to one target");
    assert!(
        activate(
            &s,
            P0,
            tamiyo,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "an artifact or creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tamiyo,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(tamiyo).unwrap().counter(&CounterKind::Loyalty), 6);
    // Through the opponent's turn: still tapped; the one after, untapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(bears).unwrap().tapped, "untaps the next time");
    // Up to one: no target is fine.
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COMPLEATED_SAGE])
        .build();
    let tamiyo = s.find_on_battlefield(P0, &TAMIYO_COMPLEATED_SAGE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tamiyo,
            i,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(tamiyo).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Tamiyo, Compleated Sage -X: exile target nonland permanent card with
/// mana value X from your graveyard and create a token copy of it.
#[test]
fn tamiyo_compleated_sage_minus_x_copies_a_card_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COMPLEATED_SAGE])
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, SHOCK, MOUNTAIN])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let tamiyo = s.find_on_battlefield(P0, &TAMIYO_COMPLEATED_SAGE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, tamiyo, "Exile target nonland permanent card");
    let try_x = |target: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            tamiyo,
            i,
            vec![Target::Object(target)],
            Payment::default(),
            x,
        )
    };
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let land = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(try_x(elves, 2).is_err(), "mana value 1, not 2");
    assert!(try_x(shock, 1).is_err(), "not a permanent card");
    assert!(try_x(land, 0).is_err(), "a land");
    assert!(try_x(theirs, 2).is_err(), "not your graveyard");
    let s = resolve_top(&try_x(bears, 2).unwrap());
    assert_eq!(s.object(tamiyo).unwrap().counter(&CounterKind::Loyalty), 3);
    exiled(&s, &GRIZZLY_BEARS);
    let copies = named_on_battlefield(&s, P0, "Grizzly Bears");
    assert_eq!(copies.len(), 1);
    assert!(s.object(copies[0]).unwrap().card.is_token);
    assert_eq!(
        (s.power(copies[0]), s.toughness(copies[0])),
        (Some(2), Some(2))
    );
}

/// Tamiyo, Compleated Sage -7: Tamiyo's Notebook makes spells you cast cost
/// {2} less and draws a card for {T}.
#[test]
fn tamiyo_compleated_sage_ultimate_makes_tamiyos_notebook() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COMPLEATED_SAGE])
        .counters(P0, &TAMIYO_COMPLEATED_SAGE, CounterKind::Loyalty, 2)
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let tamiyo = s.find_on_battlefield(P0, &TAMIYO_COMPLEATED_SAGE).unwrap();
    let i = ability_index(&s, tamiyo, "Create Tamiyo's Notebook");
    let s = resolve_top(&activate(&s, P0, tamiyo, i, vec![], Payment::default()).unwrap());
    let notebook = named_on_battlefield(&s, P0, "Tamiyo's Notebook")[0];
    // "A legendary colorless Book artifact token".
    assert!(s.characteristics(notebook).unwrap().has_subtype("Book"));
    // Grizzly Bears ({1}{G}) for {G}.
    let cheaper = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(cheaper.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let d = ability_index(&s, notebook, "Draw a card");
    let hand = s.player(P0).hand.len();
    let drawn = resolve_top(&activate(&s, P0, notebook, d, vec![], Payment::default()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), hand + 1);
}

// ----- Kotose, Satsuki, Spirit-Sister's Call ----------------------------------

/// A position just after Kotose resolved and its enters trigger exiled the
/// three Shocks of P1 (graveyard, hand, library), with two blue mana and an
/// Unsummon for P0.
fn kotose_exiled_the_shocks() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[KOTOSE_THE_SILENT_SPIDER, UNSUMMON])
        .battlefield(P0, &[ISLAND, SWAMP, FOREST, FOREST, FOREST])
        .graveyard(P1, &[SHOCK, FOREST])
        .hand(P1, &[SHOCK])
        .library(P1, &[SHOCK, GRIZZLY_BEARS, OPT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let lands = s.permanents_controlled_by(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KOTOSE_THE_SILENT_SPIDER,
        vec![],
        Payment::tap(&lands),
    ));
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a basic land card"
    );
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shock)]));
    // The target is exiled, then any number of the same name from the
    // graveyard, hand and library.
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    let in_library = find_in_library(&s, P1, &SHOCK).unwrap();
    let in_hand = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![in_hand, in_library]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.player(P1).hand.is_empty());
    assert!(find_in_library(&s, P1, &SHOCK).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&SHOCK))
            .count(),
        3
    );
    s
}

/// Kotose, the Silent Spider: exiles every card with the target's name from
/// the opponent's graveyard, hand and library; then you may play one of them
/// Kotose: exiling the target is mandatory; only the search for others with
/// its name is "any number". Choosing none of them still exiles the target,
/// which may then be played.
#[test]
fn kotose_exiles_the_target_even_choosing_no_others() {
    let s = Scenario::new()
        .hand(P0, &[KOTOSE_THE_SILENT_SPIDER])
        .battlefield(P0, &[ISLAND, SWAMP, FOREST, FOREST, FOREST])
        .graveyard(P1, &[SHOCK])
        .hand(P1, &[SHOCK])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let lands = s.permanents_controlled_by(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KOTOSE_THE_SILENT_SPIDER,
        vec![],
        Payment::tap(&lands),
    ));
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shock)]));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(
        s.find_in_graveyard(P1, &SHOCK).is_none(),
        "the target is exiled"
    );
    assert!(s.find_in_hand(P1, &SHOCK).is_some(), "none other chosen");
    let exiled_shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(
            &s,
            P0,
            exiled_shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// (here with blue mana for {R}), and only one.
#[test]
fn kotose_exiles_the_name_and_lets_you_play_one_with_any_mana() {
    let s = kotose_exiled_the_shocks();
    let exiled_shock = exiled(&s, &SHOCK);
    let shocked = cast_from(
        &s,
        P0,
        exiled_shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let shocked = resolve_top(&shocked);
    assert_eq!(shocked.player(P1).life, 18);
    // Only one of the exiled cards.
    let other = shocked
        .exile
        .iter()
        .copied()
        .find(|id| shocked.object(*id).unwrap().card.oracle_id.as_ref() == Some(&SHOCK))
        .unwrap();
    assert!(
        cast_from(
            &shocked,
            P0,
            other,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .is_err(),
        "one of the exiled cards"
    );
}

/// Kotose: the permission lasts only as long as you control it.
#[test]
fn kotose_permission_ends_when_you_stop_controlling_it() {
    let s = kotose_exiled_the_shocks();
    let kotose = s
        .find_on_battlefield(P0, &KOTOSE_THE_SILENT_SPIDER)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(kotose)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &KOTOSE_THE_SILENT_SPIDER)
            .is_none()
    );
    let exiled_shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(
            &s,
            P0,
            exiled_shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

/// Satsuki, the Living Lore: "{T}: Put a lore counter on each Saga you
/// control. Activate only as a sorcery."
#[test]
fn satsuki_adds_lore_counters_to_your_sagas_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SATSUKI_THE_LIVING_LORE,
                HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
            ],
        )
        .battlefield(P1, &[THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST])
        .graveyard(P1, &[OPT])
        .build();
    let satsuki = s.find_on_battlefield(P0, &SATSUKI_THE_LIVING_LORE).unwrap();
    let mine = s
        .find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    let i = ability_index(&s, satsuki, "Put a lore counter");
    let s = activate(&s, P0, satsuki, i, vec![], Payment::default()).unwrap();
    // Chapter II triggers on the second lore counter (counters put by an
    // effect count): exile all graveyards.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(mine).unwrap().counter(&CounterKind::lore()), 2);
    assert_eq!(s.object(theirs).unwrap().counter(&CounterKind::lore()), 1);
    assert!(s.player(P1).graveyard.is_empty());
    // Not at instant speed.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SATSUKI_THE_LIVING_LORE])
        .build();
    let satsuki = s.find_on_battlefield(P0, &SATSUKI_THE_LIVING_LORE).unwrap();
    assert!(activate(&s, P0, satsuki, i, vec![], Payment::default()).is_err());
}

/// Satsuki dying with a creature and a Saga card around, ready for either
/// mode.
fn satsuki_dies() -> GameState {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SATSUKI_THE_LIVING_LORE,
                GLOOMSHRIEKER,
                BEAR_CUB,
                HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING,
            ],
        )
        .graveyard(P0, &[THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let satsuki = s.find_on_battlefield(P0, &SATSUKI_THE_LIVING_LORE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(satsuki)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

fn illegal_trigger_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Satsuki: the first mode returns a Saga or an enchantment creature you
/// control to its owner's hand.
#[test]
fn satsuki_death_returns_a_saga_or_enchantment_creature() {
    let s = satsuki_dies();
    let s = option(&s, P0, 0);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(illegal_trigger_target(&s, cub), "an ordinary creature");
    let shrieker = s.find_on_battlefield(P0, &GLOOMSHRIEKER).unwrap();
    let saga = s
        .find_on_battlefield(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
        .unwrap();
    let s2 = resolve_top(&choose_targets(&s, P0, vec![Target::Object(shrieker)]));
    assert!(s2.find_in_hand(P0, &GLOOMSHRIEKER).is_some());
    let s3 = resolve_top(&choose_targets(&s, P0, vec![Target::Object(saga)]));
    assert!(
        s3.find_in_hand(P0, &HIDETSUGU_CONSUMES_ALL_VESSEL_OF_THE_ALL_CONSUMING)
            .is_some()
    );
}

/// Satsuki: the second mode returns a Saga card from your graveyard.
#[test]
fn satsuki_death_returns_a_saga_card_from_your_graveyard() {
    let s = satsuki_dies();
    let s = option(&s, P0, 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(illegal_trigger_target(&s, bears), "a Saga card");
    let kami_war = s
        .find_in_graveyard(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
        .unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(kami_war)]));
    assert!(
        s.find_in_hand(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
            .is_some()
    );
}

/// Satsuki: "choose up to one" may choose neither.
#[test]
fn satsuki_death_may_choose_no_mode() {
    let s = satsuki_dies();
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected a mode choice");
    };
    let s = option(&s, P0, choose_none.expect("up to one"));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(
        s.find_in_graveyard(P0, &THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST)
            .is_some()
    );
}

/// Passes to P0's end step, stopping at the Spirit-Sister's Call target
/// choice.
fn spirit_sisters_call_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Spirit-Sister's Call: sacrificing a permanent that shares a card type with
/// the chosen card returns it, with "exile it instead" if it would leave.
#[test]
fn spirit_sisters_call_sacrifices_for_a_permanent_that_shares_a_type() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[SPIRIT_SISTERS_CALL, BEAR_CUB, MOUNTAIN])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
            .hand(P0, &[SHOCK]),
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s =
        spirit_sisters_call_trigger(&advance_until(&s, |s| s.turn.step == Step::PostcombatMain));
    let instant = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(illegal_trigger_target(&s, instant), "a permanent card");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { .. },
            ..
        })
    ));
    // The Mountain doesn't share a type with the Bears card.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mountain],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // "If this permanent would leave the battlefield, exile it instead."
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Spirit-Sister's Call: you may decline the sacrifice; with nothing sharing
/// a type, nothing happens.
#[test]
fn spirit_sisters_call_may_decline_and_needs_a_shared_type() {
    let board = || {
        with_libraries(
            Scenario::new()
                .battlefield(P0, &[SPIRIT_SISTERS_CALL, BEAR_CUB])
                .graveyard(P0, &[GRIZZLY_BEARS, FOREST]),
        )
        .build()
    };
    let s = spirit_sisters_call_trigger(&advance_until(&board(), |s| {
        s.turn.step == Step::PostcombatMain
    }));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // The Forest card shares no type with the Cub (nor the enchantment):
    // nothing to sacrifice, nothing returns.
    let s = spirit_sisters_call_trigger(&advance_until(&board(), |s| {
        s.turn.step == Step::PostcombatMain
    }));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SPIRIT_SISTERS_CALL).is_some());
}

// ===END===

/// Oni-Cult Anvil sacrificed to its own ability on your turn: its
/// leaves-the-battlefield ability looks back (rule 603.10a) and makes a
/// Construct.
#[test]
fn oni_cult_anvil_sacrificing_itself_makes_a_construct() {
    let s = Scenario::new().battlefield(P0, &[ONI_CULT_ANVIL]).build();
    let anvil = s.find_on_battlefield(P0, &ONI_CULT_ANVIL).unwrap();
    let i = ability_index(&s, anvil, "Sacrifice an artifact");
    let s = activate(
        &s,
        P0,
        anvil,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(anvil)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the ability and the leaves trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(named_on_battlefield(&s, P0, "Construct Token").len(), 1);
}
