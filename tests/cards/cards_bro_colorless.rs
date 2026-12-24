//! The Brothers' War (BRO): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Activates the unearth ability (rule 702.84a) of `card` in P0's
/// graveyard, paying from the pool, and resolves it; returns the state and
/// the permanent it became.
fn unearth(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let i = ability_index(s, id, "Unearth");
    let s = resolve_top(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let permanent = s.find_on_battlefield(P0, card).unwrap();
    (s, permanent)
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn soldier_tokens(s: &GameState) -> usize {
    s.objects_matching(
        &ObjectFilter::creature().subtype("Soldier").token(true),
        P0,
        None,
    )
    .len()
}

/// Scrapwork Cohort: "When this creature enters, create a 1/1 colorless
/// Soldier artifact creature token." and "Unearth {2}{W}": it returns with
/// haste, makes a Soldier, and is exiled at the next end step; the token
/// stays.
#[test]
fn scrapwork_cohort_unearths_for_a_soldier() {
    let s = Scenario::new()
        .graveyard(P0, &[SCRAPWORK_COHORT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, cohort) = unearth(&s, &SCRAPWORK_COHORT);
    assert!(s.has_keyword(cohort, Keyword::Haste));
    let s = resolve_top(&s);
    assert_eq!(soldier_tokens(&s), 1);
    let token = s.objects_matching(&ObjectFilter::creature().token(true), P0, None)[0];
    let c = s.characteristics(token).unwrap();
    assert!(c.colors.is_empty() && c.types.contains(&CardType::Artifact));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));

    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &SCRAPWORK_COHORT).is_none());
    assert!(in_exile(&s, &SCRAPWORK_COHORT));
    assert_eq!(soldier_tokens(&s), 1);
}

/// Platoon Dispenser: "At the beginning of your end step, if you control two
/// or more other creatures, draw a card." "{3}{W}: Create a 1/1 colorless
/// Soldier artifact creature token." "Unearth {2}{W}{W}".
#[test]
fn platoon_dispenser_draws_with_two_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATOON_DISPENSER, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dispenser = s.find_on_battlefield(P0, &PLATOON_DISPENSER).unwrap();
    // One other creature: no draw.
    let one = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(one.stack.is_empty());
    // Make a Soldier: two other creatures.
    let i = ability_index(&s, dispenser, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, dispenser, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(soldier_tokens(&s), 1);
    let hand = s.player(P0).hand.len();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // Unearth {2}{W}{W}.
    let s = Scenario::new()
        .graveyard(P0, &[PLATOON_DISPENSER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, dispenser) = unearth(&s, &PLATOON_DISPENSER);
    assert!(s.has_keyword(dispenser, Keyword::Haste));
}

/// Tocasia's Onulet: "When this creature leaves the battlefield, you gain 2
/// life." Unearthed, it's exiled at the end step, and that triggers it.
#[test]
fn tocasias_onulet_gains_life_as_its_unearth_ends() {
    let s = Scenario::new()
        .graveyard(P0, &[TOCASIAS_ONULET])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (s, _) = unearth(&s, &TOCASIAS_ONULET);
    let s = through_end_step(&s);
    assert!(in_exile(&s, &TOCASIAS_ONULET));
    assert_eq!(s.player(P0).life, 22);
}

/// Yotian Frontliner: "Whenever this creature attacks, another target
/// creature you control gets +1/+1 until end of turn." Unearth {W}.
#[test]
fn yotian_frontliner_pumps_another_creature_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[YOTIAN_FRONTLINER])
        .mana(P0, ManaType::White, 1)
        .build();
    let (s, frontliner) = unearth(&s, &YOTIAN_FRONTLINER);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[frontliner], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Combat Courier: "{2}, Sacrifice this creature: Draw a card." Unearth {U}:
/// sacrificed while unearthed, it's exiled instead of going to the
/// graveyard.
#[test]
fn combat_courier_sacrificed_after_unearth_is_exiled() {
    let s = Scenario::new()
        .graveyard(P0, &[COMBAT_COURIER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, courier) = unearth(&s, &COMBAT_COURIER);
    let i = ability_index(&s, courier, "Draw a card");
    let s = resolve_top(&activate(&s, P0, courier, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(in_exile(&s, &COMBAT_COURIER));
    assert!(s.find_in_graveyard(P0, &COMBAT_COURIER).is_none());
}

/// Terisian Mindbreaker: "Whenever this creature attacks, defending player
/// mills half their library, rounded up."
#[test]
fn terisian_mindbreaker_mills_half_rounded_up() {
    let s = Scenario::new()
        .battlefield(P0, &[TERISIAN_MINDBREAKER])
        .library(P1, &[FOREST; 5])
        .build();
    let mindbreaker = s.find_on_battlefield(P0, &TERISIAN_MINDBREAKER).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[mindbreaker], P1));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Ashnod's Harvester: "Whenever this creature attacks, exile target card
/// from a graveyard." Unearth {1}{B}.
#[test]
fn ashnods_harvester_exiles_a_card_from_a_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[ASHNODS_HARVESTER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let (s, harvester) = unearth(&s, &ASHNODS_HARVESTER);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[harvester], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(in_exile(&s, &GRIZZLY_BEARS));
}

/// Scrapwork Rager: "When this creature enters, you draw a card and you
/// lose 1 life." Unearth {3}{B}.
#[test]
fn scrapwork_rager_draws_and_loses_life_as_it_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[SCRAPWORK_RAGER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (s, _) = unearth(&s, &SCRAPWORK_RAGER);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Heavyweight Demolisher: "At the beginning of your upkeep, tap this
/// creature unless you pay {3}."
#[test]
fn heavyweight_demolisher_taps_unless_you_pay_three() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HEAVYWEIGHT_DEMOLISHER, WASTES, WASTES, WASTES])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let demolisher = s.find_on_battlefield(P0, &HEAVYWEIGHT_DEMOLISHER).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.object(demolisher).unwrap().tapped);
    let wastes = s.find_all_on_battlefield(P0, &WASTES);
    let paid = pay(&s, P0, Some(Payment::tap(&wastes)));
    assert!(!paid.object(demolisher).unwrap().tapped);
}

/// Mishra's Juggernaut: "This creature attacks each combat if able."
/// Unearth {5}{R}: with haste it must attack the turn it returns.
#[test]
fn mishras_juggernaut_attacks_each_combat() {
    let s = Scenario::new()
        .graveyard(P0, &[MISHRAS_JUGGERNAUT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let (s, juggernaut) = unearth(&s, &MISHRAS_JUGGERNAUT);
    assert!(s.has_keyword(juggernaut, Keyword::Trample));
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "attacks each combat if able"
    );
}

/// Mishra's Research Desk: "{1}, {T}, Sacrifice this artifact: Exile the top
/// two cards of your library. Choose one of them. Until the end of your next
/// turn, you may play that card." Unearth {1}{R} (no haste needed).
#[test]
fn mishras_research_desk_exiles_two_and_lets_you_play_one() {
    let s = Scenario::new()
        .graveyard(P0, &[MISHRAS_RESEARCH_DESK])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, desk) = unearth(&s, &MISHRAS_RESEARCH_DESK);
    let i = ability_index(&s, desk, "Exile the top two");
    let s = resolve_top(&activate(&s, P0, desk, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::GrantPlay { max: 1, .. },
            ..
        })
    ));
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.play_permissions.len(), 1);
    // Sacrificed while unearthed: exiled instead.
    assert!(in_exile(&s, &MISHRAS_RESEARCH_DESK));
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Scrapwork Mutt: "When this creature enters, you may discard a card. If
/// you do, draw a card." Unearth {1}{R}.
#[test]
fn scrapwork_mutt_rummages_as_it_enters() {
    let s = Scenario::new()
        .graveyard(P0, &[SCRAPWORK_MUTT])
        .hand(P0, &[FOREST])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let (s, _) = unearth(&s, &SCRAPWORK_MUTT);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&s, P0, vec![forest]);
    assert!(looted.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Mask of the Jadecrafter: "{X}, {T}, Sacrifice this artifact: Create an
/// X/X colorless Golem artifact creature token. Activate only as a sorcery."
#[test]
fn mask_of_the_jadecrafter_makes_an_x_x_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[MASK_OF_THE_JADECRAFTER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mask = s.find_on_battlefield(P0, &MASK_OF_THE_JADECRAFTER).unwrap();
    let i = ability_index(&s, mask, "Golem");
    let s = resolve_top(&activate_x(&s, P0, mask, i, vec![], Payment::from_pool(), 3).unwrap());
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(3), Some(3)));
    let c = s.characteristics(golem).unwrap();
    assert!(c.colors.is_empty() && c.types.contains(&CardType::Artifact));
    assert!(s.find_in_graveyard(P0, &MASK_OF_THE_JADECRAFTER).is_some());

    // Unearth {2}{G}.
    let s = Scenario::new()
        .graveyard(P0, &[MASK_OF_THE_JADECRAFTER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, _) = unearth(&s, &MASK_OF_THE_JADECRAFTER);
    let s = through_end_step(&s);
    assert!(in_exile(&s, &MASK_OF_THE_JADECRAFTER));
}

/// Perennial Behemoth: "You may play lands from your graveyard." Unearth
/// {G}{G}.
#[test]
fn perennial_behemoth_plays_lands_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[PERENNIAL_BEHEMOTH, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let (s, _) = unearth(&s, &PERENNIAL_BEHEMOTH);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Simian Simulacrum: "When this creature enters, put two +1/+1 counters on
/// target creature you control." Unearth {2}{G}{G}.
#[test]
fn simian_simulacrum_puts_two_counters_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SIMIAN_SIMULACRUM])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, _) = unearth(&s, &SIMIAN_SIMULACRUM);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Cityscape Leveler: "When you cast this spell and whenever this creature
/// attacks, destroy up to one target nonland permanent. Its controller
/// creates a tapped Powerstone token." The cast part triggers from the stack
/// (113.6k).
#[test]
fn cityscape_leveler_destroys_as_its_cast_and_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[CITYSCAPE_LEVELER])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &CITYSCAPE_LEVELER, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2, "the cast trigger above the spell");
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
    let stones = s.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P1, None);
    assert_eq!(stones.len(), 1);
    assert_eq!(s.object(stones[0]).unwrap().controller, P1);
    assert!(s.object(stones[0]).unwrap().tapped);

    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CITYSCAPE_LEVELER).is_some());

    // It attacks.
    let s = Scenario::new()
        .battlefield(P0, &[CITYSCAPE_LEVELER])
        .battlefield(P1, &[SOL_RING])
        .build();
    let leveler = s.find_on_battlefield(P0, &CITYSCAPE_LEVELER).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = attack(&to_attackers(&s), P0, &[leveler], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.object(ring).is_none());
    assert_eq!(
        s.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P1, None)
            .len(),
        1
    );
}

/// Reconstructed Thopter: Flying; unearth {2}: back with haste.
#[test]
fn reconstructed_thopter_unearths_with_flying_and_haste() {
    let s = Scenario::new()
        .graveyard(P0, &[RECONSTRUCTED_THOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, thopter) = unearth(&s, &RECONSTRUCTED_THOPTER);
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(s.has_keyword(thopter, Keyword::Haste));
}

/// Terror Ballista: "Whenever this creature attacks, you may sacrifice
/// another creature. When you do, destroy target creature an opponent
/// controls."
#[test]
fn terror_ballista_sacrifices_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[TERROR_BALLISTA, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ballista = s.find_on_battlefield(P0, &TERROR_BALLISTA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[ballista], P1));
    // Declining sacrifices nothing.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(bears).is_some());
    assert!(declined.object(cub).is_some());
    // Sacrificing: the reflexive trigger destroys the target.
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).is_none());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.object(cub).is_none());
}

/// Artificer's Dragon: "{R}: Artifact creatures you control get +1/+0 until
/// end of turn."
#[test]
fn artificers_dragon_pumps_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARTIFICERS_DRAGON, RECONSTRUCTED_THOPTER, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let dragon = s.find_on_battlefield(P0, &ARTIFICERS_DRAGON).unwrap();
    let thopter = s.find_on_battlefield(P0, &RECONSTRUCTED_THOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dragon, "Artifact creatures");
    let s = resolve_top(&activate(&s, P0, dragon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(dragon), Some(5));
    assert_eq!(s.power(thopter), Some(3));
    assert_eq!(s.power(bears), Some(2));
}

/// Casts `card` from P0's hand prototyped (rule 719.3), paid from the pool.
fn cast_prototyped(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(s, GameAction::cast(P0, id).prototyped().build())
}

/// `card` cast from P0's hand prototyped and resolved (the pool holds its
/// prototype cost, plus `more`).
fn prototyped_on_battlefield(
    card: &OracleId,
    mana: &[(ManaType, u32)],
    more: impl FnOnce(Scenario) -> Scenario,
) -> GameState {
    let mut sc = Scenario::new().hand(P0, std::slice::from_ref(card));
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = more(sc).build();
    resolve_top(&cast_prototyped(&s, card))
}

/// P0's next precombat main phase (turn 3), when what P0 cast this turn
/// can tap. Both libraries need cards to draw.
fn next_turn_main(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3
            && s.turn.step == Step::PrecombatMain
            && s.priority == Some(P0)
            && s.stack.is_empty()
    })
}

/// Power, toughness, mana value and colors of `id`.
fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>, u32, Vec<Color>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness, c.mana_value(), c.colors.clone())
}

/// Autonomous Assembler: prototyped it's a 2/2 white for {1}{W} with
/// vigilance; "{1}, {T}: Put a +1/+1 counter on target Assembly-Worker you
/// control" (itself included).
#[test]
fn autonomous_assembler_prototyped_and_its_counter_ability() {
    let s = prototyped_on_battlefield(&AUTONOMOUS_ASSEMBLER, &[(ManaType::White, 2)], |sc| {
        sc.library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
    });
    let assembler = s.find_on_battlefield(P0, &AUTONOMOUS_ASSEMBLER).unwrap();
    assert_eq!(
        stats(&s, assembler),
        (Some(2), Some(2), 2, vec![Color::White])
    );
    assert!(s.has_keyword(assembler, Keyword::Vigilance));
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&next_turn_main(&s));
    let i = ability_index(&s, assembler, "Assembly-Worker");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assembler,
            i,
            vec![Target::Object(assembler)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        (s.power(assembler), s.toughness(assembler)),
        (Some(3), Some(3))
    );
    // Cast normally: a colorless 4/5 for {5}.
    let s = Scenario::new()
        .hand(P0, &[AUTONOMOUS_ASSEMBLER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AUTONOMOUS_ASSEMBLER,
        vec![],
        Payment::from_pool(),
    ));
    let assembler = s.find_on_battlefield(P0, &AUTONOMOUS_ASSEMBLER).unwrap();
    assert_eq!(stats(&s, assembler), (Some(4), Some(5), 5, vec![]));
}

/// Combat Thresher: prototyped a 1/1 white double striker for {2}{W};
/// "When this creature enters, draw a card."
#[test]
fn combat_thresher_prototyped_draws_a_card() {
    let s = prototyped_on_battlefield(&COMBAT_THRESHER, &[(ManaType::White, 3)], |sc| {
        sc.library(P0, &[FOREST])
    });
    let s = resolve_top(&s);
    let thresher = s.find_on_battlefield(P0, &COMBAT_THRESHER).unwrap();
    assert_eq!(
        stats(&s, thresher),
        (Some(1), Some(1), 3, vec![Color::White])
    );
    assert!(s.has_keyword(thresher, Keyword::DoubleStrike));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
}

/// Steel Seraph: prototyped a 3/3 white flier; at the beginning of combat
/// on its controller's turn, target creature they control gains their
/// choice of flying, vigilance or lifelink until end of turn.
#[test]
fn steel_seraph_grants_the_chosen_keyword_at_beginning_of_combat() {
    let s = prototyped_on_battlefield(&STEEL_SERAPH, &[(ManaType::White, 3)], |sc| {
        sc.battlefield(P0, &[BEAR_CUB])
    });
    let seraph = s.find_on_battlefield(P0, &STEEL_SERAPH).unwrap();
    assert_eq!(stats(&s, seraph), (Some(3), Some(3), 3, vec![Color::White]));
    assert!(s.has_keyword(seraph, Keyword::Flying));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = option(&s, P0, 2);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Arcane Proxy: prototyped (power 2), its enters trigger exiles an
/// instant or sorcery card with mana value 2 or less from its controller's
/// graveyard and lets them cast a copy free; a card with mana value 3 isn't
/// a legal target.
#[test]
fn arcane_proxy_prototyped_casts_a_copy_of_a_small_spell() {
    let s = prototyped_on_battlefield(&ARCANE_PROXY, &[(ManaType::Blue, 3)], |sc| {
        sc.graveyard(P0, &[LIGHTNING_BOLT, DIVINATION])
    });
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let big = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let proxy = s.find_on_battlefield(P0, &ARCANE_PROXY).unwrap();
    assert_eq!(stats(&s, proxy), (Some(2), Some(1), 3, vec![Color::Blue]));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(big)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value at most its power"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected to cast the copy, got {other:?}"),
    };
    let s = resolve_top(&cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 1, "the card stays exiled");
}

/// Depth Charge Colossus: prototyped a 6/6 blue; it doesn't untap during
/// its controller's untap step, and "{3}: Untap this creature."
#[test]
fn depth_charge_colossus_untaps_only_by_its_ability() {
    let s = prototyped_on_battlefield(&DEPTH_CHARGE_COLOSSUS, &[(ManaType::Blue, 6)], |sc| sc);
    let colossus = s.find_on_battlefield(P0, &DEPTH_CHARGE_COLOSSUS).unwrap();
    assert_eq!(
        stats(&s, colossus),
        (Some(6), Some(6), 6, vec![Color::Blue])
    );
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DEPTH_CHARGE_COLOSSUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let colossus = s.find_on_battlefield(P0, &DEPTH_CHARGE_COLOSSUS).unwrap();
    let i = ability_index(&s, colossus, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, colossus, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(colossus).unwrap().tapped);
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DEPTH_CHARGE_COLOSSUS])
        .active_player(P1)
        .build();
    let colossus = s.find_on_battlefield(P0, &DEPTH_CHARGE_COLOSSUS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(colossus).unwrap().tapped, "doesn't untap");
}

/// Hulking Metamorph: entering as a copy of an artifact or creature its
/// controller controls, it's an artifact creature with its own power and
/// toughness: 3/3 cast prototyped, 7/7 cast normally (rules 707.9b,
/// 719.3b).
#[test]
fn hulking_metamorph_copies_with_its_own_size() {
    for (prototyped, pt, mana) in [(true, 3, 4), (false, 7, 9)] {
        let s = Scenario::new()
            .hand(P0, &[HULKING_METAMORPH])
            .battlefield(P0, &[ORNITHOPTER])
            .mana(P0, ManaType::Blue, mana)
            .build();
        let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
        let card = s.find_in_hand(P0, &HULKING_METAMORPH).unwrap();
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, card).prototyped_if(prototyped).build(),
        ));
        let s = choose(&s, P0, vec![thopter]);
        let copy = s
            .battlefield
            .iter()
            .copied()
            .find(|id| *id != thopter)
            .unwrap();
        let c = s.characteristics(copy).unwrap();
        assert_eq!(c.name, "Ornithopter");
        assert!(c.has_type(CardType::Artifact) && c.is_creature());
        assert_eq!((c.power, c.toughness), (Some(pt), Some(pt)));
        assert!(s.has_keyword(copy, Keyword::Flying));
    }
}

/// Goring Warplow: prototyped a 1/1 black deathtouch creature for {1}{B}.
#[test]
fn goring_warplow_prototyped() {
    let s = prototyped_on_battlefield(&GORING_WARPLOW, &[(ManaType::Black, 2)], |sc| sc);
    let warplow = s.find_on_battlefield(P0, &GORING_WARPLOW).unwrap();
    assert_eq!(
        stats(&s, warplow),
        (Some(1), Some(1), 2, vec![Color::Black])
    );
    assert!(s.has_keyword(warplow, Keyword::Deathtouch));
}

/// Phyrexian Fleshgorger: "Ward—Pay life equal to this creature's power":
/// prototyped (3/3), an opponent targeting it pays 3 life.
#[test]
fn phyrexian_fleshgorger_ward_costs_its_power_in_life() {
    let s = prototyped_on_battlefield(&PHYREXIAN_FLESHGORGER, &[(ManaType::Black, 3)], |sc| {
        sc.hand(P1, &[LIGHTNING_BOLT]).mana(P1, ManaType::Red, 1)
    });
    let gorger = s.find_on_battlefield(P0, &PHYREXIAN_FLESHGORGER).unwrap();
    assert_eq!(stats(&s, gorger), (Some(3), Some(3), 3, vec![Color::Black]));
    assert!(s.has_keyword(gorger, Keyword::Menace) && s.has_keyword(gorger, Keyword::Lifelink));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(gorger)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&pay(&s, P1, Some(Payment::default())));
    assert_eq!(s.player(P1).life, 17, "paid 3 life");
    assert!(s.find_in_graveyard(P0, &PHYREXIAN_FLESHGORGER).is_some());
}

/// Blitz Automaton: prototyped a 3/2 red haste creature for {2}{R}, which
/// can attack the turn it enters.
#[test]
fn blitz_automaton_prototyped_attacks_at_once() {
    let s = prototyped_on_battlefield(&BLITZ_AUTOMATON, &[(ManaType::Red, 3)], |sc| sc);
    let automaton = s.find_on_battlefield(P0, &BLITZ_AUTOMATON).unwrap();
    assert_eq!(
        stats(&s, automaton),
        (Some(3), Some(2), 3, vec![Color::Red])
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[automaton], P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 17);
}

/// Fallaji Dragon Engine: prototyped a 1/3 red flier; "{2}: This creature
/// gets +1/+0 until end of turn."
#[test]
fn fallaji_dragon_engine_pumps_its_power() {
    let s = prototyped_on_battlefield(&FALLAJI_DRAGON_ENGINE, &[(ManaType::Red, 5)], |sc| sc);
    let engine = s.find_on_battlefield(P0, &FALLAJI_DRAGON_ENGINE).unwrap();
    assert_eq!(stats(&s, engine), (Some(1), Some(3), 3, vec![Color::Red]));
    assert!(s.has_keyword(engine, Keyword::Flying));
    let i = ability_index(&s, engine, "+1/+0");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(engine), s.toughness(engine)), (Some(2), Some(3)));
}

/// Skitterbeam Battalion: "When this creature enters, if you cast it,
/// create two tokens that are copies of it": prototyped, the copies are
/// 2/2 red too (rule 719.3d), with trample and haste.
#[test]
fn skitterbeam_battalion_copies_are_prototyped() {
    let s = prototyped_on_battlefield(&SKITTERBEAM_BATTALION, &[(ManaType::Red, 5)], |sc| sc);
    let s = resolve_top(&s);
    let all: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Skitterbeam Battalion")
        .collect();
    assert_eq!(all.len(), 3);
    for id in &all {
        assert_eq!(stats(&s, *id), (Some(2), Some(2), 5, vec![Color::Red]));
        assert!(s.has_keyword(*id, Keyword::Haste) && s.has_keyword(*id, Keyword::Trample));
    }
    assert_eq!(
        all.iter()
            .filter(|id| s.object(**id).unwrap().card.is_token)
            .count(),
        2
    );
    // Cast normally, the copies are 4/4.
    let s = Scenario::new()
        .hand(P0, &[SKITTERBEAM_BATTALION])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SKITTERBEAM_BATTALION,
        vec![],
        Payment::from_pool(),
    )));
    let tokens: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(stats(&s, tokens[0]), (Some(4), Some(4), 9, vec![]));
}

/// A Skitterbeam Battalion that enters without being cast (a token copy
/// Rite of Replication makes) makes no copies.
#[test]
fn skitterbeam_battalion_makes_no_copies_unless_cast() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_REPLICATION])
        .battlefield(P0, &[SKITTERBEAM_BATTALION])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let original = s.find_on_battlefield(P0, &SKITTERBEAM_BATTALION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(original)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger");
    let count = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Skitterbeam Battalion")
        .count();
    assert_eq!(count, 2);
}

/// Boulderbranch Golem: "When this creature enters, you gain life equal to
/// its power": 3 prototyped, 6 cast normally.
#[test]
fn boulderbranch_golem_gains_life_equal_to_its_power() {
    let s = prototyped_on_battlefield(&BOULDERBRANCH_GOLEM, &[(ManaType::Green, 4)], |sc| sc);
    let s = resolve_top(&s);
    let golem = s.find_on_battlefield(P0, &BOULDERBRANCH_GOLEM).unwrap();
    assert_eq!(stats(&s, golem), (Some(3), Some(3), 4, vec![Color::Green]));
    assert_eq!(s.player(P0).life, 23);
    let s = Scenario::new()
        .hand(P0, &[BOULDERBRANCH_GOLEM])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BOULDERBRANCH_GOLEM,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 26);
}

/// Cradle Clearcutter: "{T}: Add an amount of {G} equal to this creature's
/// power": one {G} prototyped (1/3).
#[test]
fn cradle_clearcutter_adds_green_equal_to_its_power() {
    let s = prototyped_on_battlefield(&CRADLE_CLEARCUTTER, &[(ManaType::Green, 3)], |sc| {
        sc.library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
    });
    let cutter = s.find_on_battlefield(P0, &CRADLE_CLEARCUTTER).unwrap();
    assert_eq!(stats(&s, cutter), (Some(1), Some(3), 3, vec![Color::Green]));
    let s = activate(
        &next_turn_main(&s),
        P0,
        cutter,
        0,
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = Scenario::new()
        .battlefield(P0, &[CRADLE_CLEARCUTTER])
        .build();
    let cutter = s.find_on_battlefield(P0, &CRADLE_CLEARCUTTER).unwrap();
    let s = activate(&s, P0, cutter, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Iron-Craw Crusher: "Whenever this creature attacks, target attacking
/// creature gets +X/+0 until end of turn, where X is this creature's
/// power": +2/+0 prototyped (2/5).
#[test]
fn iron_craw_crusher_pumps_an_attacker_by_its_power() {
    let s = prototyped_on_battlefield(&IRON_CRAW_CRUSHER, &[(ManaType::Green, 4)], |sc| {
        sc.battlefield(P0, &[BEAR_CUB])
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
    });
    let crusher = s.find_on_battlefield(P0, &IRON_CRAW_CRUSHER).unwrap();
    assert_eq!(
        stats(&s, crusher),
        (Some(2), Some(5), 4, vec![Color::Green])
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A turn later, so the Crusher can attack.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[crusher, bear], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

/// Rootwire Amalgam: prototyped a 2/3 green; "{3}{G}{G}, Sacrifice this
/// creature: Create an X/X colorless Golem artifact creature token, where
/// X is three times this creature's power. It gains haste until end of
/// turn."
#[test]
fn rootwire_amalgam_becomes_a_golem_three_times_its_power() {
    let s = prototyped_on_battlefield(&ROOTWIRE_AMALGAM, &[(ManaType::Green, 7)], |sc| sc);
    let amalgam = s.find_on_battlefield(P0, &ROOTWIRE_AMALGAM).unwrap();
    assert_eq!(
        stats(&s, amalgam),
        (Some(2), Some(3), 2, vec![Color::Green])
    );
    let i = ability_index(&s, amalgam, "Golem");
    let s = resolve_top(&activate(&s, P0, amalgam, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ROOTWIRE_AMALGAM).is_some());
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    let c = s.characteristics(golem).unwrap();
    assert_eq!((c.power, c.toughness), (Some(6), Some(6)));
    assert!(c.has_type(CardType::Artifact) && c.colors.is_empty());
    assert!(s.has_keyword(golem, Keyword::Haste));
}

/// Rust Goliath: prototyped a 3/5 green with reach and trample for
/// {3}{G}{G}.
#[test]
fn rust_goliath_prototyped() {
    let s = prototyped_on_battlefield(&RUST_GOLIATH, &[(ManaType::Green, 5)], |sc| sc);
    let goliath = s.find_on_battlefield(P0, &RUST_GOLIATH).unwrap();
    assert_eq!(
        stats(&s, goliath),
        (Some(3), Some(5), 5, vec![Color::Green])
    );
    assert!(s.has_keyword(goliath, Keyword::Reach) && s.has_keyword(goliath, Keyword::Trample));
}

/// Woodcaller Automaton: "When this creature enters, if you cast it,
/// untap target land you control. It becomes a Treefolk creature with
/// haste and base power and toughness equal to this creature's power and
/// toughness. It's still a land": a 3/3 land prototyped.
#[test]
fn woodcaller_automaton_animates_a_land() {
    let s = prototyped_on_battlefield(&WOODCALLER_AUTOMATON, &[(ManaType::Green, 4)], |sc| {
        sc.battlefield_tapped(P0, &[FOREST])
    });
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let automaton = s.find_on_battlefield(P0, &WOODCALLER_AUTOMATON).unwrap();
    assert_eq!(
        stats(&s, automaton),
        (Some(3), Some(3), 4, vec![Color::Green])
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(!s.object(forest).unwrap().tapped);
    let c = s.characteristics(forest).unwrap();
    assert!(c.is_creature() && c.is_land());
    assert!(c.subtypes.iter().any(|t| t == "Treefolk"));
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

// ----- The Mightstone and Weakstone ----------------------------------------

#[test]
fn the_mightstone_and_weakstone_draws_two_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[THE_MIGHTSTONE_AND_WEAKSTONE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &THE_MIGHTSTONE_AND_WEAKSTONE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn the_mightstone_and_weakstone_gives_a_creature_minus_five() {
    let s = Scenario::new()
        .hand(P0, &[THE_MIGHTSTONE_AND_WEAKSTONE])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = cast(
        &s,
        P0,
        &THE_MIGHTSTONE_AND_WEAKSTONE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(wurm)]);
    let s = resolve_top(&s);
    // Siege Wurm is 5/5.
    assert!(s.object(wurm).is_none());
}

/// The Mightstone and Weakstone on the battlefield, tapped for {C}{C},
/// with `hand` in hand and `mana` more in the pool.
fn stones_mana(hand: &[OracleId], mana: (ManaType, u32)) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MIGHTSTONE_AND_WEAKSTONE])
        .hand(P0, hand)
        .mana(P0, mana.0, mana.1)
        .build();
    let stones = s
        .find_on_battlefield(P0, &THE_MIGHTSTONE_AND_WEAKSTONE)
        .unwrap();
    activate_for_mana(&s, P0, stones, 1, Payment::default(), ManaType::Colorless).unwrap()
}

#[test]
fn the_mightstone_and_weakstone_mana_cant_pay_for_a_nonartifact_spell() {
    // Bear Cub's {1} could only be paid with the stones' {C}.
    let s = stones_mana(&[BEAR_CUB], (ManaType::Green, 1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

#[test]
fn the_mightstone_and_weakstone_mana_pays_for_an_artifact_spell() {
    let s = stones_mana(&[THE_MIGHTSTONE_AND_WEAKSTONE], (ManaType::Colorless, 3));
    let s = cast(
        &s,
        P0,
        &THE_MIGHTSTONE_AND_WEAKSTONE,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Phyrexian Dragon Engine ---------------------------------------------

#[test]
fn phyrexian_dragon_engine_unearthed_may_trade_its_controllers_hand_for_three_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[PHYREXIAN_DRAGON_ENGINE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let (s, engine) = unearth(&s, &PHYREXIAN_DRAGON_ENGINE);
    assert!(s.has_keyword(engine, Keyword::DoubleStrike));
    assert!(s.has_keyword(engine, Keyword::Haste));
    // Its enters-from-the-graveyard trigger: discard the Forest, draw three.
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn phyrexian_dragon_engine_cast_does_not_trigger() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_DRAGON_ENGINE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_DRAGON_ENGINE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &PHYREXIAN_DRAGON_ENGINE)
            .is_some()
    );
    assert!(s.stack.is_empty());
}

// ----- Artifacts, equipment and artifact creatures -----

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Positions of the abilities of `id` that satisfy `f`.
fn ability_positions(s: &GameState, id: ObjectId, f: impl Fn(&Ability) -> bool) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| f(a))
        .map(|(i, _)| i)
        .collect()
}

fn stats_of(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Veteran's Powerblade: "Equipped creature gets +2/+0." "Equip Soldier {W}"
/// works on Soldiers only; "Equip {2}" on any creature.
#[test]
fn veterans_powerblade_equips_soldiers_for_w_and_others_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERANS_POWERBLADE, SPECTRUM_SENTINEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let blade = s.find_on_battlefield(P0, &VETERANS_POWERBLADE).unwrap();
    let soldier = s.find_on_battlefield(P0, &SPECTRUM_SENTINEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let quality = ability_positions(&s, blade, |a| matches!(a, Ability::EquipQuality { .. }))[0];
    // {W}: only a Soldier.
    assert!(
        activate(
            &s,
            P0,
            blade,
            quality,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            quality,
            vec![Target::Object(soldier)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats_of(&t, soldier), (Some(3), Some(2)));

    // {2}: any creature.
    let s = Scenario::new()
        .battlefield(P0, &[VETERANS_POWERBLADE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let blade = s.find_on_battlefield(P0, &VETERANS_POWERBLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, blade, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats_of(&s, bears), (Some(4), Some(2)));
}

/// Dredging Claw: "Equipped creature gets +1/+0 and has menace." "Whenever a
/// creature enters from your graveyard, you may attach this Equipment to it."
#[test]
fn dredging_claw_attaches_to_a_creature_entering_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DREDGING_CLAW])
        .graveyard(P0, &[RAZORLASH_TRANSMOGRANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let claw = s.find_on_battlefield(P0, &DREDGING_CLAW).unwrap();
    let card = s.find_in_graveyard(P0, &RAZORLASH_TRANSMOGRANT).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let razorlash = s.find_on_battlefield(P0, &RAZORLASH_TRANSMOGRANT).unwrap();
    // The trigger: declining leaves the Claw unattached, accepting attaches.
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.object(claw).unwrap().attached_to, None);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(claw).unwrap().attached_to, Some(razorlash));
    // 3/1 + 1 counter + the Claw's +1/+0 and menace.
    assert_eq!(stats_of(&s, razorlash), (Some(5), Some(2)));
    assert!(s.has_keyword(razorlash, Keyword::Menace));

    // A creature entering from the hand doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[DREDGING_CLAW])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// Aeronaut's Wings: "Equipped creature gets +1/+0 and has flying."
#[test]
fn aeronauts_wings_give_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[AERONAUTS_WINGS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wings = s.find_on_battlefield(P0, &AERONAUTS_WINGS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let i = ability_index(&s, wings, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wings,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(stats_of(&s, bears), (Some(3), Some(2)));
}

/// Transmogrant's Crown: "Equipped creature gets +2/+0." "Whenever equipped
/// creature dies, draw a card." "Equip {2} or {B}".
#[test]
fn transmogrants_crown_draws_when_the_equipped_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSMOGRANTS_CROWN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let crown = s.find_on_battlefield(P0, &TRANSMOGRANTS_CROWN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equips = ability_positions(&s, crown, |a| matches!(a, Ability::Equip(_)));
    assert_eq!(equips.len(), 2);
    // The {B} equip.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crown,
            equips[1],
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats_of(&s, bears), (Some(4), Some(2)));

    // It dies: draw a card.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TRANSMOGRANTS_CROWN, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Thran Power Suit: "Equipped creature gets +1/+1 for each Aura and
/// Equipment attached to it and has ward {2}."
#[test]
fn thran_power_suit_counts_attachments_and_gives_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THRAN_POWER_SUIT, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats_of(&s, bears), (Some(3), Some(3)));
    // Another Equipment attached: +2/+2 in all, plus its own +1/+0.
    let two = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &THRAN_POWER_SUIT, P0, &GRIZZLY_BEARS)
        .attached(P0, &AERONAUTS_WINGS, P0, &GRIZZLY_BEARS)
        .build();
    let b = two.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats_of(&two, b), (Some(5), Some(4)));

    // Ward {2}: a Shock targeting it is countered unless its caster pays.
    let t = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    // The ward trigger asks P1 to pay {2}; declining counters the Shock.
    let t = pay(&t, P1, None);
    let t = resolve_top(&t);
    assert_eq!(t.object(bears).unwrap().damage, 0);
}

/// Spotter Thopter: "Prototype {3}{U} — 2/3. Flying. When this creature
/// enters, scry X, where X is its power." Cast prototyped it scries 2,
/// cast normally 4.
#[test]
fn spotter_thopter_scries_its_power() {
    let scried = |prototyped: bool| {
        let s = Scenario::new()
            .hand(P0, &[SPOTTER_THOPTER])
            .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS, MOUNTAIN])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 7)
            .build();
        let id = s.find_in_hand(P0, &SPOTTER_THOPTER).unwrap();
        let mut action = GameAction::cast(P0, id).payment(Payment::from_pool());
        if prototyped {
            action = action.prototyped();
        }
        let s = resolve_top(&resolve_top(&act(&s, action.build())));
        let thopter = s.find_on_battlefield(P0, &SPOTTER_THOPTER).unwrap();
        assert!(s.has_keyword(thopter, Keyword::Flying));
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { looked },
                ..
            }) => looked.len(),
            other => panic!("expected a scry, got {other:?}"),
        }
    };
    assert_eq!(scried(true), 2);
    assert_eq!(scried(false), 4);
}

/// Coastal Bulwark: "Defender" "This creature gets +2/+0 as long as you
/// control an Island." "{2}, {T}: Surveil 1."
#[test]
fn coastal_bulwark_gets_power_with_an_island_and_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[COASTAL_BULWARK])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wall = s.find_on_battlefield(P0, &COASTAL_BULWARK).unwrap();
    assert_eq!(stats_of(&s, wall), (Some(1), Some(3)));
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "Surveil");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let milled = choose(&s, P0, vec![top]);
    assert!(milled.find_in_graveyard(P0, &FOREST).is_some());
    let kept = keep_all(&s);
    assert!(kept.find_in_graveyard(P0, &FOREST).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[COASTAL_BULWARK, ISLAND])
        .build();
    let wall = s.find_on_battlefield(P0, &COASTAL_BULWARK).unwrap();
    assert_eq!(stats_of(&s, wall), (Some(3), Some(3)));
}

/// Surge Engine: "{U}: This creature loses defender and gains 'This
/// creature can't be blocked.'" "{2}{U}: ... becomes blue and has base power
/// and toughness 5/4. Activate only if this creature doesn't have defender."
/// "{4}{U}{U}: Draw three cards. Activate only if this creature is blue and
/// only once."
#[test]
fn surge_engine_loses_defender_grows_and_draws_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGE_ENGINE])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Colorless, 12)
        .build();
    let engine = s.find_on_battlefield(P0, &SURGE_ENGINE).unwrap();
    // Losing defender shifts the abilities' indexes: look them up each time.
    let lose = ability_index(&s, engine, "loses defender");
    let grow = ability_index(&s, engine, "becomes blue");
    let draw = ability_index(&s, engine, "Draw three");
    assert!(s.has_keyword(engine, Keyword::Defender));
    // The second needs it to have lost defender; the third needs it blue.
    assert!(activate(&s, P0, engine, grow, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, engine, draw, vec![], Payment::from_pool()).is_err());

    let s = resolve_top(&activate(&s, P0, engine, lose, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(engine, Keyword::Defender));
    assert!(s.abilities_of(engine).iter().any(|a| matches!(
        a,
        Ability::Static(StaticAbility::Restriction {
            restriction: Restriction::CantBeBlocked,
            ..
        })
    )));
    let (grow, draw) = (
        ability_index(&s, engine, "becomes blue"),
        ability_index(&s, engine, "Draw three"),
    );
    assert!(activate(&s, P0, engine, draw, vec![], Payment::from_pool()).is_err());

    let s = resolve_top(&activate(&s, P0, engine, grow, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats_of(&s, engine), (Some(5), Some(4)));
    assert_eq!(s.characteristics(engine).unwrap().colors, vec![Color::Blue]);
    let draw = ability_index(&s, engine, "Draw three");

    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, engine, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 3);
    assert!(activate(&s, P0, engine, draw, vec![], Payment::from_pool()).is_err());
}

/// Clay Revenant: "This creature enters tapped." "{2}{B}: Return this card
/// from your graveyard to your hand."
#[test]
fn clay_revenant_enters_tapped_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[CLAY_REVENANT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLAY_REVENANT, vec![], Payment::from_pool()));
    let revenant = s.find_on_battlefield(P0, &CLAY_REVENANT).unwrap();
    assert!(s.object(revenant).unwrap().tapped);

    let s = Scenario::new()
        .graveyard(P0, &[CLAY_REVENANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_graveyard(P0, &CLAY_REVENANT).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CLAY_REVENANT).is_some());
}

/// Razorlash Transmogrant: "This creature can't block." "{4}{B}{B}: Return
/// this card from your graveyard to the battlefield with a +1/+1 counter on
/// it. This ability costs {4} less to activate if an opponent controls four
/// or more nonbasic lands."
#[test]
fn razorlash_transmogrant_cant_block_and_returns_for_less_against_nonbasics() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[RAZORLASH_TRANSMOGRANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let razorlash = s.find_on_battlefield(P1, &RAZORLASH_TRANSMOGRANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: razorlash,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());

    // Full price: {4}{B}{B}, and it comes back with a +1/+1 counter.
    let s = Scenario::new()
        .graveyard(P0, &[RAZORLASH_TRANSMOGRANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.find_in_graveyard(P0, &RAZORLASH_TRANSMOGRANT).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let back = s.find_on_battlefield(P0, &RAZORLASH_TRANSMOGRANT).unwrap();
    assert_eq!(plus_counters(&s, back), 1);

    // Three nonbasic lands: full price still. Four: {B}{B} only.
    let three = Scenario::new()
        .graveyard(P0, &[RAZORLASH_TRANSMOGRANT])
        .battlefield(P1, &[BRUSHLAND, BRUSHLAND, BRUSHLAND, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = three
        .find_in_graveyard(P0, &RAZORLASH_TRANSMOGRANT)
        .unwrap();
    let i = ability_index(&three, card, "Return this card");
    assert!(activate(&three, P0, card, i, vec![], Payment::from_pool()).is_err());
    let four = Scenario::new()
        .graveyard(P0, &[RAZORLASH_TRANSMOGRANT])
        .battlefield(P1, &[BRUSHLAND, BRUSHLAND, BRUSHLAND, BRUSHLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = four.find_in_graveyard(P0, &RAZORLASH_TRANSMOGRANT).unwrap();
    let four = resolve_top(&activate(&four, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        four.find_on_battlefield(P0, &RAZORLASH_TRANSMOGRANT)
            .is_some()
    );
}

/// Transmogrant Altar: "{B}, {T}, Sacrifice a creature: Add {C}{C}{C}."
/// "{2}, {T}, Sacrifice a creature: Create a 3/3 colorless Zombie artifact
/// creature token. Activate only as a sorcery."
#[test]
fn transmogrant_altar_makes_mana_and_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSMOGRANT_ALTAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let altar = s.find_on_battlefield(P0, &TRANSMOGRANT_ALTAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mana_ability = ability_positions(
        &s,
        altar,
        |a| matches!(a, Ability::Activated(a) if a.mana_ability),
    )[0];
    let sacrifice = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    // The sacrifice is required.
    assert!(activate(&s, P0, altar, mana_ability, vec![], Payment::from_pool()).is_err());
    let t = activate(&s, P0, altar, mana_ability, vec![], sacrifice).unwrap();
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 3);

    let s = Scenario::new()
        .battlefield(P0, &[TRANSMOGRANT_ALTAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let altar = s.find_on_battlefield(P0, &TRANSMOGRANT_ALTAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, altar, "Zombie");
    let pay_bears = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, altar, i, vec![], pay_bears).unwrap());
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!(stats_of(&s, zombie), (Some(3), Some(3)));
    let c = s.characteristics(zombie).unwrap();
    assert!(c.colors.is_empty() && c.types.contains(&CardType::Artifact));
}

/// Haywire Mite: "When this creature dies, you gain 2 life." "{G}, Sacrifice
/// this creature: Exile target noncreature artifact or noncreature
/// enchantment."
#[test]
fn haywire_mite_exiles_noncreature_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[HAYWIRE_MITE])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, SPECTRUM_SENTINEL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mite = s.find_on_battlefield(P0, &HAYWIRE_MITE).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let sentinel = s.find_on_battlefield(P1, &SPECTRUM_SENTINEL).unwrap();
    let i = ability_index(&s, mite, "Exile target");
    // An artifact creature is no legal target.
    assert!(
        activate(
            &s,
            P0,
            mite,
            i,
            vec![Target::Object(sentinel)],
            Payment::from_pool()
        )
        .is_err()
    );
    for target in [ring, anthem] {
        // Its own dies trigger sits above the ability.
        let t = resolve_top(
            &activate(
                &s,
                P0,
                mite,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(t.player(P0).life, 22);
        let t = resolve_top(&t);
        assert!(!t.battlefield.contains(&target));
        assert!(t.find_in_graveyard(P0, &HAYWIRE_MITE).is_some());
    }

    // Dying gains 2 life.
    let s = Scenario::new()
        .battlefield(P0, &[HAYWIRE_MITE])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let mite = s.find_on_battlefield(P0, &HAYWIRE_MITE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(mite)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Argivian Avenger: "{1}: Until end of turn, this creature gets -1/-1 and
/// gains your choice of flying, vigilance, deathtouch, or haste."
#[test]
fn argivian_avenger_shrinks_and_gains_the_chosen_keyword() {
    let keywords = [
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Haste,
    ];
    for (choice, keyword) in keywords.into_iter().enumerate() {
        let s = Scenario::new()
            .battlefield(P0, &[ARGIVIAN_AVENGER])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let avenger = s.find_on_battlefield(P0, &ARGIVIAN_AVENGER).unwrap();
        let i = ability_index(&s, avenger, "-1/-1");
        let s = resolve_top(&activate(&s, P0, avenger, i, vec![], Payment::from_pool()).unwrap());
        let s = option(&s, P0, choice);
        assert_eq!(stats_of(&s, avenger), (Some(4), Some(4)));
        assert!(s.has_keyword(avenger, keyword), "{keyword:?}");
    }
}

/// Energy Refractor: "When this artifact enters, draw a card." "{2}: Add one
/// mana of any color."
#[test]
fn energy_refractor_draws_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[ENERGY_REFRACTOR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENERGY_REFRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[ENERGY_REFRACTOR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let refractor = s.find_on_battlefield(P0, &ENERGY_REFRACTOR).unwrap();
    let i = ability_positions(
        &s,
        refractor,
        |a| matches!(a, Ability::Activated(a) if a.mana_ability),
    )[0];
    let s = activate_for_mana(&s, P0, refractor, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Levitating Statue: "Flying" "Whenever you cast a noncreature spell, put a
/// +1/+1 counter on this artifact." "{2}: This artifact becomes a 1/1
/// Construct artifact creature until end of turn."
#[test]
fn levitating_statue_grows_on_noncreature_spells_and_animates() {
    let s = Scenario::new()
        .battlefield(P0, &[LEVITATING_STATUE])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let statue = s.find_on_battlefield(P0, &LEVITATING_STATUE).unwrap();
    // A creature spell: nothing.
    let t = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(t.stack.len(), 1);
    // A noncreature spell: the trigger sits above it.
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(t.stack.len(), 2);
    let t = resolve_top(&t);
    assert_eq!(plus_counters(&t, statue), 1);

    // Animated: a 1/1 creature, plus its counters.
    let i = ability_index(&t, statue, "Construct");
    let t = resolve_top(&activate(&t, P0, statue, i, vec![], Payment::from_pool()).unwrap());
    let c = t.characteristics(statue).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Construct"));
    assert_eq!(stats_of(&t, statue), (Some(2), Some(2)));
    assert!(t.has_keyword(statue, Keyword::Flying));
}

/// Bladecoil Serpent: "When this creature enters, for each {U}{U} spent to
/// cast it, draw a card." "... for each {B}{B} spent to cast it, each
/// opponent discards a card." "... for each {R}{R} spent to cast it, it gets
/// +1/+0 and gains trample and haste until end of turn."
#[test]
fn bladecoil_serpent_counts_each_pair_of_colored_mana() {
    let s = Scenario::new()
        .hand(P0, &[BLADECOIL_SERPENT])
        .hand(P1, &[FOREST])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let hand = s.player(P0).hand.len();
    let s = cast_x(&s, P0, &BLADECOIL_SERPENT, vec![], 0, Payment::from_pool());
    let mut s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let serpent = s.find_on_battlefield(P0, &BLADECOIL_SERPENT).unwrap();
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 1);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(stats_of(&s, serpent), (Some(6), Some(4)));
    assert!(s.has_keyword(serpent, Keyword::Trample));
    assert!(s.has_keyword(serpent, Keyword::Haste));

    // Colorless mana only: nothing happens.
    let s = Scenario::new()
        .hand(P0, &[BLADECOIL_SERPENT])
        .hand(P1, &[FOREST])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = cast_x(&s, P0, &BLADECOIL_SERPENT, vec![], 0, Payment::from_pool());
    let mut s = resolve_top(&s);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let serpent = s.find_on_battlefield(P0, &BLADECOIL_SERPENT).unwrap();
    assert_eq!(stats_of(&s, serpent), (Some(5), Some(4)));
    assert!(!s.has_keyword(serpent, Keyword::Haste));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Clay Champion: "This creature enters with three +1/+1 counters on it for
/// each {G}{G} spent to cast it." "When this creature enters, choose up to
/// two other target creatures you control. For each {W}{W} spent to cast
/// this creature, put a +1/+1 counter on each of them."
#[test]
fn clay_champion_counts_pairs_of_green_and_white_mana() {
    let s = Scenario::new()
        .hand(P0, &[CLAY_CHAMPION])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_x(&s, P0, &CLAY_CHAMPION, vec![], 0, Payment::from_pool());
    let s = resolve_top(&s);
    let champion = s.find_on_battlefield(P0, &CLAY_CHAMPION).unwrap();
    assert_eq!(plus_counters(&s, champion), 3);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, champion), 3, "it isn't a target");

    // No colored pairs: no counters at all.
    let s = Scenario::new()
        .hand(P0, &[CLAY_CHAMPION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_x(&s, P0, &CLAY_CHAMPION, vec![], 0, Payment::from_pool());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    }
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let champion = s.find_on_battlefield(P0, &CLAY_CHAMPION).unwrap();
    assert_eq!(plus_counters(&s, champion), 0);
    assert_eq!(plus_counters(&s, bears), 0);
    assert_eq!(stats_of(&s, champion), (Some(2), Some(2)));
}

/// Mine Worker: "{T}: You gain 1 life. If you control creatures named Power
/// Plant Worker and Tower Worker, you gain 3 life instead."
#[test]
fn mine_worker_gains_three_with_the_other_workers() {
    for (cards, gain) in [
        (vec![MINE_WORKER], 1),
        (vec![MINE_WORKER, POWER_PLANT_WORKER], 1),
        (vec![MINE_WORKER, POWER_PLANT_WORKER, TOWER_WORKER], 3),
    ] {
        let s = Scenario::new().battlefield(P0, &cards).build();
        let worker = s.find_on_battlefield(P0, &MINE_WORKER).unwrap();
        let i = ability_index(&s, worker, "You gain 1 life");
        let s = resolve_top(&activate(&s, P0, worker, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, 20 + gain);
    }
}

/// Power Plant Worker: "{3}: This creature gets +2/+2 until end of turn. If
/// you control creatures named Mine Worker and Tower Worker, put two +1/+1
/// counters on this creature instead. Activate only once each turn."
#[test]
fn power_plant_worker_pumps_or_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[POWER_PLANT_WORKER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let worker = s.find_on_battlefield(P0, &POWER_PLANT_WORKER).unwrap();
    let i = ability_index(&s, worker, "+2/+2");
    let s = resolve_top(&activate(&s, P0, worker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats_of(&s, worker), (Some(6), Some(6)));
    assert_eq!(plus_counters(&s, worker), 0);
    assert!(activate(&s, P0, worker, i, vec![], Payment::from_pool()).is_err());
    // It wears off.
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(stats_of(&s, worker), (Some(4), Some(4)));

    let s = Scenario::new()
        .battlefield(P0, &[POWER_PLANT_WORKER, MINE_WORKER, TOWER_WORKER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let worker = s.find_on_battlefield(P0, &POWER_PLANT_WORKER).unwrap();
    let i = ability_index(&s, worker, "+2/+2");
    let s = resolve_top(&activate(&s, P0, worker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, worker), 2);
    assert_eq!(stats_of(&s, worker), (Some(6), Some(6)));
}

/// Tower Worker: "{T}: Add {C}. If you control creatures named Mine Worker
/// and Power Plant Worker, add {C}{C}{C} instead."
#[test]
fn tower_worker_adds_three_with_the_other_workers() {
    for (cards, amount) in [
        (vec![TOWER_WORKER], 1),
        (vec![TOWER_WORKER, MINE_WORKER], 1),
        (vec![TOWER_WORKER, MINE_WORKER, POWER_PLANT_WORKER], 3),
    ] {
        let s = Scenario::new().battlefield(P0, &cards).build();
        let worker = s.find_on_battlefield(P0, &TOWER_WORKER).unwrap();
        let i = ability_positions(
            &s,
            worker,
            |a| matches!(a, Ability::Activated(a) if a.mana_ability),
        )[0];
        let s = activate(&s, P0, worker, i, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), amount);
        assert!(s.has_keyword(worker, Keyword::Reach));
    }
}

/// Supply Drop: "Flash" "When this artifact enters, target creature you
/// control gets +2/+2 until end of turn." "{4}, {T}, Sacrifice this
/// artifact: Draw a card."
#[test]
fn supply_drop_pumps_on_entering_and_draws_when_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[SUPPLY_DROP])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUPPLY_DROP, vec![], Payment::from_pool()));
    // Only your own creature is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(stats_of(&s, bears), (Some(4), Some(4)));

    let s = Scenario::new()
        .battlefield(P0, &[SUPPLY_DROP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let drop = s.find_on_battlefield(P0, &SUPPLY_DROP).unwrap();
    let i = ability_index(&s, drop, "Draw a card");
    let s = resolve_top(&activate(&s, P0, drop, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SUPPLY_DROP).is_some());
}

/// Swiftgear Drake: "Flying, haste" "When this creature enters, put up to one
/// target card from a graveyard on the bottom of its owner's library."
#[test]
fn swiftgear_drake_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[SWIFTGEAR_DRAKE])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIFTGEAR_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let drake = s.find_on_battlefield(P0, &SWIFTGEAR_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying) && s.has_keyword(drake, Keyword::Haste));
    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    let last = *t.player(P1).library.last().unwrap();
    assert_eq!(t.object(last).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
    // "Up to one": no target is fine.
    let t = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Symmetry Matrix: "Whenever a creature you control with power equal to its
/// toughness enters, you may pay {1}. If you do, draw a card."
#[test]
fn symmetry_matrix_draws_for_square_creatures_if_you_pay() {
    let setup = |card: OracleId| {
        Scenario::new()
            .battlefield(P0, &[SYMMETRY_MATRIX])
            .hand(P0, &[card])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    // Grizzly Bears: 2/2.
    let s = setup(GRIZZLY_BEARS);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert!(paid.find_in_hand(P0, &FOREST).is_some());
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());

    // Spectrum Sentinel: 1/2, no trigger.
    let s = setup(SPECTRUM_SENTINEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRUM_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Stone Retrieval Unit: "When this creature enters, create a tapped
/// Powerstone token."
#[test]
fn stone_retrieval_unit_makes_a_tapped_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[STONE_RETRIEVAL_UNIT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STONE_RETRIEVAL_UNIT,
        vec![],
        Payment::from_pool(),
    )));
    let stones = s.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P0, None);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

/// Su-Chi Cave Guard: "Vigilance" "Ward {4}" "When this creature dies, add
/// eight {C}. Until end of turn, you don't lose this mana as steps and
/// phases end."
#[test]
fn su_chi_cave_guard_has_ward_and_adds_eight_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SU_CHI_CAVE_GUARD])
        .hand(P1, &[HEROS_DOWNFALL])
        .active_player(P1)
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Colorless, 5)
        .build();
    let guard = s.find_on_battlefield(P0, &SU_CHI_CAVE_GUARD).unwrap();
    assert!(s.has_keyword(guard, Keyword::Vigilance));
    let cast_it = cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    );
    // Declined ward: the spell is countered.
    let t = resolve_top(&cast_it);
    let t = pay(&t, P1, None);
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &SU_CHI_CAVE_GUARD).is_some());
    // Paid ward: it's destroyed and its controller gets eight {C}.
    let t = resolve_top(&cast_it);
    let t = pay(&t, P1, Some(Payment::from_pool()));
    let t = resolve_top(&t);
    assert!(t.find_in_graveyard(P0, &SU_CHI_CAVE_GUARD).is_some());
    let t = resolve_top(&t);
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 8);
    // Persistent through the end of the turn.
    let t = advance_until(&t, |t| t.turn.step == Step::End);
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 8);
}

/// Thran Spider: "Reach" "When this creature enters, you and target opponent
/// each create a tapped Powerstone token." "{7}: Look at the top four cards
/// of your library. You may reveal an artifact card from among them and put
/// it into your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn thran_spider_gives_both_players_a_powerstone_and_digs_for_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[THRAN_SPIDER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &THRAN_SPIDER, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let stone = ObjectFilter::permanent()
        .subtype("Powerstone")
        .you_control();
    for p in [P0, P1] {
        let stones = s.objects_matching(&stone, p, None);
        assert_eq!(stones.len(), 1);
        assert_eq!(s.object(stones[0]).unwrap().controller, p);
        assert!(s.object(stones[0]).unwrap().tapped);
    }

    let s = Scenario::new()
        .battlefield(P0, &[THRAN_SPIDER])
        .library(P0, &[FOREST, SOL_RING, FOREST, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let spider = s.find_on_battlefield(P0, &THRAN_SPIDER).unwrap();
    let i = ability_index(&s, spider, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, spider, i, vec![], Payment::from_pool()).unwrap());
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let taken = choose(&s, P0, vec![ring]);
    assert!(taken.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(taken.player(P0).library.len(), 4);
    // The fifth card is now on top; the three Forests are on the bottom.
    let top = taken.player(P0).library[0];
    assert_eq!(
        taken.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS)
    );
    // Taking nothing puts all four on the bottom.
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_hand(P0, &SOL_RING).is_none());
    assert_eq!(none.player(P0).library.len(), 5);
    let top = none.player(P0).library[0];
    assert_eq!(
        none.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS)
    );
}

/// Spectrum Sentinel: "Protection from multicolored" "Whenever a nonbasic
/// land an opponent controls enters, you gain 1 life."
#[test]
fn spectrum_sentinel_resists_multicolored_and_gains_life_from_nonbasics() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTRUM_SENTINEL, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_HELIX])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let sentinel = s.find_on_battlefield(P0, &SPECTRUM_SENTINEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_HELIX,
            vec![Target::Object(sentinel)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_HELIX,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );

    // An opponent's nonbasic land: 1 life. A basic one, or your own: none.
    let lands = |p: PlayerId, land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[SPECTRUM_SENTINEL])
            .hand(p, &[land])
            .active_player(p)
            .build()
    };
    let s = lands(P1, BRUSHLAND);
    let s = resolve_top(&play_land(&s, P1, &BRUSHLAND));
    assert_eq!(s.player(P0).life, 21);
    let s = lands(P1, FOREST);
    let s = play_land(&s, P1, &FOREST);
    assert!(s.stack.is_empty());
    let s = lands(P0, BRUSHLAND);
    let s = play_land(&s, P0, &BRUSHLAND);
    assert!(s.stack.is_empty());
}

/// Steel Exemplar: "Trample" "This creature enters with two +1/+1 counters on
/// it unless two or more colors of mana were spent to cast it."
#[test]
fn steel_exemplar_gets_counters_unless_two_colors_were_spent() {
    let cast_with = |mana: &[(ManaType, u32)]| {
        let mut sc = Scenario::new().hand(P0, &[STEEL_EXEMPLAR]);
        for (m, n) in mana {
            sc = sc.mana(P0, *m, *n);
        }
        let s = sc.build();
        let s = resolve_top(&cast(&s, P0, &STEEL_EXEMPLAR, vec![], Payment::from_pool()));
        let id = s.find_on_battlefield(P0, &STEEL_EXEMPLAR).unwrap();
        (s, id)
    };
    let (s, id) = cast_with(&[(ManaType::Colorless, 5)]);
    assert_eq!(plus_counters(&s, id), 2);
    assert_eq!(stats_of(&s, id), (Some(6), Some(6)));
    let (s, id) = cast_with(&[(ManaType::Red, 5)]);
    assert_eq!(plus_counters(&s, id), 2);
    let (s, id) = cast_with(&[(ManaType::Red, 3), (ManaType::Colorless, 2)]);
    assert_eq!(plus_counters(&s, id), 2, "one color and colorless");
    let (s, id) = cast_with(&[(ManaType::Red, 3), (ManaType::Green, 2)]);
    assert_eq!(plus_counters(&s, id), 0);
    assert_eq!(stats_of(&s, id), (Some(4), Some(4)));
}

/// Slagstone Refinery: "Whenever this artifact or another nontoken artifact
/// you control is put into a graveyard from the battlefield or is put into
/// exile from the battlefield, create a tapped Powerstone token."
#[test]
fn slagstone_refinery_makes_a_powerstone_for_each_nontoken_artifact_of_yours() {
    let stones = |s: &GameState, p: PlayerId| {
        s.objects_matching(
            &ObjectFilter::permanent()
                .subtype("Powerstone")
                .you_control(),
            p,
            None,
        )
        .len()
    };
    let destroy = |s: &GameState, victim: ObjectId| {
        let s = cast(
            s,
            P1,
            &DISENCHANT,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        );
        resolve_top(&resolve_top(&s))
    };
    let s = Scenario::new()
        .battlefield(P0, &[SLAGSTONE_REFINERY, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .permanent(P0, cards::token(&cards::token_ids::POWERSTONE).unwrap())
        .hand(P1, &[DISENCHANT])
        .active_player(P1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let refinery = s.find_on_battlefield(P0, &SLAGSTONE_REFINERY).unwrap();
    let opp = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let token = s.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P0, None)[0];
    assert_eq!(stones(&s, P0), 1);
    // Another nontoken artifact of yours.
    let t = destroy(&s, ring);
    assert_eq!(stones(&t, P0), 2);
    assert!(
        t.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P0, None)
            .iter()
            .any(|id| t.object(*id).unwrap().tapped)
    );
    // Itself.
    let t = destroy(&s, refinery);
    assert_eq!(stones(&t, P0), 2);
    // A token: no. An opponent's artifact: no.
    let t = destroy(&s, token);
    assert_eq!(stones(&t, P0), 0);
    let t = destroy(&s, opp);
    assert_eq!(stones(&t, P0), 1);
    assert_eq!(stones(&t, P1), 0);
}

/// Slagstone Refinery, exile half: an artifact put into exile from the
/// battlefield also makes a Powerstone (Haywire Mite's ability exiles the
/// Ring; the sacrificed Mite is the other artifact).
#[test]
fn slagstone_refinery_counts_artifacts_put_into_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAGSTONE_REFINERY, SOL_RING, HAYWIRE_MITE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mite = s.find_on_battlefield(P0, &HAYWIRE_MITE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, mite, "Exile target");
    let mut s = activate(
        &s,
        P0,
        mite,
        i,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )
    .unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let stones = s.objects_matching(&ObjectFilter::permanent().subtype("Powerstone"), P0, None);
    assert_eq!(stones.len(), 2);
}

/// Liberator, Urza's Battlethopter: "Flash" "Flying" "You may cast colorless
/// spells and artifact spells as though they had flash." "Whenever you cast
/// a spell, if the amount of mana spent to cast that spell is greater than
/// Liberator's power, put a +1/+1 counter on Liberator."
#[test]
fn liberator_gives_flash_to_artifacts_and_grows_on_expensive_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LIBERATOR_URZAS_BATTLETHOPTER])
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let liberator = s
        .find_on_battlefield(P0, &LIBERATOR_URZAS_BATTLETHOPTER)
        .unwrap();
    assert!(s.has_keyword(liberator, Keyword::Flash));
    assert!(s.has_keyword(liberator, Keyword::Flying));
    // With a spell on the stack, only the artifact (or a colorless spell)
    // may be cast.
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(try_cast(&bolt, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let ring = try_cast(&bolt, P0, &SOL_RING, vec![], Payment::from_pool()).unwrap();
    assert!(
        ring.stack
            .iter()
            .any(|e| s_has_name(&ring, e.source_object(), "Sol Ring"))
    );
    // Without flash: a Lightning Bolt (one mana) isn't more than its power.
    assert_eq!(stats_of(&ring, liberator), (Some(1), Some(2)));
    assert_eq!(plus_counters(&ring, liberator), 0);

    // Grizzly Bears: two mana is more than power 1.
    let t = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(t.stack.len(), 2, "the trigger above the Bears");
    let t = resolve_top(&resolve_top(&t));
    assert_eq!(plus_counters(&t, liberator), 1);
    // Power is 2 now: a two-mana spell isn't more.
    let t = cast(&t, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(t.stack.len(), 1, "no trigger");
    let t = resolve_top(&t);
    assert_eq!(plus_counters(&t, liberator), 1);
}

fn s_has_name(s: &GameState, id: ObjectId, name: &str) -> bool {
    s.object(id).is_some_and(|o| o.card.name == name)
}

/// The Stasis Coffin: "{2}, {T}, Exile The Stasis Coffin: You gain protection
/// from everything until your next turn."
#[test]
fn the_stasis_coffin_gives_protection_from_everything_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_STASIS_COFFIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let coffin = s.find_on_battlefield(P0, &THE_STASIS_COFFIN).unwrap();
    let i = ability_index(&s, coffin, "protection from everything");
    let s = resolve_top(&activate(&s, P0, coffin, i, vec![], Payment::from_pool()).unwrap());
    assert!(in_exile(&s, &THE_STASIS_COFFIN));
    // The opponent's turn: a Lightning Bolt can't target the protected
    // player, but can target its own controller.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_ok()
    );
    // Back on your turn the protection is gone.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.player(P0).mana_pool.get(ManaType::Colorless) == 0);
}

/// The Stone Brain: "{2}, {T}, Exile The Stone Brain: Choose a card name.
/// Search target opponent's graveyard, hand, and library for up to four cards
/// with that name and exile them. That player shuffles, then draws a card for
/// each card exiled from their hand this way. Activate only as a sorcery."
#[test]
fn the_stone_brain_exiles_named_cards_and_refills_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_STONE_BRAIN])
        .hand(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let brain = s.find_on_battlefield(P0, &THE_STONE_BRAIN).unwrap();
    let i = ability_index(&s, brain, "Choose a card name");
    let s = activate(
        &s,
        P0,
        brain,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // Every Grizzly Bears in the three zones: 2 + 1 + 1 = 4.
    let s = name(&s, P0, "Grizzly Bears");
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 4);
    let s = choose(&s, P0, candidates);
    let exiled = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Grizzly Bears")
        .count();
    assert_eq!(exiled, 4);
    // Two came from the hand: two cards drawn (Forest, Forest) on top of
    // the Forest left there.
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.player(P1).graveyard.is_empty());
    assert!(in_exile(&s, &THE_STONE_BRAIN));
}

/// Urza's Sylex: "{2}{W}{W}, {T}, Exile Urza's Sylex: Each player chooses six
/// lands they control. Destroy all other permanents. Activate only as a
/// sorcery." "When Urza's Sylex is put into exile from the battlefield, you
/// may pay {2}. If you do, search your library for a planeswalker card,
/// reveal it, put it into your hand, then shuffle."
#[test]
fn urzas_sylex_keeps_six_lands_each_and_destroys_the_rest() {
    let seven = [FOREST; 7];
    let mut mine = vec![URZAS_SYLEX, GRIZZLY_BEARS];
    mine.extend(seven);
    let build = |extra: u32| {
        Scenario::new()
            .battlefield(P0, &mine)
            .battlefield(P1, &[FOREST, FOREST, FOREST, BEAR_CUB, SOL_RING])
            .library(P0, &[JACE_BELEREN, FOREST])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 2 + extra)
            .build()
    };
    let s = build(0);
    let sylex = s.find_on_battlefield(P0, &URZAS_SYLEX).unwrap();
    let i = ability_index(&s, sylex, "Each player chooses six lands");
    let s = activate(&s, P0, sylex, i, vec![], Payment::from_pool()).unwrap();
    // The exile trigger sits above the ability: decline to pay.
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_hand(P0, &JACE_BELEREN).is_none());
    let s = resolve_top(&s);
    let lands = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P0,
        None,
    );
    assert_eq!(lands.len(), 7);
    let keep: Vec<ObjectId> = lands[..6].to_vec();
    let mut s = choose(&s, P0, keep.clone());
    if matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })) {
        let theirs = s.objects_matching(
            &ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            P1,
            None,
        );
        s = choose(&s, P1, theirs);
    }
    // Six of mine and all three of theirs remain; everything else is gone.
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let mine_left = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P0,
        None,
    );
    assert_eq!(mine_left.len(), 6);
    assert!(keep.iter().all(|id| mine_left.contains(id)));
    let theirs_left = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P1,
        None,
    );
    assert_eq!(theirs_left.len(), 3);

    // Paying {2} for the exile trigger fetches a planeswalker.
    let s = build(2);
    let sylex = s.find_on_battlefield(P0, &URZAS_SYLEX).unwrap();
    let i = ability_index(&s, sylex, "Each player chooses six lands");
    let s = activate(&s, P0, sylex, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let jace = find_in_library(&s, P0, &JACE_BELEREN).unwrap();
    let s = choose(&s, P0, vec![jace]);
    assert!(s.find_in_hand(P0, &JACE_BELEREN).is_some());
}

/// Portal to Phyrexia: "When this artifact enters, each opponent sacrifices
/// three creatures of their choice." "At the beginning of your upkeep, put
/// target creature card from a graveyard onto the battlefield under your
/// control. It's a Phyrexian in addition to its other types."
#[test]
fn portal_to_phyrexia_forces_sacrifices_and_reanimates_phyrexians() {
    let s = Scenario::new()
        .hand(P0, &[PORTAL_TO_PHYREXIA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, BEAR_CUB, SPECTRUM_SENTINEL, HAYWIRE_MITE],
        )
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PORTAL_TO_PHYREXIA,
        vec![],
        Payment::from_pool(),
    )));
    let keep = s.find_on_battlefield(P1, &HAYWIRE_MITE).unwrap();
    // Three of four: the opponent picks which three to sacrifice.
    let victims: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P1 && *id != keep)
        .collect();
    let s = choose(&s, P1, victims);
    assert!(s.object(keep).is_some());
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().controller == P1)
            .count(),
        1
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "mine stay"
    );

    // Fewer than three: all of them.
    let s = Scenario::new()
        .hand(P0, &[PORTAL_TO_PHYREXIA])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PORTAL_TO_PHYREXIA,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        !s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().controller == P1)
    );

    // The upkeep trigger.
    let s = Scenario::new()
        .battlefield(P0, &[PORTAL_TO_PHYREXIA])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .active_player(P1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.characteristics(back).unwrap().has_subtype("Phyrexian"));
    assert!(s.characteristics(back).unwrap().has_subtype("Bear"));
}

/// Autonomous Assembler: "target Assembly-Worker you control" can be a
/// noncreature Assembly-Worker permanent (a changeling artifact).
#[test]
fn autonomous_assembler_can_target_a_noncreature_assembly_worker() {
    let s = Scenario::new()
        .battlefield(P0, &[AUTONOMOUS_ASSEMBLER, FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let assembler = s.find_on_battlefield(P0, &AUTONOMOUS_ASSEMBLER).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let i = ability_index(&s, assembler, "Assembly-Worker");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assembler,
            i,
            vec![Target::Object(core)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(core)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// An enchantment that gains its controller 1 life whenever a permanent of
/// this type enters.
fn watcher_for(subtype: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype(subtype)),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

#[test]
fn portal_to_phyrexia_brings_in_a_phyrexian() {
    // Rule 611.2e: "it's a Phyrexian" applies as it enters.
    let s = Scenario::new()
        .permanent(P0, watcher_for("Phyrexian"))
        .battlefield(P0, &[PORTAL_TO_PHYREXIA])
        .graveyard(P1, &[GRIZZLY_BEARS]);
    let mut s = at_upkeep_of(s, P0);
    if s.pending.is_some() {
        let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    }
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 21);
}
