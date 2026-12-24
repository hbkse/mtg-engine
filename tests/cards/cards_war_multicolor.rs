//! War of the Spark (WAR): multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn loyalty_index(s: &GameState, id: ObjectId, prefix: &str) -> usize {
    queries::abilities(s, id, None)
        .iter()
        .position(|a| a.text.as_deref().is_some_and(|t| t.starts_with(prefix)))
        .expect("the loyalty ability")
}

// ----- Teferi, Time Raveler --------------------------------------------------------------

/// Teferi, Time Raveler: the opponent can't cast an instant on P0's turn;
/// −3 bounces and draws.
#[test]
fn teferi_time_raveler_slows_opponents_and_bounces() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIME_RAVELER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[ISLAND])
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIME_RAVELER).unwrap();
    let passed = act(&s, GameAction::pass(P0));
    let bolt = passed.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &passed,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = loyalty_index(&s, teferi, "−3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Teferi, Time Raveler +1: sorceries as though they had flash until P0's
/// next turn.
#[test]
fn teferi_time_raveler_lets_you_cast_sorceries_at_instant_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIME_RAVELER])
        .hand(P0, &[LAVA_SPIKE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIME_RAVELER).unwrap();
    let index = loyalty_index(&s, teferi, "+1");
    let s = activate(&s, P0, teferi, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // A spell of P0's own on the stack: casting the sorcery now needs the
    // flash permission.
    let spike = s.find_in_hand(P0, &LAVA_SPIKE).unwrap();
    let with_stack = Scenario::new()
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-filler"), "Test Filler", "{0}")
                .spell(vec![], Effect::gain_life(1)),
        )
        .add_to(&s);
    let filler = with_stack.find_in_hand_named(P0, "Test Filler").unwrap();
    let with_stack = cast_from(&with_stack, P0, filler, vec![], Payment::from_pool()).unwrap();
    assert!(
        cast_from(
            &with_stack,
            P0,
            spike,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok(),
        "a sorcery with a spell on the stack"
    );
}

// ----- Tamiyo, Collector of Tales --------------------------------------------------------

/// Tamiyo, Collector of Tales +1: the named cards among the top four go to
/// hand, the rest to the graveyard.
#[test]
fn tamiyo_collector_of_tales_digs_for_the_named_card() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COLLECTOR_OF_TALES])
        .library(P0, &[LIGHTNING_BOLT, FOREST, LIGHTNING_BOLT, ISLAND, SWAMP])
        .build();
    let tamiyo = s
        .find_on_battlefield(P0, &TAMIYO_COLLECTOR_OF_TALES)
        .unwrap();
    let index = loyalty_index(&s, tamiyo, "+1");
    let s = resolve_top(&activate(&s, P0, tamiyo, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Forest".into(),
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "201.4a: a nonland card name"
    );
    let s = name(&s, P0, "Lightning Bolt");
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Tamiyo, Collector of Tales −3: returns target card from your graveyard.
#[test]
fn tamiyo_collector_of_tales_returns_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COLLECTOR_OF_TALES])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let tamiyo = s
        .find_on_battlefield(P0, &TAMIYO_COLLECTOR_OF_TALES)
        .unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let index = loyalty_index(&s, tamiyo, "−3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tamiyo,
            index,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Ashiok, Dream Render --------------------------------------------------------------

/// Ashiok, Dream Render −1: the target mills four, then each opponent's
/// graveyard is exiled.
#[test]
fn ashiok_dream_render_mills_and_exiles_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_DREAM_RENDER])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .library(P1, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .build();
    let ashiok = s.find_on_battlefield(P0, &ASHIOK_DREAM_RENDER).unwrap();
    let index = loyalty_index(&s, ashiok, "−1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ashiok,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 5);
}

// ----- Solar Blaze -----------------------------------------------------------------------

/// Solar Blaze: each creature deals damage to itself equal to its power; a
/// 0/7 wall survives, a 2/2 doesn't.
#[test]
fn solar_blaze_makes_each_creature_damage_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_FROST])
        .hand(P0, &[SOLAR_BLAZE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOLAR_BLAZE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &WALL_OF_FROST).is_some());
}

// ----- Role Reversal ---------------------------------------------------------------------

/// Role Reversal: two creatures swap controllers; a creature and a land
/// share no permanent type.
#[test]
fn role_reversal_exchanges_permanents_sharing_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ROLE_REVERSAL, ROLE_REVERSAL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &ROLE_REVERSAL).unwrap();
    let cast_at = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::from_pool());
    assert!(cast_at(vec![Target::Object(forest), Target::Object(giant)]).is_err());
    let s = resolve_top(&cast_at(vec![Target::Object(bears), Target::Object(giant)]).unwrap());
    assert_eq!(s.object(giant).unwrap().controller, P0);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

// ----- Nicol Bolas, Dragon-God -----------------------------------------------------------

/// Nicol Bolas, Dragon-God: it has another planeswalker's loyalty
/// abilities; +1 draws and the opponent exiles a card or permanent.
#[test]
fn nicol_bolas_dragon_god_borrows_loyalty_abilities_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_DRAGON_GOD])
        .battlefield(P1, &[TAMIYO_COLLECTOR_OF_TALES])
        .library(P0, &[ISLAND])
        .hand(P1, &[FOREST])
        .build();
    let bolas = s.find_on_battlefield(P0, &NICOL_BOLAS_DRAGON_GOD).unwrap();
    // Tamiyo's −3 is Bolas's too.
    loyalty_index(&s, bolas, "−3: Return target card");
    let index = loyalty_index(&s, bolas, "+1: You draw");
    let s = resolve_top(&activate(&s, P0, bolas, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_hand(P1, &FOREST).is_none());
    assert_eq!(s.exile.len(), 1);
}

// ----- Oath of Kaya ----------------------------------------------------------------------

/// Oath of Kaya: an opponent attacking a planeswalker P0 controls takes 2
/// and P0 gains 2.
#[test]
fn oath_of_kaya_punishes_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[OATH_OF_KAYA, TAMIYO_COLLECTOR_OF_TALES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let tamiyo = s
        .find_on_battlefield(P0, &TAMIYO_COLLECTOR_OF_TALES)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(tamiyo),
            }],
        )
        .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Storrev, Devkarin Lich ------------------------------------------------------------

/// Storrev, Devkarin Lich: combat damage to a player returns a creature
/// card from P0's graveyard.
#[test]
fn storrev_devkarin_lich_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[STORREV_DEVKARIN_LICH])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let storrev = s.find_on_battlefield(P0, &STORREV_DEVKARIN_LICH).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[storrev], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 15);
}

// ----- Feather, the Redeemed -------------------------------------------------------------

/// Feather, the Redeemed: a spell targeting P0's creature is exiled as it
/// resolves and returns to hand at the next end step.
#[test]
fn feather_the_redeemed_returns_spells_targeting_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FEATHER_THE_REDEEMED])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let feather = s.find_on_battlefield(P0, &FEATHER_THE_REDEEMED).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(feather)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(feather), Some(6));
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GIANT_GROWTH).is_some());
}

// ----- Bioessence Hydra ------------------------------------------------------------------

/// Bioessence Hydra: it enters with a +1/+1 counter for each loyalty
/// counter on P0's planeswalkers, and grows as loyalty counters are put on
/// them.
#[test]
fn bioessence_hydra_grows_with_loyalty() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_COLLECTOR_OF_TALES])
        .hand(P0, &[BIOESSENCE_HYDRA])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOESSENCE_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &BIOESSENCE_HYDRA).unwrap();
    assert_eq!(
        s.object(hydra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        5
    );
    let tamiyo = s
        .find_on_battlefield(P0, &TAMIYO_COLLECTOR_OF_TALES)
        .unwrap();
    let index = loyalty_index(&s, tamiyo, "+1");
    let s = activate(&s, P0, tamiyo, index, vec![], Payment::from_pool()).unwrap();
    // The +1 cost put a loyalty counter: the Hydra's trigger is on top.
    let s = resolve_top(&s);
    assert_eq!(
        s.object(hydra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        6
    );
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Casts `card` from P0's hand with the pool and settles.
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Activates the planeswalker ability whose text contains `fragment` and resolves it.
fn walker(s: &GameState, walker: ObjectId, fragment: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, walker, fragment);
    settle(&activate(s, P0, walker, i, targets, Payment::from_pool()).unwrap())
}

/// P0 casts Lightning Bolt (in hand, with {R}) at `target` and settles.
fn bolt(s: &GameState, target: Target) -> GameState {
    cast_and_settle(s, &LIGHTNING_BOLT, vec![target])
}

/// Activates `id`'s mana ability for `color` (whichever ability index works).
fn tap_for(s: &GameState, id: ObjectId, color: ManaType) -> Option<GameState> {
    (0..8).find_map(|i| activate_for_mana(s, P0, id, i, Payment::default(), color).ok())
}

fn try_choose(
    s: &GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects { player, objects },
        &ApplyFlags::NONE,
    )
}

// ----- Ajani, the Greathearted -----------------------------------------------------------

/// Ajani: creatures you control have vigilance; +1 gains 3; −2 counters and loyalty.
#[test]
fn ajani_the_greathearted_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_THE_GREATHEARTED, BEAR_CUB, TEYO_THE_SHIELDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let ajani = s.find_on_battlefield(P0, &AJANI_THE_GREATHEARTED).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let teyo = s.find_on_battlefield(P0, &TEYO_THE_SHIELDMAGE).unwrap();
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    let plus = walker(&s, ajani, "+1:", vec![]);
    assert_eq!(plus.player(P0).life, 23);
    let teyo_before = loyalty_of(&s, teyo);
    let minus = walker(&s, ajani, "−2:", vec![]);
    assert_eq!(counters(&minus, bear), 1);
    assert_eq!(counters(&minus, theirs), 0);
    assert_eq!(loyalty_of(&minus, teyo), teyo_before + 1);
    assert_eq!(loyalty_of(&minus, ajani), 3);
}

// ----- Angrath's Rampage -----------------------------------------------------------------

/// Angrath's Rampage: the chosen player sacrifices an artifact, creature or planeswalker.
#[test]
fn angraths_rampage_has_three_modes() {
    for (mode, victim, survivor) in [
        (0, SOL_RING, BEAR_CUB),
        (1, BEAR_CUB, SOL_RING),
        (2, GIDEON_BLACKBLADE, BEAR_CUB),
    ] {
        let s = Scenario::new()
            .hand(P0, &[ANGRATHS_RAMPAGE])
            .battlefield(P1, &[SOL_RING, BEAR_CUB, GIDEON_BLACKBLADE])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = settle(&cast_mode(
            &s,
            P0,
            &ANGRATHS_RAMPAGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            Some(mode),
        ));
        assert!(s.find_on_battlefield(P1, &victim).is_none(), "mode {mode}");
        assert!(
            s.find_on_battlefield(P1, &survivor).is_some(),
            "mode {mode}"
        );
    }
}

// ----- Casualties of War -----------------------------------------------------------------

/// Casualties of War: any number of the five modes; here the artifact and the creature.
#[test]
fn casualties_of_war_destroys_one_of_each_chosen_kind() {
    let s = Scenario::new()
        .hand(P0, &[CASUALTIES_OF_WAR])
        .battlefield(P1, &[SOL_RING, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &CASUALTIES_OF_WAR).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .targets(vec![Target::Object(ring), Target::Object(bear)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Casualties of War needs at least one mode.
#[test]
fn casualties_of_war_needs_a_mode() {
    let s = Scenario::new()
        .hand(P0, &[CASUALTIES_OF_WAR])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &CASUALTIES_OF_WAR).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

// ----- Cruel Celebrant -------------------------------------------------------------------

/// Cruel Celebrant: drain 1 when it or another creature or planeswalker you control dies.
#[test]
fn cruel_celebrant_drains_when_your_permanents_die() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[CRUEL_CELEBRANT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let celebrant = s.find_on_battlefield(P0, &CRUEL_CELEBRANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // An opposing creature dying does nothing.
    let s = bolt(&s, Target::Object(theirs));
    assert_eq!(s.player(P1).life, 20);
    // Another creature of yours.
    let s = bolt(&s, Target::Object(bear));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // The Celebrant itself.
    let s = bolt(&s, Target::Object(celebrant));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

// ----- Deathsprout -----------------------------------------------------------------------

/// Deathsprout: destroy a creature, then fetch a basic land onto the battlefield tapped.
#[test]
fn deathsprout_destroys_and_ramps() {
    let s = Scenario::new()
        .hand(P0, &[DEATHSPROUT])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATHSPROUT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

// ----- Despark ---------------------------------------------------------------------------

/// Despark: exile a permanent with mana value 4 or greater, not a cheaper one.
#[test]
fn despark_exiles_expensive_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DESPARK])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DESPARK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&s, &DESPARK, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Domri, Anarch of Bolas ------------------------------------------------------------

/// Domri: creatures you control get +1/+0; +1 adds {R} or {G}, and creature spells can't be
/// countered this turn.
#[test]
fn domri_anarch_of_bolas_buffs_and_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_ANARCH_OF_BOLAS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_ANARCH_OF_BOLAS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(theirs), Some(2));
    let i = ability_index(&s, domri, "+1:");
    let t = resolve_top(&activate(&s, P0, domri, i, vec![], Payment::from_pool()).unwrap());
    let t = if t.pending.is_some() {
        option(&t, P0, 0)
    } else {
        t
    };
    let t = settle(&t);
    let pool = &t.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Red) + pool.get(ManaType::Green), 1);
}

/// Domri −2: your creature fights a creature you don't control.
#[test]
fn domri_anarch_of_bolas_minus_two_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[DOMRI_ANARCH_OF_BOLAS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let domri = s.find_on_battlefield(P0, &DOMRI_ANARCH_OF_BOLAS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // The second target must be a creature you don't control.
    let i = ability_index(&s, domri, "−2:");
    assert!(
        activate(
            &s,
            P0,
            domri,
            i,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = walker(
        &s,
        domri,
        "−2:",
        vec![Target::Object(angel), Target::Object(bear)],
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

// ----- Domri's Ambush --------------------------------------------------------------------

/// Domri's Ambush: a counter on your creature, then it deals damage equal to its power to a
/// creature or planeswalker you don't control.
#[test]
fn domris_ambush_counters_then_deals_damage() {
    let s = Scenario::new()
        .hand(P0, &[DOMRIS_AMBUSH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ENFORCER_GRIFFIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let griffin = s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).unwrap();
    let s = cast_and_settle(
        &s,
        &DOMRIS_AMBUSH,
        vec![Target::Object(bear), Target::Object(griffin)],
    );
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(s.object(griffin).unwrap().damage, 3);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

// ----- Dovin's Veto ----------------------------------------------------------------------

/// Dovin's Veto: counters a noncreature spell, not a creature spell.
#[test]
fn dovins_veto_counters_a_noncreature_spell() {
    let build = |card: OracleId, target: Target, mana: ManaType| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, std::slice::from_ref(&card))
            .hand(P0, &[DOVINS_VETO])
            .mana(P1, mana, 2)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = cast(&s, P1, &card, vec![target], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let s = build(LIGHTNING_BOLT, Target::Player(P0), ManaType::Red);
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &DOVINS_VETO,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);

    let s = build(BEAR_CUB, Target::Unchosen, ManaType::Green);
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &DOVINS_VETO,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Dreadhorde Butcher ----------------------------------------------------------------

/// Dreadhorde Butcher: haste; a counter when it hits a player; deals damage equal to its power
/// when it dies.
#[test]
fn dreadhorde_butcher_grows_and_deals_damage_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADHORDE_BUTCHER])
        .build();
    let butcher = s.find_on_battlefield(P0, &DREADHORDE_BUTCHER).unwrap();
    assert!(s.has_keyword(butcher, Keyword::Haste));
    let s = hit_unblocked(&s, butcher);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, butcher), 1);

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[DREADHORDE_BUTCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &DREADHORDE_BUTCHER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let butcher = s.find_on_battlefield(P0, &DREADHORDE_BUTCHER).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = bolt(&s, Target::Object(butcher));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(theirs)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Elite Guardmage -------------------------------------------------------------------

/// Elite Guardmage: a 2/3 flier that gains 3 life and draws a card.
#[test]
fn elite_guardmage_gains_life_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[ELITE_GUARDMAGE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_and_settle(&s, &ELITE_GUARDMAGE, vec![]);
    let mage = s.find_on_battlefield(P0, &ELITE_GUARDMAGE).unwrap();
    assert!(s.has_keyword(mage, Keyword::Flying));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Enter the God-Eternals ------------------------------------------------------------

/// Enter the God-Eternals: 4 damage to a creature and gain that much, mill four, amass 4.
#[test]
fn enter_the_god_eternals_does_everything() {
    let s = Scenario::new()
        .hand(P0, &[ENTER_THE_GOD_ETERNALS])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(
        &s,
        &ENTER_THE_GOD_ETERNALS,
        vec![Target::Object(angel), Target::Player(P1)],
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).library.len(), 2);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(4));
}

// ----- Gleaming Overseer -----------------------------------------------------------------

/// Gleaming Overseer: amass Zombies 1; Zombie tokens you control have hexproof and menace.
#[test]
fn gleaming_overseer_gives_zombie_tokens_hexproof_and_menace() {
    let s = Scenario::new()
        .hand(P0, &[GLEAMING_OVERSEER])
        .battlefield(P0, &[NAGA_ETERNAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let naga = s.find_on_battlefield(P0, &NAGA_ETERNAL).unwrap();
    let s = cast_and_settle(&s, &GLEAMING_OVERSEER, vec![]);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert!(s.has_keyword(army[0], Keyword::Hexproof));
    assert!(s.has_keyword(army[0], Keyword::Menace));
    assert!(!s.has_keyword(naga, Keyword::Hexproof));
    assert!(!s.has_keyword(naga, Keyword::Menace));
}

// ----- Heartwarming Redemption -----------------------------------------------------------

/// Heartwarming Redemption: discard your hand, draw that many plus one, gain life equal to the
/// cards in hand.
#[test]
fn heartwarming_redemption_redraws_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[HEARTWARMING_REDEMPTION, FOREST, FOREST])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_and_settle(&s, &HEARTWARMING_REDEMPTION, vec![]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Huatli's Raptor -------------------------------------------------------------------

/// Huatli's Raptor: a vigilant 2/3 that proliferates when it enters.
#[test]
fn huatlis_raptor_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[HUATLIS_RAPTOR])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &HUATLIS_RAPTOR, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
    let raptor = s.find_on_battlefield(P0, &HUATLIS_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Vigilance));
}

// ----- Invade the City -------------------------------------------------------------------

/// Invade the City: amass Zombies for the instants and sorceries in your graveyard.
#[test]
fn invade_the_city_amasses_for_instants_and_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[INVADE_THE_CITY])
        .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &INVADE_THE_CITY, vec![]);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(2));
}

// ----- Leyline Prowler -------------------------------------------------------------------

/// Leyline Prowler: deathtouch, lifelink, taps for any color.
#[test]
fn leyline_prowler_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[LEYLINE_PROWLER]).build();
    let prowler = s.find_on_battlefield(P0, &LEYLINE_PROWLER).unwrap();
    assert!(s.has_keyword(prowler, Keyword::Deathtouch));
    assert!(s.has_keyword(prowler, Keyword::Lifelink));
    let t = tap_for(&s, prowler, ManaType::Red).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 1);
}

// ----- Living Twister --------------------------------------------------------------------

/// Living Twister: discard a land to deal 2 damage; return a tapped land to hand.
#[test]
fn living_twister_abilities() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, BEAR_CUB])
        .battlefield(P0, &[LIVING_TWISTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let twister = s.find_on_battlefield(P0, &LIVING_TWISTER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, twister, "2 damage");
    // A nonland card can't be discarded for it.
    assert!(
        activate(
            &s,
            P0,
            twister,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(bear)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            twister,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[LIVING_TWISTER])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let twister = s.find_on_battlefield(P0, &LIVING_TWISTER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, twister, "Return a tapped land");
    let t = resolve_top(&activate(&s, P0, twister, i, vec![], Payment::from_pool()).unwrap());
    let t = if t.pending.is_some() {
        choose(&t, P0, vec![forest])
    } else {
        t
    };
    assert!(t.find_in_hand(P0, &FOREST).is_some());
    assert!(t.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

// ----- Mayhem Devil ----------------------------------------------------------------------

/// Mayhem Devil: 1 damage to any target whenever a player sacrifices a permanent.
#[test]
fn mayhem_devil_pings_on_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[ANGRATHS_RAMPAGE])
        .battlefield(P0, &[MAYHEM_DEVIL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &ANGRATHS_RAMPAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).life, 19);
}

// ----- Merfolk Skydiver ------------------------------------------------------------------

/// Merfolk Skydiver: a counter on a creature you control when it enters; {3}{G}{U} proliferates.
#[test]
fn merfolk_skydiver_counters_and_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[MERFOLK_SKYDIVER])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_SKYDIVER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SKYDIVER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let diver = s.find_on_battlefield(P0, &MERFOLK_SKYDIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, diver, "Proliferate");
    let s = resolve_top(&activate(&s, P0, diver, i, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Neoform ---------------------------------------------------------------------------

/// Neoform: sacrifice a creature; fetch a creature with one more mana value, with a counter.
#[test]
fn neoform_fetches_a_bigger_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[NEOFORM])
        .battlefield(P0, &[KRAUL_STINGER])
        .library(P0, &[SERRA_ANGEL, BEAR_CUB, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    // Mana value 3 sacrificed: a mana value 4 creature is wanted (none here but a 5 and a 2).
    let stinger = s.find_on_battlefield(P0, &KRAUL_STINGER).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &NEOFORM).unwrap();
    let t = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(stinger)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let t = resolve_top(&t);
    assert!(t.pending.is_none() || try_choose(&t, P0, vec![angel]).is_err());
    assert!(t.pending.is_none() || try_choose(&t, P0, vec![bear]).is_err());

    // A Bear Cub (mana value 2) sacrificed: Serra Angel is 5, so a 3 is wanted; use Kraul Stinger
    // (mana value 3) in the library for a sacrificed Bear Cub.
    let s = Scenario::new()
        .hand(P0, &[NEOFORM])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, KRAUL_STINGER, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stinger = find_in_library(&s, P0, &KRAUL_STINGER).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &NEOFORM).unwrap();
    let t = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let t = resolve_top(&t);
    assert!(try_choose(&t, P0, vec![angel]).is_err());
    let t = choose(&t, P0, vec![stinger]);
    let fetched = t.find_on_battlefield(P0, &KRAUL_STINGER).unwrap();
    assert_eq!(counters(&t, fetched), 1);
    assert_eq!(t.power(fetched), Some(3));
}

// ----- Niv-Mizzet Reborn -----------------------------------------------------------------

/// Niv-Mizzet Reborn: a card for each color pair from the top ten.
#[test]
fn niv_mizzet_reborn_takes_one_card_per_color_pair() {
    let s = Scenario::new()
        .hand(P0, &[NIV_MIZZET_REBORN])
        .library(
            P0,
            &[
                BARD_THE_BOWMAN,
                DOVINS_VETO,
                CRUEL_CELEBRANT,
                FOREST,
                DEATHSPROUT,
                DESPARK,
                ELITE_GUARDMAGE,
                SERRA_ANGEL,
                MOUNTAIN,
                DOMRIS_AMBUSH,
                SHOCK,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let by_name = |s: &GameState, name: &str| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let veto = by_name(&s, "Dovin's Veto");
    let celebrant = by_name(&s, "Cruel Celebrant");
    let despark = by_name(&s, "Despark");
    let sprout = by_name(&s, "Deathsprout");
    let ambush = by_name(&s, "Domri's Ambush");
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIV_MIZZET_REBORN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Two cards of the same pair (white-black), not allowed together.
    assert!(try_choose(&s, P0, vec![celebrant, despark]).is_err());
    // Ruling: "you choose as many cards as you can", not fewer.
    assert!(try_choose(&s, P0, vec![veto, celebrant, sprout]).is_err());
    // All ten were revealed (701.20a), not the eleventh.
    assert!(s.visible_to(by_name(&s, "Forest"), P1));
    assert!(!s.visible_to(by_name(&s, "Shock"), P1));
    let s = choose(&s, P0, vec![veto, celebrant, sprout, ambush]);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_hand(P0, &DOVINS_VETO).is_some());
}

// ----- Pledge of Unity -------------------------------------------------------------------

/// Pledge of Unity: a counter on each creature you control; 1 life for each.
#[test]
fn pledge_of_unity_counters_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[PLEDGE_OF_UNITY])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &PLEDGE_OF_UNITY, vec![]);
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(counters(&s, theirs), 0);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Ral, Storm Conduit ----------------------------------------------------------------

/// Ral: 1 damage to an opponent when you cast an instant or sorcery; +2 scries.
#[test]
fn ral_storm_conduit_pings_on_instants_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[RAL_STORM_CONDUIT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_STORM_CONDUIT).unwrap();
    // A creature spell doesn't trigger it.
    let t = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(t.player(P1).life, 20);
    let t = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let t = if t.pending.is_some() {
        choose_targets(&t, P0, vec![Target::Player(P1)])
    } else {
        t
    };
    let t = settle(&t);
    assert_eq!(t.player(P1).life, 16);

    let u = Scenario::new()
        .battlefield(P0, &[RAL_STORM_CONDUIT])
        .library(P0, &[FOREST, FOREST])
        .build();
    let ral2 = u.find_on_battlefield(P0, &RAL_STORM_CONDUIT).unwrap();
    let i = ability_index(&u, ral2, "+2:");
    let u = resolve_top(&activate(&u, P0, ral2, i, vec![], Payment::from_pool()).unwrap());
    let u = keep_all(&u);
    assert_eq!(loyalty_of(&u, ral2), 6);
    let _ = ral;
}

/// Ral −2: copy the next instant or sorcery you cast this turn.
#[test]
fn ral_storm_conduit_minus_two_copies_the_next_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RAL_STORM_CONDUIT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_STORM_CONDUIT).unwrap();
    let s = walker(&s, ral, "−2:", vec![]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = s;
    // Ral's own trigger (1 damage) and the delayed copy trigger are on the stack, with targets
    // and new-target choices to answer.
    for _ in 0..8 {
        if s.pending.is_some() {
            s = match s.pending.clone() {
                Some(Decision::TriggerTargets { player, specs, .. }) => {
                    let _ = specs;
                    choose_targets(&s, player, vec![Target::Player(P1)])
                }
                _ => choose_targets(&s, P0, vec![Target::Player(P1)]),
            };
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    // The original and the copy: 6 damage, plus Ral's pings for the cast and the copy.
    assert!(s.player(P1).life <= 14, "life {}", s.player(P1).life);
}

// ----- Ral's Outburst --------------------------------------------------------------------

/// Ral's Outburst: 3 damage to any target; one of the top two cards to hand, the other to the
/// graveyard.
#[test]
fn rals_outburst_damages_and_loots_the_top_two() {
    let s = Scenario::new()
        .hand(P0, &[RALS_OUTBURST])
        .library(P0, &[BEAR_CUB, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.player(P0).library[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &RALS_OUTBURST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

// ----- Roalesk, Apex Hybrid --------------------------------------------------------------

/// Roalesk: two counters on another creature you control; proliferate twice when it dies.
#[test]
fn roalesk_apex_hybrid_counters_and_proliferates_twice() {
    let s = Scenario::new()
        .hand(P0, &[ROALESK_APEX_HYBRID])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROALESK_APEX_HYBRID,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 2);
    let roalesk = s.find_on_battlefield(P0, &ROALESK_APEX_HYBRID).unwrap();
    assert!(s.has_keyword(roalesk, Keyword::Flying));
    assert!(s.has_keyword(roalesk, Keyword::Trample));

    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P0, &[ROALESK_APEX_HYBRID, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let roalesk = s.find_on_battlefield(P0, &ROALESK_APEX_HYBRID).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(roalesk)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    assert_eq!(counters(&s, bear), 3);
}

// ----- Rubblebelt Rioters ----------------------------------------------------------------

/// Rubblebelt Rioters: +X/+0 when attacking, X the greatest power among your creatures.
#[test]
fn rubblebelt_rioters_gets_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEBELT_RIOTERS, SERRA_ANGEL])
        .build();
    let rioters = s.find_on_battlefield(P0, &RUBBLEBELT_RIOTERS).unwrap();
    assert!(s.has_keyword(rioters, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[rioters], P1));
    assert_eq!(s.power(rioters), Some(4));
}

// ----- Sorin, Vengeful Bloodlord ---------------------------------------------------------

/// Sorin: lifelink for your creatures and planeswalkers on your turn only; +2 pings.
#[test]
fn sorin_vengeful_bloodlord_lifelink_and_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_VENGEFUL_BLOODLORD, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let sorin = s
        .find_on_battlefield(P0, &SORIN_VENGEFUL_BLOODLORD)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
    let t = walker(&s, sorin, "+2:", vec![Target::Player(P1)]);
    assert_eq!(t.player(P1).life, 19);
    assert_eq!(loyalty_of(&t, sorin), 6);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SORIN_VENGEFUL_BLOODLORD, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
}

/// Sorin −X: return a creature card with mana value X, which is a Vampire.
#[test]
fn sorin_vengeful_bloodlord_minus_x_reanimates() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_VENGEFUL_BLOODLORD])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let sorin = s
        .find_on_battlefield(P0, &SORIN_VENGEFUL_BLOODLORD)
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, sorin, "Return target creature");
    // X = 2: only the mana value 2 card is a target.
    assert!(
        activate_x(
            &s,
            P0,
            sorin,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
            2
        )
        .is_err()
    );
    let t = settle(
        &activate_x(
            &s,
            P0,
            sorin,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    let back = t.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        t.characteristics(back)
            .unwrap()
            .subtypes
            .iter()
            .any(|s| s == "Vampire")
    );
    assert_eq!(loyalty_of(&t, sorin), 2);
}

// ----- Soul Diviner ----------------------------------------------------------------------

/// Soul Diviner: tap and remove a counter from one of your permanents to draw a card.
#[test]
fn soul_diviner_draws_by_removing_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_DIVINER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, FOREST])
        .build();
    let diviner = s.find_on_battlefield(P0, &SOUL_DIVINER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, diviner, "Draw a card");
    let t = activate(
        &s,
        P0,
        diviner,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                bear,
                CounterKind::PlusOnePlusOne,
                1,
            )])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let t = settle(&t);
    assert_eq!(counters(&t, bear), 0);
    assert_eq!(t.player(P0).hand.len(), 1);
    // Without a counter the cost can't be paid.
    let u = Scenario::new().battlefield(P0, &[SOUL_DIVINER]).build();
    let diviner = u.find_on_battlefield(P0, &SOUL_DIVINER).unwrap();
    assert!(activate(&u, P0, diviner, i, vec![], Payment::from_pool()).is_err());
}

// ----- Tenth District Legionnaire --------------------------------------------------------

/// Tenth District Legionnaire: a counter and scry 1 whenever you cast a spell that targets it.
#[test]
fn tenth_district_legionnaire_grows_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, DESPERATE_LUNGE])
        .battlefield(P0, &[TENTH_DISTRICT_LEGIONNAIRE, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let legionnaire = s
        .find_on_battlefield(P0, &TENTH_DISTRICT_LEGIONNAIRE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A spell targeting another creature doesn't trigger it.
    let t = settle(&cast(
        &s,
        P0,
        &DESPERATE_LUNGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&t, legionnaire), 0);
    let t = cast(
        &s,
        P0,
        &DESPERATE_LUNGE,
        vec![Target::Object(legionnaire)],
        Payment::from_pool(),
    );
    let t = resolve_top(&t);
    let t = keep_all(&t);
    let t = settle(&t);
    assert_eq!(counters(&t, legionnaire), 1);
}

// ----- Time Wipe -------------------------------------------------------------------------

/// Time Wipe: return one of your creatures to hand, then destroy all creatures.
#[test]
fn time_wipe_returns_a_creature_then_destroys_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[TIME_WIPE])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &TIME_WIPE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- Tolsimir, Friend to Wolves --------------------------------------------------------

/// Tolsimir: creates Voja; a Wolf entering gains 3 life and fights up to one creature you don't
/// control.
#[test]
fn tolsimir_creates_voja_who_fights() {
    let s = Scenario::new()
        .hand(P0, &[TOLSIMIR_FRIEND_TO_WOLVES])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOLSIMIR_FRIEND_TO_WOLVES,
        vec![],
        Payment::from_pool(),
    ));
    // The enter trigger makes Voja, whose own enter trigger then fights.
    let mut s = resolve_top(&s);
    for _ in 0..6 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Object(bear)]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    let voja = named(&s, P0, "Voja, Friend to Elves");
    assert_eq!(voja.len(), 1);
    assert_eq!((s.power(voja[0]), s.toughness(voja[0])), (Some(3), Some(3)));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

// ----- Tyrant's Scorn --------------------------------------------------------------------

/// Tyrant's Scorn: destroy a creature with mana value 3 or less, or return a creature.
#[test]
fn tyrants_scorn_has_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TYRANTS_SCORN])
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // The destroy mode refuses a creature with mana value 4 or more.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &TYRANTS_SCORN).unwrap())
                .targets(vec![Target::Object(angel)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&cast_mode(
        &s,
        P0,
        &TYRANTS_SCORN,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(t.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let t = settle(&cast_mode(
        &s,
        P0,
        &TYRANTS_SCORN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(t.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

// ----- Widespread Brutality --------------------------------------------------------------

/// Widespread Brutality: amass 2, then the Army deals damage equal to its power to each
/// non-Army creature.
#[test]
fn widespread_brutality_damages_non_army_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WIDESPREAD_BRUTALITY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_and_settle(&s, &WIDESPREAD_BRUTALITY, vec![]);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(2));
    assert_eq!(s.object(army[0]).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    let _ = bear;
}

// ----- Angrath, Captain of Chaos ---------------------------------------------------------

/// Angrath: your creatures have menace; −2 amasses 2.
#[test]
fn angrath_captain_of_chaos_menace_and_amass() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGRATH_CAPTAIN_OF_CHAOS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let angrath = s
        .find_on_battlefield(P0, &ANGRATH_CAPTAIN_OF_CHAOS)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    let s = walker(&s, angrath, "−2:", vec![]);
    let army = named(&s, P0, "Zombie Army Token");
    assert_eq!(army.len(), 1);
    assert_eq!(s.power(army[0]), Some(2));
    assert_eq!(loyalty_of(&s, angrath), 3);
}

// ----- Dovin, Hand of Control ------------------------------------------------------------

/// Dovin: artifact, instant and sorcery spells your opponents cast cost {1} more.
#[test]
fn dovin_hand_of_control_taxes_opposing_spells() {
    let build = |red: u32, card: OracleId| {
        Scenario::new()
            .active_player(P1)
            .hand(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[DOVIN_HAND_OF_CONTROL])
            .mana(P1, ManaType::Red, red)
            .mana(P1, ManaType::Colorless, 0)
            .build()
    };
    let s = build(1, LIGHTNING_BOLT);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(2, LIGHTNING_BOLT);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // A creature spell isn't taxed.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .battlefield(P0, &[DOVIN_HAND_OF_CONTROL])
        .mana(P1, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

/// Dovin −1: prevent all damage dealt to and by a permanent an opponent controls.
#[test]
fn dovin_hand_of_control_minus_one_prevents_damage_to_and_by() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[DOVIN_HAND_OF_CONTROL, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let dovin = s.find_on_battlefield(P0, &DOVIN_HAND_OF_CONTROL).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Only an opponent's permanent is a target.
    let i = ability_index(&s, dovin, "−1:");
    assert!(
        activate(
            &s,
            P0,
            dovin,
            i,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = walker(&s, dovin, "−1:", vec![Target::Object(theirs)]);
    // Damage to it is prevented.
    let t = bolt(&s, Target::Object(theirs));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.object(theirs).unwrap().damage, 0);
}

// ----- Huatli, the Sun's Heart -----------------------------------------------------------

/// Huatli: creatures you control assign combat damage by toughness; −3 gains life.
#[test]
fn huatli_the_suns_heart_uses_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[HUATLI_THE_SUNS_HEART, ARBOREAL_GRAZER])
        .build();
    let huatli = s.find_on_battlefield(P0, &HUATLI_THE_SUNS_HEART).unwrap();
    let grazer = s.find_on_battlefield(P0, &ARBOREAL_GRAZER).unwrap();
    let hit = hit_unblocked(&s, grazer);
    let hit = advance_until(&hit, |s| s.turn.step == Step::End);
    // A 0/3 deals 3 combat damage.
    assert_eq!(hit.player(P1).life, 17);
    let t = walker(&s, huatli, "−3:", vec![]);
    assert_eq!(t.player(P0).life, 23);
    assert_eq!(loyalty_of(&t, huatli), 4);
}

// ----- Kaya, Bane of the Dead ------------------------------------------------------------

/// Kaya: hexproof doesn't stop your spells and abilities; −3 exiles a creature.
#[test]
fn kaya_bane_of_the_dead_ignores_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KAYA_BANE_OF_THE_DEAD])
        .battlefield(P1, &[WARDSCALE_CROCODILE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let croc = s.find_on_battlefield(P1, &WARDSCALE_CROCODILE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(croc)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let kaya = s.find_on_battlefield(P0, &KAYA_BANE_OF_THE_DEAD).unwrap();
    let t = walker(&s, kaya, "−3:", vec![Target::Object(croc)]);
    assert!(t.find_on_battlefield(P1, &WARDSCALE_CROCODILE).is_none());
    // Without Kaya, hexproof holds.
    let u = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[WARDSCALE_CROCODILE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let croc = u.find_on_battlefield(P1, &WARDSCALE_CROCODILE).unwrap();
    assert!(
        try_cast(
            &u,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(croc)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Kiora, Behemoth Beckoner ----------------------------------------------------------

/// Kiora: draw when a creature with power 4 or greater enters under your control; −1 untaps.
#[test]
fn kiora_behemoth_beckoner_draws_for_big_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P0, &[KIORA_BEHEMOTH_BECKONER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &BEAR_CUB, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = cast_and_settle(&s, &SERRA_ANGEL, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s2 = Scenario::new()
        .hand(P0, &[SERRA_ANGEL])
        .battlefield(P0, &[KIORA_BEHEMOTH_BECKONER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s2 = cast_and_settle(&s2, &SERRA_ANGEL, vec![]);
    assert_eq!(s2.player(P0).hand.len(), 1);
}

/// Kiora −1: untap target permanent.
#[test]
fn kiora_behemoth_beckoner_untaps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_BEHEMOTH_BECKONER])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let kiora = s.find_on_battlefield(P0, &KIORA_BEHEMOTH_BECKONER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = walker(&s, kiora, "−1:", vec![Target::Object(forest)]);
    assert!(!s.object(forest).unwrap().tapped);
}

// ----- Nahiri, Storm of Stone ------------------------------------------------------------

/// Nahiri: first strike for your creatures on your turn only; −X damages a tapped creature.
#[test]
fn nahiri_storm_of_stone_first_strike_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_STORM_OF_STONE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NAHIRI_STORM_OF_STONE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
}

/// Nahiri −X: X damage to target tapped creature, not an untapped one.
#[test]
fn nahiri_storm_of_stone_minus_x_hits_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_STORM_OF_STONE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let nahiri = s.find_on_battlefield(P0, &NAHIRI_STORM_OF_STONE).unwrap();
    let tapped = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let untapped = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, nahiri, "tapped creature");
    assert!(
        activate_x(
            &s,
            P0,
            nahiri,
            i,
            vec![Target::Object(untapped)],
            Payment::from_pool(),
            2
        )
        .is_err()
    );
    let t = settle(
        &activate_x(
            &s,
            P0,
            nahiri,
            i,
            vec![Target::Object(tapped)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(loyalty_of(&t, nahiri), 4);
}

// ----- Saheeli, Sublime Artificer --------------------------------------------------------

/// Saheeli: a Servo for each noncreature spell you cast; −2 makes an artifact a copy.
#[test]
fn saheeli_sublime_artificer_makes_servos() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[SAHEELI_SUBLIME_ARTIFICER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &BEAR_CUB, vec![]);
    assert!(named(&s, P0, "Servo Token").is_empty());
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(named(&s, P0, "Servo Token").len(), 1);
}

/// Saheeli −2: target artifact you control becomes a copy of another artifact or creature you
/// control until end of turn, and is an artifact.
#[test]
fn saheeli_sublime_artificer_minus_two_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_SUBLIME_ARTIFICER, SOL_RING, SERRA_ANGEL])
        .build();
    let saheeli = s
        .find_on_battlefield(P0, &SAHEELI_SUBLIME_ARTIFICER)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = walker(
        &s,
        saheeli,
        "−2:",
        vec![Target::Object(ring), Target::Object(angel)],
    );
    assert!(s.is_creature(ring));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(4), Some(4)));
    assert!(
        s.characteristics(ring)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!(s.characteristics(ring).unwrap().name, "Serra Angel");
}

// ----- Samut, Tyrant Smasher -------------------------------------------------------------

/// Samut: creatures you control have haste; −1 gives +2/+1 and haste and scries 1.
#[test]
fn samut_tyrant_smasher_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_TYRANT_SMASHER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let samut = s.find_on_battlefield(P0, &SAMUT_TYRANT_SMASHER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    let i = ability_index(&s, samut, "−1:");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            samut,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let t = keep_all(&t);
    assert_eq!((t.power(theirs), t.toughness(theirs)), (Some(4), Some(3)));
    assert!(t.has_keyword(theirs, Keyword::Haste));
}

/// Vraska, Swarm's Eminence: a creature with deathtouch grows when it
/// damages a player or a planeswalker, not a creature; one without
/// deathtouch doesn't.
#[test]
fn vraska_swarms_eminence_grows_deathtouch_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_SWARMS_EMINENCE, TYPHOID_RATS, GRIZZLY_BEARS])
        .battlefield(P1, &[SARKHAN_THE_MASTERLESS, ORNITHOPTER])
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_SWARMS_EMINENCE).unwrap();
    let rats = s.find_on_battlefield(P0, &TYPHOID_RATS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sarkhan = s.find_on_battlefield(P1, &SARKHAN_THE_MASTERLESS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let counters = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let hit = |at: AttackTarget, block: bool| {
        let s = to_declare_attackers(&s);
        let s = act(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![
                    AttackDeclaration {
                        attacker: rats,
                        target: at,
                    },
                    AttackDeclaration {
                        attacker: bears,
                        target: AttackTarget::Player(P1),
                    },
                ],
            )
            .build(),
        );
        let s = to_declare_blockers(&s);
        let blocks: &[(ObjectId, ObjectId)] = if block { &[(thopter, rats)] } else { &[] };
        let s = try_declare_blocks(&s, P1, blocks).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::EndOfCombat && s.priority.is_some()
        });
        settle(&s)
    };
    let player = hit(AttackTarget::Player(P1), false);
    assert_eq!(counters(&player, rats), 1);
    assert_eq!(counters(&player, bears), 0);
    let walker = hit(AttackTarget::Planeswalker(sarkhan), false);
    assert_eq!(counters(&walker, rats), 1);
    let blocked = hit(AttackTarget::Player(P1), true);
    assert!(blocked.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(counters(&blocked, rats), 0);

    // −2: an Assassin with deathtouch.
    let i = ability_index(&s, vraska, "Create a 1/1");
    let s = settle(&activate(&s, P0, vraska, i, vec![], Payment::default()).unwrap());
    let assassin = s.find_on_battlefield_named(P0, "Assassin Token").unwrap();
    assert!(s.has_keyword(assassin, Keyword::Deathtouch));
}
