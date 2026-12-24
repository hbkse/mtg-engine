//! The Hobbit (HOB) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Inside Information: "Exile the top X cards of target opponent's
/// library. You may play those cards this turn. If you cast a spell this
/// way, pay life equal to its mana value rather than pay its mana cost."
#[test]
fn inside_information_plays_their_cards_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[INSIDE_INFORMATION])
        .library(P1, &[SERRA_ANGEL, PLAINS, BEAR_CUB])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_hand(P0, &INSIDE_INFORMATION).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::tap(&swamps))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 1, "the top two are exiled");
    let angel = exiled(&s, &SERRA_ANGEL);
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    // Not for its mana cost: life equal to its mana value.
    assert!(cast_from(&s, P0, angel, vec![], Payment::default()).is_err());
    let s2 = cast_from(&s, P0, angel, vec![], life).unwrap();
    assert_eq!(s2.player(P0).life, 15, "Serra Angel's mana value is 5");
    let s2 = resolve_top(&s2);
    let theirs = s2.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s2.object(theirs).unwrap().owner, P1);
    // A land is played normally.
    let plains = exiled(&s, &PLAINS);
    let s3 = apply(
        &s,
        GameAction::play_land(P0, plains).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s3.player(P0).life, 20);
    assert!(s3.find_on_battlefield(P0, &PLAINS).is_some());
}

/// Rage into the Valley draws, loses 1 life and amasses Goblins 2 (rule
/// 701.47a): with no Army, a 0/0 black Goblin Army token with two +1/+1
/// counters; cast again, the counters go on that same Army.
#[test]
fn rage_into_the_valley_amasses_goblins_2() {
    let s = Scenario::new()
        .hand(P0, &[RAGE_INTO_THE_VALLEY, RAGE_INTO_THE_VALLEY])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 6)
        .build();
    let rage = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &RAGE_INTO_THE_VALLEY,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = rage(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    let army = s
        .find_on_battlefield_named(P0, "Goblin Army Token")
        .expect("a Goblin Army token");
    let chars = s.characteristics(army).unwrap();
    assert_eq!(chars.colors, vec![Color::Black]);
    assert!(chars.subtypes.iter().any(|t| t == "Goblin"));
    assert!(chars.subtypes.iter().any(|t| t == "Army"));
    assert_eq!((s.power(army), s.toughness(army)), (Some(2), Some(2)));

    let s = rage(&s);
    let armies = s
        .permanents()
        .filter(|o| o.card.name == "Goblin Army Token")
        .count();
    assert_eq!(armies, 1, "no second Army");
    assert_eq!(s.power(army), Some(4));
}

// ----- Helpers ----------------------------------------------------------------

/// The Goblin Army `player` controls.
fn army(s: &GameState, player: PlayerId) -> ObjectId {
    s.find_on_battlefield_named(player, "Goblin Army Token")
        .expect("a Goblin Army token")
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A triggered ability waiting for its targets gets them.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(s, P0, targets)
}

/// Targets player 1 with a triggered ability if it asks (a lone opponent
/// may be chosen automatically).
fn target_opponent(s: &GameState) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        target_trigger(s, vec![Target::Player(P1)])
    } else {
        s.clone()
    }
}

/// Player 0 kills `creature` with a Lightning Bolt (they need {R} in their
/// pool and the Bolt in hand).
fn bolt(s: &GameState, creature: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(creature)],
        Payment::from_pool(),
    ))
}

/// Passes priority until player 0 is asked for attackers, then attacks
/// player 1 with `attackers`.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

// ----- Along the Crooked Way --------------------------------------------------

/// "When this enchantment enters, return target creature card from your
/// graveyard to your hand." That card leaving the graveyard also triggers
/// "Whenever a creature card leaves your graveyard, amass Goblins 1."
#[test]
fn along_the_crooked_way_returns_a_creature_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[ALONG_THE_CROOKED_WAY])
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALONG_THE_CROOKED_WAY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_trigger(&s, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1, "the amass trigger");
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, army(&s, P0)), 1);
}

/// A noncreature card leaving the graveyard doesn't trigger it.
#[test]
fn along_the_crooked_way_ignores_noncreature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ALONG_THE_CROOKED_WAY])
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .hand(P0, &[GATHERING_OF_DARKNESS])
        .mana(P0, ManaType::Black, 4)
        .build();
    // Gathering of Darkness with no target: nothing leaves the graveyard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATHERING_OF_DARKNESS,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(plus_counters(&s, army(&s, P0)), 3);
}

/// "{1}{B}: Goblins and Orcs you control gain menace until end of turn."
#[test]
fn along_the_crooked_way_gives_goblins_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[ALONG_THE_CROOKED_WAY, FRONT_PORCH_SENTRIES, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let way = s.find_on_battlefield(P0, &ALONG_THE_CROOKED_WAY).unwrap();
    let goblin = s.find_on_battlefield(P0, &FRONT_PORCH_SENTRIES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            way,
            ability_index(&s, way, "gain menace"),
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(goblin, Keyword::Menace));
    assert!(!s.has_keyword(bear, Keyword::Menace));
}

// ----- Azog, Moria's Ruin -----------------------------------------------------

/// "Destroy up to one other target creature. Its controller amasses Goblins
/// X, where X is that creature's power": the power it had on the
/// battlefield; the opponent's creature, so no card is drawn.
#[test]
fn azog_destroys_and_its_controller_amasses_its_power() {
    let s = Scenario::new()
        .hand(P0, &[AZOG_MORIAS_RUIN, GIANT_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZOG_MORIAS_RUIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_trigger(&s, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(
        plus_counters(&s, army(&s, P1)),
        5,
        "the pumped Bear Cub's power"
    );
    assert!(
        s.find_on_battlefield_named(P0, "Goblin Army Token")
            .is_none()
    );
    assert!(s.player(P0).hand.is_empty(), "no card drawn");
}

/// "If you controlled that creature, draw a card."
#[test]
fn azog_draws_when_it_destroys_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[AZOG_MORIAS_RUIN])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZOG_MORIAS_RUIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_trigger(&s, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(plus_counters(&s, army(&s, P0)), 2);
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "drew a card");
}

// ----- Bilbo's Deadly Slice ---------------------------------------------------

/// "Destroy target creature."
#[test]
fn bilbos_deadly_slice_destroys_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[BILBOS_DEADLY_SLICE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BILBOS_DEADLY_SLICE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Crude Bent Blade -------------------------------------------------------

/// "When this Equipment enters, target opponent sacrifices a creature of
/// their choice."
#[test]
fn crude_bent_blade_makes_an_opponent_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[CRUDE_BENT_BLADE])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUDE_BENT_BLADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_opponent(&s));
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// "Equipped creature gets +2/+1. Equip {2}"
#[test]
fn crude_bent_blade_gives_plus_two_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUDE_BENT_BLADE, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let blade = s.find_on_battlefield(P0, &CRUDE_BENT_BLADE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
}

// ----- Desolation Prowler -----------------------------------------------------

/// "Pay 2 life: This creature gets +2/+2 until end of turn. Activate only
/// once each turn."
#[test]
fn desolation_prowler_pays_life_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DESOLATION_PROWLER])
        .build();
    let prowler = s.find_on_battlefield(P0, &DESOLATION_PROWLER).unwrap();
    let s = resolve_top(&activate(&s, P0, prowler, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(4), Some(4)));
    assert!(activate(&s, P0, prowler, 0, vec![], Payment::default()).is_err());
}

// ----- Down, Down to Goblin-town ----------------------------------------------

/// Chapter I: "Target opponent reveals their hand. You choose a nonland
/// card from it. That player discards that card."
#[test]
fn down_down_to_goblin_town_chapter_one_discards_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[DOWN_DOWN_TO_GOBLIN_TOWN])
        .hand(P1, &[FOREST, BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOWN_DOWN_TO_GOBLIN_TOWN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_opponent(&s));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the nonland cards");
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Chapter II: "Amass Goblins 1."
#[test]
fn down_down_to_goblin_town_chapter_two_amasses() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[DOWN_DOWN_TO_GOBLIN_TOWN])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, army(&g.s, P0)), 1);
}

/// Chapters III and IV: "Target opponent loses 1 life and you gain 1
/// life"; after IV the Saga is sacrificed (rule 715.4).
#[test]
fn down_down_to_goblin_town_chapters_three_and_four_drain() {
    for (extra_lore, sacrificed) in [(1, false), (2, true)] {
        let mut g = Game::from(
            Scenario::new()
                .battlefield(P0, &[DOWN_DOWN_TO_GOBLIN_TOWN])
                .counters(
                    P0,
                    &DOWN_DOWN_TO_GOBLIN_TOWN,
                    CounterKind::lore(),
                    extra_lore,
                )
                .step(Step::Draw),
        );
        g.pass();
        g.pass();
        g.s = target_opponent(&g.s);
        g.resolve_top();
        assert_eq!((g.life(P0), g.life(P1)), (21, 19));
        assert_eq!(
            g.s.find_on_battlefield(P0, &DOWN_DOWN_TO_GOBLIN_TOWN)
                .is_none(),
            sacrificed
        );
    }
}

// ----- Dreaded Bat-Cloud ------------------------------------------------------

/// "This spell costs {3} less to cast if a creature died this turn.
/// Flying, deathtouch"
#[test]
fn dreaded_bat_cloud_costs_less_after_a_death() {
    let base = Scenario::new()
        .hand(P0, &[DREADED_BAT_CLOUD])
        .mana(P0, ManaType::Black, 2);
    assert!(
        try_cast(
            &base.clone().build(),
            P0,
            &DREADED_BAT_CLOUD,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &base.creature_died_this_turn(true).build(),
        P0,
        &DREADED_BAT_CLOUD,
        vec![],
        Payment::from_pool(),
    ));
    let bat = s.find_on_battlefield(P0, &DREADED_BAT_CLOUD).unwrap();
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert!(s.has_keyword(bat, Keyword::Deathtouch));
}

// ----- Front Porch Sentries ---------------------------------------------------

/// "When this creature dies, target creature an opponent controls gets
/// -1/-1 until end of turn."
#[test]
fn front_porch_sentries_shrinks_an_opposing_creature_as_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FRONT_PORCH_SENTRIES])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sentries = s.find_on_battlefield(P0, &FRONT_PORCH_SENTRIES).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = bolt(&s, sentries);
    let s = resolve_top(&target_trigger(&s, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

// ----- Gathering of Darkness --------------------------------------------------

/// "Return up to one target creature card from your graveyard to your hand.
/// Amass Goblins 3."
#[test]
fn gathering_of_darkness_returns_a_creature_and_amasses_three() {
    let s = Scenario::new()
        .hand(P0, &[GATHERING_OF_DARKNESS])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATHERING_OF_DARKNESS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(plus_counters(&s, army(&s, P0)), 3);
}

// ----- Gnashing of Teeth ------------------------------------------------------

/// Mode one: "Target creature gets -5/-5 until end of turn. If that
/// creature would die this turn, exile it instead."
#[test]
fn gnashing_of_teeth_shrinks_and_exiles() {
    let s = Scenario::new()
        .hand(P0, &[GNASHING_OF_TEETH])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GNASHING_OF_TEETH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Mode two: "Creatures target player controls get -1/-1 until end of
/// turn."
#[test]
fn gnashing_of_teeth_shrinks_a_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GNASHING_OF_TEETH])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GNASHING_OF_TEETH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(mine), Some(2));
}

// ----- Gollum, Riddle Master --------------------------------------------------

/// Gollum enters having chosen `parity` (0 even, 1 odd); player 1 then has
/// priority with {R} and a Lightning Bolt (mana value 1).
fn gollum_riddle_master_with(parity: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[GOLLUM_RIDDLE_MASTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLLUM_RIDDLE_MASTER,
        vec![],
        Payment::from_pool(),
    ));
    enter_choice_for(&s, &GOLLUM_RIDDLE_MASTER);
    let s = option(&s, P0, parity);
    apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap()
}

/// "Whenever an opponent casts a spell with mana value of the chosen
/// quality, choose one that hasn't been chosen —": odd chosen, a Lightning
/// Bolt triggers it; each mode may be chosen only once.
#[test]
fn gollum_riddle_master_triggers_on_the_chosen_quality() {
    let s = gollum_riddle_master_with(1);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let Some(Decision::TriggerMode { available, .. }) = s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    assert_eq!(available, vec![0, 1, 2]);
    // "Each opponent loses 2 life and you gain 2 life."
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    let gollum = s.find_on_battlefield(P0, &GOLLUM_RIDDLE_MASTER).unwrap();
    assert_eq!(plus_counters(&s, gollum), 0);
}

/// Even chosen, a mana value 1 spell doesn't trigger it.
#[test]
fn gollum_riddle_master_ignores_the_other_quality() {
    let s = gollum_riddle_master_with(0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the Bolt");
}

// ----- Gollum, Silent Slinker // Meager Meal ---------------------------------

/// Meager Meal: "Put a +1/+1 counter on up to one target creature. Target
/// player gains 2 life." Then the card is on an adventure, and Gollum (a
/// 4/3 with menace) can be cast from exile.
#[test]
fn meager_meal_then_gollum_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[GOLLUM_SILENT_SLINKER_MEAGER_MEAL])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s
        .find_in_hand(P0, &GOLLUM_SILENT_SLINKER_MEAGER_MEAL)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bear), Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(s.player(P0).life, 22);
    let exiled = exiled(&s, &GOLLUM_SILENT_SLINKER_MEAGER_MEAL);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let gollum = s
        .find_on_battlefield(P0, &GOLLUM_SILENT_SLINKER_MEAGER_MEAL)
        .unwrap();
    assert_eq!((s.power(gollum), s.toughness(gollum)), (Some(4), Some(3)));
    assert!(s.has_keyword(gollum, Keyword::Menace));
}

/// With no creature chosen, the player still gains 2 life.
#[test]
fn meager_meal_without_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[GOLLUM_SILENT_SLINKER_MEAGER_MEAL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s
        .find_in_hand(P0, &GOLLUM_SILENT_SLINKER_MEAGER_MEAL)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Unchosen, Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 22);
}

// ----- Gollum the Abandoned ---------------------------------------------------

/// "When Gollum enters, exile up to one target card from an opponent's
/// graveyard. Each opponent loses 2 life."
#[test]
fn gollum_the_abandoned_exiles_a_card_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[GOLLUM_THE_ABANDONED])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLLUM_THE_ABANDONED,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_trigger(&s, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    assert_eq!(s.player(P1).life, 18);
}

/// "Gollum can't block."
#[test]
fn gollum_the_abandoned_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLLUM_THE_ABANDONED])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let gollum = s.find_on_battlefield(P0, &GOLLUM_THE_ABANDONED).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: gollum,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// "{2}, Sacrifice an artifact or creature: Return this card from your
/// graveyard to your hand. Activate only as a sorcery."
#[test]
fn gollum_the_abandoned_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GOLLUM_THE_ABANDONED])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let gollum = s.find_in_graveyard(P0, &GOLLUM_THE_ABANDONED).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(bear)];
    let s = resolve_top(&activate(&s, P0, gollum, 2, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &GOLLUM_THE_ABANDONED).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Great Fierce Bee -------------------------------------------------------

/// "Whenever one or more other creatures die, scry 1": once for two
/// creatures dying together.
#[test]
fn great_fierce_bee_scries_once_for_creatures_dying_together() {
    let s = Scenario::new()
        .hand(P0, &[GNASHING_OF_TEETH])
        .battlefield(P0, &[GREAT_FIERCE_BEE])
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .library(P0, &[SWAMP, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bee = s.find_on_battlefield(P0, &GREAT_FIERCE_BEE).unwrap();
    assert!(s.has_keyword(bee, Keyword::Flying));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &GNASHING_OF_TEETH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.stack.len(), 1, "one scry trigger");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { .. },
        ..
    }) = s.pending
    else {
        panic!("expected a scry, got {:?}", s.pending);
    };
}

// ----- Great Ugly-Looking Goblin // Clap! Snap! -------------------------------

/// "Each creature you control with a +1/+1 counter on it has menace."
#[test]
fn great_ugly_looking_goblin_gives_countered_creatures_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP, BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(lions, Keyword::Menace));
    assert!(!s.has_keyword(angel, Keyword::Menace));
}

/// Clap! Snap!: "Amass Goblins 2." The Army's counters give it menace once
/// the Goblin is cast from exile.
#[test]
fn clap_snap_amasses_two() {
    let s = Scenario::new()
        .hand(P0, &[GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP])
        .mana(P0, ManaType::Black, 8)
        .build();
    let card = s
        .find_in_hand(P0, &GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let army = army(&s, P0);
    assert_eq!(plus_counters(&s, army), 2);
    assert!(!s.has_keyword(army, Keyword::Menace));
    let exiled = exiled(&s, &GREAT_UGLY_LOOKING_GOBLIN_CLAP_SNAP);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(army, Keyword::Menace));
}

// ----- Head of the Hunt -------------------------------------------------------

/// "If a creature an opponent controls would die, exile it instead. When
/// you do, create a 2/2 green Wolf creature token." Yours still die.
#[test]
fn head_of_the_hunt_exiles_dying_opposing_creatures_for_wolves() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[HEAD_OF_THE_HUNT, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let head = s.find_on_battlefield(P0, &HEAD_OF_THE_HUNT).unwrap();
    assert!(s.has_keyword(head, Keyword::Flash));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = bolt(&s, bear);
    exiled(&s, &BEAR_CUB);
    assert_eq!(s.stack.len(), 1, "the reflexive trigger");
    let s = resolve_top(&s);
    let wolf = s
        .find_on_battlefield_named(P0, "Wolf Token")
        .expect("a Wolf");
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(2), Some(2)));
    let s = bolt(&s, lions);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty());
}

// ----- The Master of Lake-town ------------------------------------------------

/// "Whenever a player loses life, that player mills that many cards."
#[test]
fn the_master_of_lake_town_mills_life_lost() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_MASTER_OF_LAKE_TOWN])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Red, 1)
        .build();
    let master = s.find_on_battlefield(P0, &THE_MASTER_OF_LAKE_TOWN).unwrap();
    assert!(s.has_keyword(master, Keyword::Deathtouch));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// "When The Master of Lake-town dies, draw a card for each graveyard with
/// seven or more cards in it": its own card counts toward its owner's.
#[test]
fn the_master_of_lake_town_draws_for_full_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_MASTER_OF_LAKE_TOWN])
        .graveyard(P0, &[SWAMP; 5])
        .graveyard(P1, &[FOREST; 7])
        .library(P0, &[SWAMP; 3])
        .mana(P0, ManaType::Red, 1)
        .build();
    let master = s.find_on_battlefield(P0, &THE_MASTER_OF_LAKE_TOWN).unwrap();
    // Five Swamps, the Bolt and the Master: seven.
    let s = bolt(&s, master);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Nighthowl Pursuer / Ravening Warg --------------------------------------

/// Ferocious: "Whenever this creature attacks while you control a creature
/// with power 4 or greater, this creature gets +2/+2 until end of turn."
#[test]
fn nighthowl_pursuer_ferocious_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTHOWL_PURSUER, SERRA_ANGEL])
        .build();
    let pursuer = s.find_on_battlefield(P0, &NIGHTHOWL_PURSUER).unwrap();
    assert!(s.has_keyword(pursuer, Keyword::Menace));
    let s = resolve_top(&attack_with(&s, &[pursuer]));
    assert_eq!((s.power(pursuer), s.toughness(pursuer)), (Some(3), Some(3)));

    let s = Scenario::new()
        .battlefield(P0, &[NIGHTHOWL_PURSUER, BEAR_CUB])
        .build();
    let pursuer = s.find_on_battlefield(P0, &NIGHTHOWL_PURSUER).unwrap();
    let s = attack_with(&s, &[pursuer]);
    assert!(s.stack.is_empty(), "no creature with power 4 or greater");
}

/// Ferocious: "... you gain 2 life."
#[test]
fn ravening_warg_ferocious_life() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENING_WARG, SERRA_ANGEL])
        .build();
    let warg = s.find_on_battlefield(P0, &RAVENING_WARG).unwrap();
    assert!(s.has_keyword(warg, Keyword::Deathtouch));
    let s = resolve_top(&attack_with(&s, &[warg]));
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new().battlefield(P0, &[RAVENING_WARG]).build();
    let warg = s.find_on_battlefield(P0, &RAVENING_WARG).unwrap();
    assert!(attack_with(&s, &[warg]).stack.is_empty());
}

// ----- Reverent Howl ----------------------------------------------------------

/// "Target player draws two cards and loses 2 life." / "Target creature
/// gets +2/+2 and gains lifelink until end of turn."
#[test]
fn reverent_howl_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[REVERENT_HOWL])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &REVERENT_HOWL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s1.player(P0).hand.len(), 2);
    assert_eq!(s1.player(P0).life, 18);
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &REVERENT_HOWL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((s2.power(bear), s2.toughness(bear)), (Some(4), Some(4)));
    assert!(s2.has_keyword(bear, Keyword::Lifelink));
}

// ----- Rhovanion Rampager -----------------------------------------------------

/// "Whenever this creature attacks, you may sacrifice another creature. If
/// you do, put a number of +1/+1 counters on this creature equal to the
/// sacrificed creature's power."
#[test]
fn rhovanion_rampager_eats_a_creature_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[RHOVANION_RAMPAGER, SERRA_ANGEL])
        .build();
    let rampager = s.find_on_battlefield(P0, &RHOVANION_RAMPAGER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack_with(&s, &[rampager]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![angel], "another creature");
    let declined = choose(&s, P0, vec![]);
    assert_eq!(plus_counters(&declined, rampager), 0);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(plus_counters(&s, rampager), 4);
}

/// "When this creature dies, amass Goblins X, where X is this creature's
/// power."
#[test]
fn rhovanion_rampager_amasses_its_power_as_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RHOVANION_RAMPAGER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rampager = s.find_on_battlefield(P0, &RHOVANION_RAMPAGER).unwrap();
    let s = resolve_top(&bolt(&s, rampager));
    assert_eq!(plus_counters(&s, army(&s, P0)), 3);
}

// ----- The Sackville-Bagginses ------------------------------------------------

/// "When The Sackville-Bagginses enter, you may sacrifice another creature
/// or artifact. If you do, draw a card and create a Treasure token." A
/// Treasure sacrificed is a token: "Whenever you sacrifice a token, target
/// opponent loses 1 life."
#[test]
fn the_sackville_bagginses_sacrifice_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[THE_SACKVILLE_BAGGINSES])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SACKVILLE_BAGGINSES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![treasure]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "drew a card");
    assert!(
        s.find_on_battlefield_named(P0, "Treasure Token").is_some(),
        "a new Treasure"
    );
    let s = resolve_top(&target_opponent(&s));
    assert_eq!(s.player(P1).life, 19);
}

/// Sacrificing a nontoken doesn't trigger the second ability.
#[test]
fn the_sackville_bagginses_nontoken_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[THE_SACKVILLE_BAGGINSES])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SACKVILLE_BAGGINSES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![bear]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Stir Up Trouble --------------------------------------------------------

/// "As an additional cost to cast this spell, sacrifice an artifact or
/// creature or pay {4}. Destroy target creature."
#[test]
fn stir_up_trouble_sacrifice_or_pay() {
    let s = Scenario::new()
        .hand(P0, &[STIR_UP_TROUBLE])
        .battlefield(P0, &[SWAMP; 5])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut payment = Payment::tap(&swamps[..1]);
    payment.additional = vec![AdditionalCost::Sacrifice(bear)];
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &STIR_UP_TROUBLE,
        vec![Target::Object(angel)],
        payment,
    ));
    assert!(s1.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s1.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        try_cast(
            &s,
            P0,
            &STIR_UP_TROUBLE,
            vec![Target::Object(angel)],
            Payment::tap(&swamps[..1])
        )
        .is_err()
    );
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &STIR_UP_TROUBLE,
        vec![Target::Object(angel)],
        Payment::tap(&swamps),
    ));
    assert!(s2.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s2.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Stony-Voiced Goblins ---------------------------------------------------

/// "When this creature enters, each opponent discards a card."
#[test]
fn stony_voiced_goblins_makes_opponents_discard() {
    let s = Scenario::new()
        .hand(P0, &[STONY_VOICED_GOBLINS])
        .hand(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STONY_VOICED_GOBLINS,
        vec![],
        Payment::from_pool(),
    )));
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Supper for Spiders -----------------------------------------------------

/// "Put onto the battlefield under your control all creature cards in your
/// opponents' graveyards that were put there from the battlefield this
/// turn. They are Food artifacts with '{2}, {T}, Sacrifice this artifact:
/// You gain 3 life.'"
#[test]
fn supper_for_spiders_turns_dead_creatures_into_food() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SUPPER_FOR_SPIDERS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt(&s, bear);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPPER_FOR_SPIDERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "already there"
    );
    let food = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("under your control");
    let chars = s.characteristics(food).unwrap();
    assert_eq!(chars.types, vec![CardType::Artifact]);
    assert_eq!(chars.subtypes, vec!["Food".to_string()]);
    assert_eq!(s.power(food), None);
    let s = resolve_top(&activate(&s, P0, food, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "its owner's graveyard"
    );
}
