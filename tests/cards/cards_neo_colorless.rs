//! Kamigawa: Neon Dynasty, colorless artifacts.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tapping(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    }
}

/// Crews `vehicle` by tapping `members`, and resolves the crew ability.
fn crew(
    s: &GameState,
    vehicle: ObjectId,
    members: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, vehicle, "Crew");
    activate(s, P0, vehicle, i, vec![], tapping(members)).map(|s| resolve_top(&s))
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

fn plus_one(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Automated Artificer ----------------------------------------------------

/// Automated Artificer: its {C} can be spent only on abilities and artifact
/// spells, not on a creature spell, and it pays a channel ability's cost.
#[test]
fn automated_artificer_mana_pays_only_abilities_and_artifact_spells() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AUTOMATED_ARTIFICER,
                FOREST,
                FOREST,
                BRONZE_CUDGELS,
                BEAR_CUB,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS, BORN_TO_DRIVE])
        .build();
    let art = s.find_on_battlefield(P0, &AUTOMATED_ARTIFICER).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    // A nonartifact spell: the {C} can't pay its generic cost.
    assert!(
        try_cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment::tap(&[art, forests[0]])
        )
        .is_err()
    );
    // Two Forests can.
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&forests)).is_ok(),
        "the Forests alone pay for the Bears"
    );
    // An artifact spell: fine.
    let s1 = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::tap(&[art])));
    assert!(s1.find_on_battlefield(P0, &SOL_RING).is_some());
    // An ability (Equip {1}).
    let cudgels = s.find_on_battlefield(P0, &BRONZE_CUDGELS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let equip = ability_index(&s, cudgels, "Equip");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            cudgels,
            equip,
            vec![Target::Object(cub)],
            Payment::tap(&[art]),
        )
        .unwrap(),
    );
    assert_eq!(s2.object(cudgels).unwrap().attached_to, Some(cub));
    // An ability of a card in hand (channel {2}{W}).
    let aura = s.find_in_hand(P0, &BORN_TO_DRIVE).unwrap();
    let channel = ability_index(&s, aura, "Channel");
    let s3 = resolve_top(
        &activate(
            &s,
            P0,
            aura,
            channel,
            vec![],
            Payment::tap(&[art, plains[0], plains[1]]),
        )
        .unwrap(),
    );
    assert!(s3.find_in_graveyard(P0, &BORN_TO_DRIVE).is_some());
}

// ----- Bronze Cudgels ---------------------------------------------------------

/// Bronze Cudgels: each resolution this turn gives the equipped creature
/// +X/+0 for the number of times the ability has resolved this turn: 1, then
/// 2 more.
#[test]
fn bronze_cudgels_grows_with_each_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &BRONZE_CUDGELS, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cudgels = s.find_on_battlefield(P0, &BRONZE_CUDGELS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let other = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, cudgels, "number of times");
    assert_eq!(s.power(cub), Some(2));
    let s = resolve_top(&activate(&s, P0, cudgels, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(3));
    let s = resolve_top(&activate(&s, P0, cudgels, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(5), "+1, then +2");
    assert_eq!(s.toughness(cub), Some(2));
    assert_eq!(s.power(other), Some(2), "only the equipped creature");
}

// ----- Brute Suit -------------------------------------------------------------

/// Brute Suit: a noncreature 4/3 Vehicle; crew 1 makes it a vigilant
/// artifact creature, and nothing tapped means no crew.
#[test]
fn brute_suit_crews_with_power_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTE_SUIT, BEAR_CUB])
        .build();
    let suit = s.find_on_battlefield(P0, &BRUTE_SUIT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(suit));
    assert!(crew(&s, suit, &[]).is_err(), "nothing tapped");
    let s = crew(&s, suit, &[cub]).unwrap();
    assert!(s.is_creature(suit));
    assert!(s.has_keyword(suit, Keyword::Vigilance));
    assert_eq!((s.power(suit), s.toughness(suit)), (Some(4), Some(3)));
}

// ----- Circuit Mender ---------------------------------------------------------

/// Circuit Mender: you gain 2 life as it enters.
#[test]
fn circuit_mender_gains_two_life_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CIRCUIT_MENDER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CIRCUIT_MENDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Circuit Mender: it draws a card when it leaves the battlefield.
#[test]
fn circuit_mender_draws_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRCUIT_MENDER])
        .library(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let mender = s.find_on_battlefield(P0, &CIRCUIT_MENDER).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(mender)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CIRCUIT_MENDER).is_some());
    assert!(s.player(P0).hand.is_empty(), "the trigger is on the stack");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Containment Construct --------------------------------------------------

fn construct_discards_a_bolt() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CONTAINMENT_CONSTRUCT])
        .permanent(P0, discarder())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    discard_for_life(&s, bolt)
}

/// Containment Construct: a discarded card may be exiled, and played this
/// turn.
#[test]
fn containment_construct_exiles_a_discarded_card_to_play_it() {
    let s = construct_discards_a_bolt();
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Containment Construct: "may" — declining leaves the card in the
/// graveyard.
#[test]
fn containment_construct_may_leave_the_card_in_the_graveyard() {
    let s = construct_discards_a_bolt();
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Ecologist's Terrarium --------------------------------------------------

fn terrarium_entering() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ECOLOGISTS_TERRARIUM])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &ECOLOGISTS_TERRARIUM,
        vec![],
        Payment::from_pool(),
    ))
}

/// Ecologist's Terrarium: it may fetch a basic land card into your hand.
#[test]
fn ecologists_terrarium_fetches_a_basic_land() {
    let s = terrarium_entering();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(),
        "basic lands only"
    );
}

/// Ecologist's Terrarium: the search is optional.
#[test]
fn ecologists_terrarium_search_is_optional() {
    let s = terrarium_entering();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty());
}

/// Ecologist's Terrarium: {2}, {T}, sacrifice it at sorcery speed: a +1/+1
/// counter on target creature.
#[test]
fn ecologists_terrarium_puts_a_counter_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[ECOLOGISTS_TERRARIUM, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let terrarium = s.find_on_battlefield(P0, &ECOLOGISTS_TERRARIUM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, terrarium, "Sacrifice this artifact");
    let ok = resolve_top(
        &activate(
            &s,
            P0,
            terrarium,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_one(&ok, cub), 1);
    assert!(ok.find_in_graveyard(P0, &ECOLOGISTS_TERRARIUM).is_some());
    let combat = Scenario::new()
        .battlefield(P0, &[ECOLOGISTS_TERRARIUM, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .step(Step::BeginningOfCombat)
        .build();
    let terrarium = combat
        .find_on_battlefield(P0, &ECOLOGISTS_TERRARIUM)
        .unwrap();
    let cub = combat.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &combat,
            P0,
            terrarium,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "sorcery speed only"
    );
}

// ----- High-Speed Hoverbike ---------------------------------------------------

/// High-Speed Hoverbike: flash, so it can be cast in combat; when it enters
/// it taps up to one target creature.
#[test]
fn high_speed_hoverbike_flashes_in_and_taps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[HIGH_SPEED_HOVERBIKE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .step(Step::BeginningOfCombat)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGH_SPEED_HOVERBIKE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
}

/// High-Speed Hoverbike: the tap target is optional, and the Vehicle crews
/// into a 2/2 flier.
#[test]
fn high_speed_hoverbike_crews_into_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_SPEED_HOVERBIKE, BEAR_CUB])
        .build();
    let bike = s.find_on_battlefield(P0, &HIGH_SPEED_HOVERBIKE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = crew(&s, bike, &[cub]).unwrap();
    assert!(s.is_creature(bike));
    assert!(s.has_keyword(bike, Keyword::Flying));
    assert_eq!((s.power(bike), s.toughness(bike)), (Some(2), Some(2)));
    let cast_without_target = Scenario::new()
        .hand(P0, &[HIGH_SPEED_HOVERBIKE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = cast_without_target
        .find_on_battlefield(P1, &GRIZZLY_BEARS)
        .unwrap();
    let s = resolve_top(&cast(
        &cast_without_target,
        P0,
        &HIGH_SPEED_HOVERBIKE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Iron Apprentice --------------------------------------------------------

/// Iron Apprentice: a 1/1 as it enters, and when it dies with counters they
/// go onto target creature you control.
#[test]
fn iron_apprentice_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[IRON_APPRENTICE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRON_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let apprentice = s.find_on_battlefield(P0, &IRON_APPRENTICE).unwrap();
    assert_eq!(plus_one(&s, apprentice), 1);
    assert_eq!(
        (s.power(apprentice), s.toughness(apprentice)),
        (Some(1), Some(1))
    );
    // Kill it with a Bolt and give the counter to the Bear Cub.
    let s = Scenario::new()
        .battlefield(P0, &[IRON_APPRENTICE, BEAR_CUB])
        .counters(P0, &IRON_APPRENTICE, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let apprentice = s.find_on_battlefield(P0, &IRON_APPRENTICE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(apprentice)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &IRON_APPRENTICE).is_some());
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(plus_one(&s, cub), 1);
    assert_eq!(s.power(cub), Some(3));
}

// ----- Mirror Box -------------------------------------------------------------

/// Mirror Box: the legend rule doesn't apply to your permanents, legendary
/// creatures get +1/+1, and each nontoken creature gets +1/+1 for each
/// other creature you control with its name; the opponent's don't.
#[test]
fn mirror_box_turns_off_the_legend_rule_and_pumps_copies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MIRROR_BOX,
                JAZAL_GOLDMANE,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .hand(P0, &[JAZAL_GOLDMANE])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    // Three Bears: each has two others with its name.
    assert_eq!(s.power(bears[0]), Some(4));
    assert_eq!(s.toughness(bears[0]), Some(4));
    let their_bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    assert_eq!(
        s.power(their_bears[0]),
        Some(2),
        "the opponent's don't count"
    );
    let jazal = s.find_on_battlefield(P0, &JAZAL_GOLDMANE).unwrap();
    assert_eq!(s.power(jazal), Some(5), "legendary: +1/+1");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAZAL_GOLDMANE,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.pending, None, "no legend rule choice");
    let jazals = s.find_all_on_battlefield(P0, &JAZAL_GOLDMANE);
    assert_eq!(jazals.len(), 2);
    // +1/+1 legendary, +1/+1 for the other Jazal.
    assert_eq!(s.power(jazals[0]), Some(6));
}

// ----- Network Terminal -------------------------------------------------------

/// Network Terminal: taps for one mana of any color.
#[test]
fn network_terminal_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[NETWORK_TERMINAL]).build();
    let terminal = s.find_on_battlefield(P0, &NETWORK_TERMINAL).unwrap();
    let s = activate_for_mana(&s, P0, terminal, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Network Terminal: {1}, {T}, tap another untapped artifact: loot.
#[test]
fn network_terminal_loots_by_tapping_another_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[NETWORK_TERMINAL, SOL_RING])
        .battlefield_tapped(P0, &[ORNITHOPTER])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let terminal = s.find_on_battlefield(P0, &NETWORK_TERMINAL).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, terminal, "Draw a card, then discard");
    assert!(
        activate(&s, P0, terminal, i, vec![], tapping(&[terminal])).is_err(),
        "another artifact"
    );
    assert!(
        activate(&s, P0, terminal, i, vec![], tapping(&[ornithopter])).is_err(),
        "untapped"
    );
    let s = activate(&s, P0, terminal, i, vec![], tapping(&[ring])).unwrap();
    assert!(s.object(ring).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Ninja's Kunai ----------------------------------------------------------

/// Ninja's Kunai: the equipped creature can pay {1}, {T} and sacrifice the
/// Kunai to deal 3 damage to any target.
#[test]
fn ninjas_kunai_is_sacrificed_for_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &NINJAS_KUNAI, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let granted = s
        .abilities_of(cub)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let kunai = s.find_on_battlefield(P0, &NINJAS_KUNAI).unwrap();
    let sacrificing_kunai = || Payment {
        additional: vec![AdditionalCost::Sacrifice(kunai)],
        ..Payment::from_pool()
    };
    let at_player = resolve_top(
        &activate(
            &s,
            P0,
            cub,
            granted,
            vec![Target::Player(P1)],
            sacrificing_kunai(),
        )
        .unwrap(),
    );
    assert_eq!(at_player.player(P1).life, 17);
    assert!(at_player.find_in_graveyard(P0, &NINJAS_KUNAI).is_some());
    assert!(at_player.object(cub).unwrap().tapped);
    let at_creature = resolve_top(
        &activate(
            &s,
            P0,
            cub,
            granted,
            vec![Target::Object(bears)],
            sacrificing_kunai(),
        )
        .unwrap(),
    );
    assert!(at_creature.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Ninja's Kunai: without the equipped creature's untapped state, nothing.
#[test]
fn ninjas_kunai_needs_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .attached(P0, &NINJAS_KUNAI, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let granted = s
        .abilities_of(cub)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            cub,
            granted,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Papercraft Decoy -------------------------------------------------------

fn decoy_bolted() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[PAPERCRAFT_DECOY])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let decoy = s.find_on_battlefield(P0, &PAPERCRAFT_DECOY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(decoy)],
        Payment::from_pool(),
    ));
    // The leaves-the-battlefield trigger asks whether to pay.
    resolve_top(&s)
}

/// Papercraft Decoy: when it leaves, pay {2} to draw.
#[test]
fn papercraft_decoy_draws_if_you_pay() {
    let s = decoy_bolted();
    assert!(s.find_in_graveyard(P0, &PAPERCRAFT_DECOY).is_some());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Papercraft Decoy: declining the payment draws nothing.
#[test]
fn papercraft_decoy_does_not_draw_if_you_decline() {
    let s = decoy_bolted();
    let s = pay(&s, P0, None);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Patchwork Automaton ----------------------------------------------------

/// Patchwork Automaton: a counter for each artifact spell you cast, none
/// for other spells.
#[test]
fn patchwork_automaton_grows_when_you_cast_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PATCHWORK_AUTOMATON])
        .hand(P0, &[SOL_RING, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let automaton = s.find_on_battlefield(P0, &PATCHWORK_AUTOMATON).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(plus_one(&s, automaton), 0, "not an artifact spell");
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    // The cast trigger resolves above the spell.
    assert_eq!(plus_one(&s, automaton), 1);
}

/// Patchwork Automaton: ward {2}.
#[test]
fn patchwork_automaton_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[PATCHWORK_AUTOMATON])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let automaton = s.find_on_battlefield(P0, &PATCHWORK_AUTOMATON).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(automaton)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    // Ward's trigger resolves: P1 can't pay {2}; the Bolt is countered.
    let s = pay(&s, P1, None);
    assert!(s.find_on_battlefield(P0, &PATCHWORK_AUTOMATON).is_some());
}

// ----- Reckoner Bankbuster ----------------------------------------------------

/// Reckoner Bankbuster: it enters with three charge counters.
#[test]
fn reckoner_bankbuster_enters_with_three_charge_counters() {
    let s = Scenario::new()
        .hand(P0, &[RECKONER_BANKBUSTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECKONER_BANKBUSTER,
        vec![],
        Payment::from_pool(),
    ));
    let bankbuster = s.find_on_battlefield(P0, &RECKONER_BANKBUSTER).unwrap();
    assert_eq!(s.object(bankbuster).unwrap().counter(&charge()), 3);
}

/// Reckoner Bankbuster: with counters left, it only draws; removing the last
/// one also creates a Treasure and a Pilot.
#[test]
fn reckoner_bankbuster_makes_treasure_and_pilot_on_the_last_counter() {
    let build = |n| {
        Scenario::new()
            .battlefield(P0, &[RECKONER_BANKBUSTER])
            .counters(P0, &RECKONER_BANKBUSTER, charge(), n)
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build(2);
    let bankbuster = s.find_on_battlefield(P0, &RECKONER_BANKBUSTER).unwrap();
    let i = ability_index(&s, bankbuster, "Remove a charge counter");
    let s = resolve_top(&activate(&s, P0, bankbuster, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.object(bankbuster).unwrap().counter(&charge()), 1);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
    let s = build(1);
    let bankbuster = s.find_on_battlefield(P0, &RECKONER_BANKBUSTER).unwrap();
    let s = resolve_top(&activate(&s, P0, bankbuster, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.object(bankbuster).unwrap().counter(&charge()), 0);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let pilot = s.find_on_battlefield_named(P0, "Pilot Token").unwrap();
    assert_eq!(s.power(pilot), Some(1));
    // The Pilot crews as though its power were 2 greater: 3 is enough.
    let crewed = crew(&s, bankbuster, &[pilot]).unwrap();
    assert!(crewed.is_creature(bankbuster));
}

/// Reckoner Bankbuster: Crew 3: power 2 isn't enough.
#[test]
fn reckoner_bankbuster_crews_with_power_three() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKONER_BANKBUSTER, BEAR_CUB])
        .build();
    let bankbuster = s.find_on_battlefield(P0, &RECKONER_BANKBUSTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        crew(&s, bankbuster, &[cub]).is_err(),
        "power 2 isn't enough"
    );
}

// ----- Reito Sentinel ---------------------------------------------------------

/// Reito Sentinel: defender; it mills target player three cards as it
/// enters.
#[test]
fn reito_sentinel_mills_three() {
    let s = Scenario::new()
        .hand(P0, &[REITO_SENTINEL])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &REITO_SENTINEL, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    let sentinel = s.find_on_battlefield(P0, &REITO_SENTINEL).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Defender));
}

/// Reito Sentinel: {3}: a card from any graveyard goes to the bottom of its
/// owner's library.
#[test]
fn reito_sentinel_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[REITO_SENTINEL])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sentinel = s.find_on_battlefield(P0, &REITO_SENTINEL).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, sentinel, "bottom of its owner");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sentinel,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(
        s.object(last).unwrap().card.oracle_id.as_ref(),
        Some(&LIGHTNING_BOLT)
    );
}

// ----- Runaway Trash-Bot ------------------------------------------------------

/// Runaway Trash-Bot: +1/+0 for each artifact and/or enchantment card in
/// your graveyard (an artifact creature card counts once; other cards and
/// the opponent's graveyard don't).
#[test]
fn runaway_trash_bot_counts_artifact_and_enchantment_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNAWAY_TRASH_BOT])
        .build();
    let bot = s.find_on_battlefield(P0, &RUNAWAY_TRASH_BOT).unwrap();
    assert_eq!((s.power(bot), s.toughness(bot)), (Some(0), Some(4)));
    assert!(s.has_keyword(bot, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[RUNAWAY_TRASH_BOT])
        .graveyard(P0, &[SOL_RING, ORNITHOPTER, BORN_TO_DRIVE, BEAR_CUB])
        .graveyard(P1, &[SOL_RING])
        .build();
    let bot = s.find_on_battlefield(P0, &RUNAWAY_TRASH_BOT).unwrap();
    assert_eq!((s.power(bot), s.toughness(bot)), (Some(3), Some(4)));
}

// ----- Searchlight Companion --------------------------------------------------

/// Searchlight Companion: a flier that makes a 1/1 Spirit as it enters.
#[test]
fn searchlight_companion_makes_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[SEARCHLIGHT_COMPANION])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEARCHLIGHT_COMPANION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let companion = s.find_on_battlefield(P0, &SEARCHLIGHT_COMPANION).unwrap();
    assert!(s.has_keyword(companion, Keyword::Flying));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
}

// ----- Shrine Steward ---------------------------------------------------------

fn steward_entering() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SHRINE_STEWARD])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                GO_SHINTAI_OF_SHARED_PURPOSE,
                HARMONIOUS_EMERGENCE,
            ],
        )
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHRINE_STEWARD, vec![], Payment::from_pool()));
    resolve_top(&s)
}

/// Shrine Steward: it may search for an Aura or a Shrine.
#[test]
fn shrine_steward_finds_an_aura_or_a_shrine() {
    let s = option(&steward_entering(), P0, 1);
    let shrine = find_in_library(&s, P0, &GO_SHINTAI_OF_SHARED_PURPOSE).unwrap();
    let s = choose(&s, P0, vec![shrine]);
    assert!(s.find_in_hand(P0, &GO_SHINTAI_OF_SHARED_PURPOSE).is_some());
    let s = option(&steward_entering(), P0, 1);
    let aura = find_in_library(&s, P0, &HARMONIOUS_EMERGENCE).unwrap();
    let s = choose(&s, P0, vec![aura]);
    assert!(s.find_in_hand(P0, &HARMONIOUS_EMERGENCE).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Shrine Steward: the search is optional.
#[test]
fn shrine_steward_search_is_optional() {
    let s = option(&steward_entering(), P0, 0);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Surgehacker Mech -------------------------------------------------------

/// Surgehacker Mech: as it enters, damage equal to twice the number of
/// Vehicles you control to target creature or planeswalker an opponent
/// controls (itself counts).
#[test]
fn surgehacker_mech_deals_twice_the_number_of_vehicles() {
    let s = Scenario::new()
        .hand(P0, &[SURGEHACKER_MECH])
        .battlefield(P0, &[BRUTE_SUIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURGEHACKER_MECH,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.object(s.find_on_battlefield(P0, &SURGEHACKER_MECH).unwrap())
            .unwrap()
            .damage,
        0
    );
}

/// Surgehacker Mech: with only itself, 2 damage — not enough for a 3-toughness
/// creature; it can't target your own creatures.
#[test]
fn surgehacker_mech_damage_is_twice_the_vehicle_count_and_targets_opponents() {
    let s = Scenario::new()
        .hand(P0, &[SURGEHACKER_MECH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BRONZE_CUDGELS, CIRCUIT_MENDER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mender = s.find_on_battlefield(P1, &CIRCUIT_MENDER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURGEHACKER_MECH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature or planeswalker only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mender)]));
    assert_eq!(s.object(mender).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P1, &CIRCUIT_MENDER).is_some());
}

// ----- Thundersteel Colossus --------------------------------------------------

/// Thundersteel Colossus: crew 2 makes it a 7/7 trample, haste creature.
#[test]
fn thundersteel_colossus_crews_with_power_two() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THUNDERSTEEL_COLOSSUS, BEAR_CUB, SEARCHLIGHT_COMPANION],
        )
        .build();
    let colossus = s.find_on_battlefield(P0, &THUNDERSTEEL_COLOSSUS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let companion = s.find_on_battlefield(P0, &SEARCHLIGHT_COMPANION).unwrap();
    assert!(
        crew(&s, colossus, &[companion]).is_err(),
        "power 1 isn't enough"
    );
    let s = crew(&s, colossus, &[cub]).unwrap();
    assert!(s.is_creature(colossus));
    assert!(s.has_keyword(colossus, Keyword::Trample) && s.has_keyword(colossus, Keyword::Haste));
    assert_eq!(
        (s.power(colossus), s.toughness(colossus)),
        (Some(7), Some(7))
    );
}

// ----- Towashi Guide-Bot ------------------------------------------------------

/// Towashi Guide-Bot: a +1/+1 counter on target creature you control as it
/// enters.
#[test]
fn towashi_guide_bot_puts_a_counter_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[TOWASHI_GUIDE_BOT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOWASHI_GUIDE_BOT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(plus_one(&s, cub), 1);
}

/// Towashi Guide-Bot: {4}, {T}: draw a card, costing {1} less for each
/// modified creature you control.
#[test]
fn towashi_guide_bot_draw_costs_less_for_modified_creatures() {
    let plain = Scenario::new()
        .battlefield(P0, &[TOWASHI_GUIDE_BOT, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bot = plain.find_on_battlefield(P0, &TOWASHI_GUIDE_BOT).unwrap();
    let i = ability_index(&plain, bot, "Draw a card");
    assert!(
        activate(&plain, P0, bot, i, vec![], Payment::from_pool()).is_err(),
        "{{4}} with no modified creature"
    );
    let modified = Scenario::new()
        .battlefield(P0, &[TOWASHI_GUIDE_BOT, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bot = modified
        .find_on_battlefield(P0, &TOWASHI_GUIDE_BOT)
        .unwrap();
    let s = resolve_top(&activate(&modified, P0, bot, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Walking Skyscraper -----------------------------------------------------

/// Walking Skyscraper: costs {1} less for each modified creature you
/// control.
#[test]
fn walking_skyscraper_costs_less_for_modified_creatures() {
    let plain = Scenario::new()
        .hand(P0, &[WALKING_SKYSCRAPER])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    assert!(
        try_cast(
            &plain,
            P0,
            &WALKING_SKYSCRAPER,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "{{8}} with no modified creature"
    );
    let modified = Scenario::new()
        .hand(P0, &[WALKING_SKYSCRAPER])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &modified,
        P0,
        &WALKING_SKYSCRAPER,
        vec![],
        Payment::from_pool(),
    ));
    let skyscraper = s.find_on_battlefield(P0, &WALKING_SKYSCRAPER).unwrap();
    assert!(s.has_keyword(skyscraper, Keyword::Trample));
    assert_eq!(
        (s.power(skyscraper), s.toughness(skyscraper)),
        (Some(8), Some(8))
    );
}

/// Walking Skyscraper: hexproof while untapped, so an opponent's Bolt can't
/// target it; tapped, it can.
#[test]
fn walking_skyscraper_has_hexproof_only_while_untapped() {
    let build = |tapped: bool| {
        let b = Scenario::new()
            .hand(P1, &[LIGHTNING_BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .active_player(P1);
        if tapped {
            b.battlefield_tapped(P0, &[WALKING_SKYSCRAPER]).build()
        } else {
            b.battlefield(P0, &[WALKING_SKYSCRAPER]).build()
        }
    };
    for tapped in [false, true] {
        let s = build(tapped);
        let skyscraper = s.find_on_battlefield(P0, &WALKING_SKYSCRAPER).unwrap();
        let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
        let r = try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(skyscraper)],
            Payment::tap(&[mountain]),
        );
        assert_eq!(r.is_ok(), tapped, "tapped: {tapped}");
    }
}

// ----- Dramatist's Puppet -----------------------------------------------------

/// Dramatist's Puppet: for each kind of counter on the target, put another
/// or remove one — chosen kind by kind.
#[test]
fn dramatists_puppet_puts_or_removes_a_counter_of_each_kind() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .hand(P0, &[DRAMATISTS_PUPPET])
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &HILL_GIANT, charge.clone(), 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATISTS_PUPPET,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    // The +1/+1 counter: remove it. The charge counters: put another.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let o = s.object(giant).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 0);
    assert_eq!(o.counter(&charge), 3);
    assert_eq!(s.power(giant), Some(3));
}

/// Dramatist's Puppet: a permanent with no counters gets nothing and no
/// choice is asked.
#[test]
fn dramatists_puppet_on_a_permanent_without_counters() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATISTS_PUPPET])
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATISTS_PUPPET,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.object(giant).unwrap().counters.is_empty());
}

// ----- Eater of Virtue ----------------------------------------------------------

/// Eater of Virtue: the equipped White Knight dies and is exiled with it;
/// the next creature it equips gets +2/+0, first strike and protection from
/// black (the exiled card's), but nothing the card doesn't have.
#[test]
fn eater_of_virtue_gives_the_exiled_cards_keywords_and_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_KNIGHT, BEAR_CUB])
        .attached(P0, &EATER_OF_VIRTUE, P0, &WHITE_KNIGHT)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let knight = s.find_on_battlefield(P0, &WHITE_KNIGHT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let eater = s.find_on_battlefield(P0, &EATER_OF_VIRTUE).unwrap();
    assert_eq!(s.power(knight), Some(4), "+2/+0");
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &WHITE_KNIGHT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "White Knight")
    );
    assert!(!s.has_keyword(cub, Keyword::FirstStrike));
    let equip = ability_index(&s, eater, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            eater,
            equip,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(eater).unwrap().attached_to, Some(cub));
    assert_eq!(s.power(cub), Some(4));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(!s.has_keyword(cub, Keyword::Flying));
    assert!(
        s.characteristics(cub)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::ProtectionFrom(_))),
        "protection from black"
    );
}

// ----- Mechtitan Core -----------------------------------------------------------

/// Mechtitan Core with three Ornithopters and Mobilizer Mech, {5} in the
/// pool, and P1 holding `removal` with mana for Unsummon or Murder.
fn mechtitan_core_position(removal: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[MECHTITAN_CORE, ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .battlefield(P0, &[MOBILIZER_MECH])
        .mana(P0, ManaType::Colorless, 5)
        .hand(P1, removal)
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build()
}

/// The four other artifact creatures and/or Vehicles P0 controls.
fn mechtitan_materials(s: &GameState) -> Vec<ObjectId> {
    let mut ids = s.find_all_on_battlefield(P0, &ORNITHOPTER);
    ids.push(s.find_on_battlefield(P0, &MOBILIZER_MECH).unwrap());
    ids
}

fn exiling(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

fn mechtitan(s: &GameState) -> ObjectId {
    s.battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Mechtitan")
        .expect("Mechtitan")
}

/// Mechtitan Core: exile it and exactly four others for a 10/10 Mechtitan
/// with flying, vigilance, trample, lifelink and haste.
#[test]
fn mechtitan_core_makes_mechtitan_from_exactly_four_others() {
    let s = mechtitan_core_position(&[]);
    let core = s.find_on_battlefield(P0, &MECHTITAN_CORE).unwrap();
    let materials = mechtitan_materials(&s);
    let ability = ability_index(&s, core, "Create Mechtitan");
    assert!(
        activate(&s, P0, core, ability, vec![], exiling(&materials[..3])).is_err(),
        "three aren't enough"
    );
    let s = resolve_top(&activate(&s, P0, core, ability, vec![], exiling(&materials)).unwrap());
    assert!(s.find_on_battlefield(P0, &MECHTITAN_CORE).is_none());
    assert_eq!(s.exile.len(), 5);
    let titan = mechtitan(&s);
    assert_eq!((s.power(titan), s.toughness(titan)), (Some(10), Some(10)));
    for k in [
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Lifelink,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(titan, k));
    }
}

/// Mechtitan Core: when Mechtitan leaves the battlefield — returned to its
/// owner's hand or destroyed — the four exiled cards return tapped; the
/// Core stays in exile.
#[test]
fn mechtitan_core_returns_the_cards_when_mechtitan_leaves() {
    for removal in [UNSUMMON, MURDER] {
        let s = mechtitan_core_position(std::slice::from_ref(&removal));
        let core = s.find_on_battlefield(P0, &MECHTITAN_CORE).unwrap();
        let materials = mechtitan_materials(&s);
        let ability = ability_index(&s, core, "Create Mechtitan");
        let s = resolve_top(&activate(&s, P0, core, ability, vec![], exiling(&materials)).unwrap());
        let titan = mechtitan(&s);
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &removal,
            vec![Target::Object(titan)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1, "the delayed trigger ({removal:?})");
        let s = resolve_top(&s);
        let thopters = s.find_all_on_battlefield(P0, &ORNITHOPTER);
        assert_eq!(thopters.len(), 3);
        let mech = s.find_on_battlefield(P0, &MOBILIZER_MECH).unwrap();
        assert!(
            thopters
                .iter()
                .chain([&mech])
                .all(|id| s.object(*id).unwrap().tapped)
        );
        assert!(s.find_on_battlefield(P0, &MECHTITAN_CORE).is_none());
        assert_eq!(s.exile.len(), 1, "the Core stays exiled");
    }
}

/// Ruling: "The Equipped creature gains any hexproof and protection abilities
/// of cards exiled with Eater of Virtue": hexproof from black, not hexproof.
#[test]
fn eater_of_virtue_gives_hexproof_from_a_quality() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_GRACE, BEAR_CUB])
        .attached(P0, &EATER_OF_VIRTUE, P0, &KNIGHT_OF_GRACE)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_GRACE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let eater = s.find_on_battlefield(P0, &EATER_OF_VIRTUE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let equip = ability_index(&s, eater, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            eater,
            equip,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert!(!s.has_keyword(cub, Keyword::Hexproof));
    assert!(
        s.abilities_of(cub)
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_)))
    );
}
