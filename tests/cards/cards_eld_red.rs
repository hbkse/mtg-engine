//! Throne of Eldraine (ELD) red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Irencrag Feat: "Add seven {R}. You can cast only one more spell this
/// turn." (Its rulings: however many spells were cast before it.)
#[test]
fn irencrag_feat_adds_seven_red_and_allows_one_more_spell() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, IRENCRAG_FEAT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &IRENCRAG_FEAT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.total(), 7);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "only one more spell"
    );
}

// ---------------------------------------------------------------------------
// helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Answers a pending trigger-target choice with `target`, if one is asked.
fn pick(s: &GameState, target: ObjectId) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![Target::Object(target)])
    } else {
        s.clone()
    }
}

// ---------------------------------------------------------------------------
// Barge In

/// "Target attacking creature gets +2/+2 until end of turn. Each attacking
/// non-Human creature gains trample until end of turn."
#[test]
fn barge_in_pumps_one_attacker_and_tramples_the_non_humans() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, YOUTHFUL_KNIGHT, SAVANNAH_LIONS])
        .hand(P0, &[BARGE_IN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bears, knight], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &BARGE_IN,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = cast_settle(&s, &BARGE_IN, vec![Target::Object(knight)]);
    assert_eq!(s.power(knight), Some(4));
    assert!(!s.has_keyword(knight, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(bears), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

// ---------------------------------------------------------------------------
// Bloodhaze Wolverine, Irencrag Pyromancer, Mad Ratter: the second draw

fn two_draws(extra: &[OracleId], card_on_battlefield: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, card_on_battlefield)
        .hand(P0, &[FOREBODING_FRUIT])
        .hand(P0, extra)
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 3)
        .build()
}

/// "Whenever you draw your second card each turn, this creature gets +1/+1
/// and gains first strike until end of turn."
#[test]
fn bloodhaze_wolverine_grows_on_the_second_draw_only() {
    let s = two_draws(&[], &[BLOODHAZE_WOLVERINE]);
    let wolverine = s.find_on_battlefield(P0, &BLOODHAZE_WOLVERINE).unwrap();
    let s = cast_settle(&s, &FOREBODING_FRUIT, vec![Target::Player(P0)]);
    assert_eq!(s.power(wolverine), Some(3));
    assert_eq!(s.toughness(wolverine), Some(2));
    assert!(s.has_keyword(wolverine, Keyword::FirstStrike));
}

#[test]
fn bloodhaze_wolverine_ignores_a_single_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODHAZE_WOLVERINE])
        .hand(P0, &[OPT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wolverine = s.find_on_battlefield(P0, &BLOODHAZE_WOLVERINE).unwrap();
    let s = settle(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = settle(&s);
    assert_eq!(s.power(wolverine), Some(2));
}

/// "Whenever you draw your second card each turn, this creature deals 3
/// damage to any target."
#[test]
fn irencrag_pyromancer_deals_three_on_the_second_draw() {
    let s = two_draws(&[], &[IRENCRAG_PYROMANCER]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOREBODING_FRUIT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// "Whenever you draw your second card each turn, create two 1/1 black Rat
/// creature tokens."
#[test]
fn mad_ratter_makes_two_rats_on_the_second_draw() {
    let s = two_draws(&[], &[MAD_RATTER]);
    let s = cast_settle(&s, &FOREBODING_FRUIT, vec![Target::Player(P0)]);
    assert_eq!(count_named(&s, P0, "Rat Token"), 2);
}

#[test]
fn mad_ratter_ignores_the_opponents_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[MAD_RATTER])
        .hand(P0, &[FOREBODING_FRUIT])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_settle(&s, &FOREBODING_FRUIT, vec![Target::Player(P1)]);
    assert_eq!(count_named(&s, P0, "Rat Token"), 0);
}

// ---------------------------------------------------------------------------
// Blow Your House Down

/// "Up to three target creatures can't block this turn. Destroy any of them
/// that are Walls."
#[test]
fn blow_your_house_down_stops_blocks_and_destroys_walls() {
    let s = Scenario::new()
        .hand(P0, &[BLOW_YOUR_HOUSE_DOWN])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BRIMSTONE_TREBUCHET])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let wall = s.find_on_battlefield(P1, &BRIMSTONE_TREBUCHET).unwrap();
    let angel = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast_settle(
        &s,
        &BLOW_YOUR_HOUSE_DOWN,
        vec![Target::Object(bears), Target::Object(wall)],
    );
    assert!(s.find_on_battlefield(P1, &BRIMSTONE_TREBUCHET).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: angel,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bears).is_err(), "targeted: can't block");
    assert!(try_block(lions).is_ok(), "untargeted: can block");
}

// ---------------------------------------------------------------------------
// Bonecrusher Giant // Stomp

/// "Whenever this creature becomes the target of a spell, this creature
/// deals 2 damage to that spell's controller."
#[test]
fn bonecrusher_giant_hurts_whoever_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BONECRUSHER_GIANT_STOMP])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// "Stomp: Damage can't be prevented this turn. Stomp deals 2 damage to any
/// target." Then the Giant can be cast from exile.
#[test]
fn stomp_deals_two_and_the_giant_is_castable_after() {
    let s = Scenario::new()
        .hand(P0, &[BONECRUSHER_GIANT_STOMP])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = settle(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    let on_adventure = exiled(&s, &BONECRUSHER_GIANT_STOMP);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &BONECRUSHER_GIANT_STOMP)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Brimstone Trebuchet

#[test]
fn brimstone_trebuchet_pings_and_untaps_for_a_knight() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIMSTONE_TREBUCHET])
        .hand(P0, &[EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let trebuchet = s.find_on_battlefield(P0, &BRIMSTONE_TREBUCHET).unwrap();
    let index = ability_index(&s, trebuchet, "1 damage");
    let s = settle(&activate(&s, P0, trebuchet, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(trebuchet).unwrap().tapped);
    // A non-Knight doesn't untap it.
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert!(s.object(trebuchet).unwrap().tapped);
    let s = cast_settle(&s, &EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY, vec![]);
    assert!(!s.object(trebuchet).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Burning-Yard Trainer

/// "When this creature enters, another target Knight you control gets +2/+2
/// and gains trample and haste until end of turn."
#[test]
fn burning_yard_trainer_pumps_another_knight() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_YARD_TRAINER])
        .battlefield(P0, &[YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let trainer_card = s.find_in_hand(P0, &BURNING_YARD_TRAINER).unwrap();
    let _ = trainer_card;
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_YARD_TRAINER,
        vec![],
        Payment::from_pool(),
    ));
    let trainer = s.find_on_battlefield(P0, &BURNING_YARD_TRAINER).unwrap();
    for bad in [bears, trainer] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&pick(&s, knight));
    assert_eq!(s.power(knight), Some(4));
    assert!(s.has_keyword(knight, Keyword::Trample));
    assert!(s.has_keyword(knight, Keyword::Haste));
    assert_eq!(s.power(bears), Some(2));
}

// ---------------------------------------------------------------------------
// Claim the Firstborn

/// "Gain control of target creature with mana value 3 or less until end of
/// turn. Untap that creature. It gains haste until end of turn."
#[test]
fn claim_the_firstborn_steals_a_cheap_creature_for_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[CLAIM_THE_FIRSTBORN])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CLAIM_THE_FIRSTBORN,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = cast_settle(&s, &CLAIM_THE_FIRSTBORN, vec![Target::Object(bears)]);
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(mine).unwrap().tapped);
    assert!(s.has_keyword(mine, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Crystal Slipper

#[test]
fn crystal_slipper_gives_plus_one_power_and_haste_and_equips_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTAL_SLIPPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let slipper = s.find_on_battlefield(P0, &CRYSTAL_SLIPPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, slipper, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            slipper,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(2));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

// ---------------------------------------------------------------------------
// Embercleave

/// "Flash. This spell costs {1} less to cast for each attacking creature you
/// control. When Embercleave enters, attach it to target creature you
/// control. Equipped creature gets +1/+1 and has double strike and trample."
#[test]
fn embercleave_is_cheaper_per_attacker_and_attaches_on_entering() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[EMBERCLEAVE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(&s, P0, &EMBERCLEAVE, vec![], Payment::from_pool()).is_err(),
        "no attackers: six mana"
    );
    let s = attack(&s, P0, &[bears, lions], P1);
    let s = resolve_top(&cast(&s, P0, &EMBERCLEAVE, vec![], Payment::from_pool()));
    let s = settle(&pick(&s, bears));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::DoubleStrike));
}

// ---------------------------------------------------------------------------
// Embereth Paladin

#[test]
fn embereth_paladin_adamant_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[EMBERETH_PALADIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_settle(&s, &EMBERETH_PALADIN, vec![]);
    let paladin = s.find_on_battlefield(P0, &EMBERETH_PALADIN).unwrap();
    assert_eq!(plus_counters(&s, paladin), 1);
    assert_eq!(s.power(paladin), Some(5));
    assert!(s.has_keyword(paladin, Keyword::Haste));
}

#[test]
fn embereth_paladin_without_adamant_has_no_counter() {
    let s = Scenario::new()
        .hand(P0, &[EMBERETH_PALADIN])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settle(&s, &EMBERETH_PALADIN, vec![]);
    let paladin = s.find_on_battlefield(P0, &EMBERETH_PALADIN).unwrap();
    assert_eq!(plus_counters(&s, paladin), 0);
    assert_eq!(s.power(paladin), Some(4));
}

// ---------------------------------------------------------------------------
// Embereth Shieldbreaker // Battle Display

/// "Battle Display: Destroy target artifact." A nonartifact isn't a legal
/// target; the Knight can be cast later.
#[test]
fn battle_display_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY])
        .battlefield(P1, &[HERALDIC_BANNER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let banner = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY)
        .unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(banner)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HERALDIC_BANNER).is_none());
    let on_adventure = exiled(&s, &EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY);
    let s = settle(&cast_from(&s, P0, on_adventure, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY)
            .is_some()
    );
}

// ---------------------------------------------------------------------------
// Ferocity of the Wilds

/// "Attacking non-Human creatures you control get +1/+0 and have trample."
#[test]
fn ferocity_of_the_wilds_boosts_attacking_non_humans_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                FEROCITY_OF_THE_WILDS,
                GRIZZLY_BEARS,
                YOUTHFUL_KNIGHT,
                SAVANNAH_LIONS,
            ],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bears), Some(2), "not attacking yet");
    let s = attack(&s, P0, &[bears, knight], P1);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(knight), Some(2));
    assert!(!s.has_keyword(knight, Keyword::Trample));
    assert_eq!(s.power(lions), Some(2));
}

// ---------------------------------------------------------------------------
// Fervent Champion

/// "Whenever this creature attacks, another target attacking Knight you
/// control gets +1/+0 until end of turn."
#[test]
fn fervent_champion_pumps_another_attacking_knight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FERVENT_CHAMPION, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .build();
    let champion = s.find_on_battlefield(P0, &FERVENT_CHAMPION).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[champion, knight, bears], P1);
    let s = settle(&pick(&s, knight));
    assert_eq!(s.power(knight), Some(3));
    assert_eq!(s.power(champion), Some(1));
    assert_eq!(s.power(bears), Some(2));
}

/// "Equip abilities you activate that target this creature cost {3} less to
/// activate."
#[test]
fn fervent_champion_makes_equipping_it_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[FERVENT_CHAMPION, GIANTS_SKEWER, GRIZZLY_BEARS])
        .build();
    let champion = s.find_on_battlefield(P0, &FERVENT_CHAMPION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let skewer = s.find_on_battlefield(P0, &GIANTS_SKEWER).unwrap();
    let index = ability_index(&s, skewer, "Equip");
    assert!(
        activate(
            &s,
            P0,
            skewer,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "equip {{3}} for another creature"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            skewer,
            index,
            vec![Target::Object(champion)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(champion), Some(3));
}

// ---------------------------------------------------------------------------
// Fires of Invention

/// "You can cast spells only during your turn and you can cast no more than
/// two spells each turn."
#[test]
fn fires_of_invention_limits_casting() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRES_OF_INVENTION])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a third spell"
    );
}

#[test]
fn fires_of_invention_forbids_casting_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIRES_OF_INVENTION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = pass_priority_to(&s, P0);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "You may cast spells with mana value less than or equal to the number of
/// lands you control without paying their mana costs."
#[test]
fn fires_of_invention_casts_cheap_spells_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRES_OF_INVENTION, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, BAKE_INTO_A_PIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BAKE_INTO_A_PIE,
            vec![Target::Object(bears)],
            free()
        )
        .is_err(),
        "mana value 4 with three lands"
    );
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Passes priority so that `player` has it on the opponent's turn.
fn pass_priority_to(s: &GameState, player: PlayerId) -> GameState {
    let mut s = s.clone();
    for _ in 0..4 {
        if s.priority == Some(player) {
            return s;
        }
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

// ---------------------------------------------------------------------------
// Joust

/// "The creature you control gets +2/+1 until end of turn if it's a Knight.
/// Then those creatures fight each other."
#[test]
fn joust_pumps_a_knight_before_the_fight() {
    let s = Scenario::new()
        .hand(P0, &[JOUST])
        .battlefield(P0, &[LOST_LEGION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let knight = s.find_on_battlefield(P0, &LOST_LEGION).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(
        &s,
        &JOUST,
        vec![Target::Object(knight), Target::Object(bears)],
    );
    assert_eq!(s.power(knight), Some(4));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_some());
}

#[test]
fn joust_does_not_pump_a_non_knight() {
    let s = Scenario::new()
        .hand(P0, &[JOUST])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &JOUST,
            vec![Target::Object(theirs), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "targets in the wrong order"
    );
    let s = cast_settle(
        &s,
        &JOUST,
        vec![Target::Object(mine), Target::Object(theirs)],
    );
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.object(mine).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

// ---------------------------------------------------------------------------
// Merchant of the Vale // Haggle

/// "{2}{R}, Discard a card: Draw a card."
#[test]
fn merchant_of_the_vale_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCHANT_OF_THE_VALE_HAGGLE])
        .hand(P0, &[ISLAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let merchant = s
        .find_on_battlefield(P0, &MERCHANT_OF_THE_VALE_HAGGLE)
        .unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let index = ability_index(&s, merchant, "Discard a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, merchant, index, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Haggle: You may discard a card. If you do, draw a card."
#[test]
fn haggle_discards_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_OF_THE_VALE_HAGGLE, ISLAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &MERCHANT_OF_THE_VALE_HAGGLE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn haggle_may_be_declined() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_OF_THE_VALE_HAGGLE, ISLAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &MERCHANT_OF_THE_VALE_HAGGLE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// With nothing to discard there is no card to draw.
#[test]
fn haggle_with_an_empty_hand_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_OF_THE_VALE_HAGGLE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &MERCHANT_OF_THE_VALE_HAGGLE).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Ogre Errant: "Whenever this creature attacks, another target attacking
/// Knight gains menace until end of turn."
#[test]
fn ogre_errant_gives_another_attacking_knight_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_ERRANT, YOUTHFUL_KNIGHT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let ogre = s.find_on_battlefield(P0, &OGRE_ERRANT).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[ogre, knight, cub], P1);
    assert!(refused_targets(&s, vec![Target::Object(ogre)]), "another");
    assert!(refused_targets(&s, vec![Target::Object(cub)]), "a Knight");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(knight)]));
    assert!(s.has_keyword(knight, Keyword::Menace));
    assert!(!s.has_keyword(ogre, Keyword::Menace));
}

#[test]
fn ogre_errant_only_targets_attacking_knights() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_ERRANT, YOUTHFUL_KNIGHT])
        .step(Step::DeclareAttackers)
        .build();
    let ogre = s.find_on_battlefield(P0, &OGRE_ERRANT).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let s = attack(&s, P0, &[ogre], P1);
    // The Knight isn't attacking: no target, the trigger is removed.
    assert!(
        s.stack.is_empty(),
        "no legal target: the trigger is removed"
    );
    assert!(!s.has_keyword(knight, Keyword::Menace));
}

/// Opportunistic Dragon: "When this creature enters, choose target Human or
/// artifact an opponent controls. For as long as this creature remains on the
/// battlefield, gain control of that permanent, it loses all abilities, and it
/// can't attack or block."
#[test]
fn opportunistic_dragon_steals_a_human_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[OPPORTUNISTIC_DRAGON, LIGHTNING_BOLT])
        .battlefield(P1, &[CHARMING_PRINCE, SOL_RING, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let prince = s.find_on_battlefield(P1, &CHARMING_PRINCE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPPORTUNISTIC_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, vec![Target::Object(cub)]), "no Human");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(prince)]));
    assert_eq!(s.object(prince).unwrap().controller, P0);
    assert!(s.characteristics(prince).unwrap().abilities.is_empty());
    // It can't attack or block: it isn't offered as an attacker.
    let dragon = s.find_on_battlefield(P0, &OPPORTUNISTIC_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &OPPORTUNISTIC_DRAGON).is_none());
    assert_eq!(
        s.object(prince).unwrap().controller,
        P1,
        "control returns when the Dragon leaves"
    );
    assert!(!s.characteristics(prince).unwrap().abilities.is_empty());
}

#[test]
fn opportunistic_dragon_steals_an_artifact_and_the_stolen_permanent_cant_attack() {
    let s = Scenario::new()
        .hand(P0, &[OPPORTUNISTIC_DRAGON])
        .battlefield(P1, &[CLOCKWORK_SERVANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let servant = s.find_on_battlefield(P1, &CLOCKWORK_SERVANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPPORTUNISTIC_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(servant)]));
    assert_eq!(s.object(servant).unwrap().controller, P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attempt = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: servant,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(attempt.is_err(), "can't attack");
}

/// Redcap Melee: "Redcap Melee deals 4 damage to target creature or
/// planeswalker. If a nonred permanent is dealt damage this way, you
/// sacrifice a land."
#[test]
fn redcap_melee_costs_a_land_only_against_a_nonred_permanent() {
    for (victim, sacrifices) in [(BEAR_CUB, true), (RAGING_REDCAP, false)] {
        let s = Scenario::new()
            .hand(P0, &[REDCAP_MELEE])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .battlefield(P1, std::slice::from_ref(&victim))
            .mana(P0, ManaType::Red, 1)
            .build();
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &REDCAP_MELEE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        if sacrifices {
            // The choice comes mid-resolution, before state-based actions.
            let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN)[0];
            let s = choose(&s, P0, vec![mountain]);
            assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 1);
            assert!(s.find_on_battlefield(P1, &victim).is_none(), "4 damage");
        } else {
            assert!(s.find_on_battlefield(P1, &victim).is_none(), "4 damage");
            assert!(s.pending.is_none());
            assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 2);
        }
    }
}

#[test]
fn redcap_melee_hits_only_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[REDCAP_MELEE])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REDCAP_MELEE,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Redcap Raiders: "Whenever this creature attacks, you may tap an untapped
/// non-Human creature you control. If you do, this creature gets +1/+1 and
/// gains trample until end of turn."
#[test]
fn redcap_raiders_taps_a_non_human_for_plus_one_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[REDCAP_RAIDERS, BEAR_CUB, CHARMING_PRINCE])
        .step(Step::DeclareAttackers)
        .build();
    let raiders = s.find_on_battlefield(P0, &REDCAP_RAIDERS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let prince = s.find_on_battlefield(P0, &CHARMING_PRINCE).unwrap();
    let s = attack(&s, P0, &[raiders], P1);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.power(raiders), Some(3));
    assert!(!declined.has_keyword(raiders, Keyword::Trample));
    // The Human isn't a candidate: the only one left is chosen.
    let s = option(&s, P0, 1);
    assert!(!s.object(prince).unwrap().tapped);
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!((s.power(raiders), s.toughness(raiders)), (Some(4), Some(3)));
    assert!(s.has_keyword(raiders, Keyword::Trample));
}

#[test]
fn redcap_raiders_does_nothing_with_only_humans_to_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[REDCAP_RAIDERS, CHARMING_PRINCE])
        .step(Step::DeclareAttackers)
        .build();
    let raiders = s.find_on_battlefield(P0, &REDCAP_RAIDERS).unwrap();
    let s = attack(&s, P0, &[raiders], P1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.power(raiders), Some(3));
}

/// Rimrock Knight: "This creature can't block." Boulder Rush: "Target
/// creature gets +2/+0 until end of turn."
#[test]
fn rimrock_knight_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[RIMROCK_KNIGHT_BOULDER_RUSH])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let knight = s
        .find_on_battlefield(P1, &RIMROCK_KNIGHT_BOULDER_RUSH)
        .unwrap();
    assert_eq!(s.power(knight), Some(3));
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: knight,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

#[test]
fn boulder_rush_gives_plus_two_power() {
    let s = Scenario::new()
        .hand(P0, &[RIMROCK_KNIGHT_BOULDER_RUSH])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &RIMROCK_KNIGHT_BOULDER_RUSH).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(2)));
    let knight = exiled(&s, &RIMROCK_KNIGHT_BOULDER_RUSH);
    assert_eq!(s.object(knight).unwrap().on_adventure, Some(P0));
}

/// Robber of the Rich: "Reach, haste. Whenever this creature attacks, if
/// defending player has more cards in hand than you, exile the top card of
/// their library. During any turn you attacked with a Rogue, you may cast
/// that card and you may spend mana as though it were mana of any color."
#[test]
fn robber_of_the_rich_steals_the_top_card_and_lets_you_cast_it_with_any_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ROBBER_OF_THE_RICH])
        .unknown_hand(P1, 3)
        .library(P1, &[LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .step(Step::DeclareAttackers)
        .build();
    let robber = s.find_on_battlefield(P0, &ROBBER_OF_THE_RICH).unwrap();
    assert!(s.has_keyword(robber, Keyword::Reach));
    assert!(s.has_keyword(robber, Keyword::Haste));
    let s = attack(&s, P0, &[robber], P1);
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P1).library.len(), 1);
    // {R} paid with blue mana.
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn robber_of_the_rich_needs_the_defender_to_hold_more_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ROBBER_OF_THE_RICH])
        .unknown_hand(P1, 2)
        .unknown_hand(P0, 2)
        .library(P1, &[BEAR_CUB, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let robber = s.find_on_battlefield(P0, &ROBBER_OF_THE_RICH).unwrap();
    let s = attack(&s, P0, &[robber], P1);
    assert!(s.stack.is_empty(), "equal hands: no trigger");
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Searing Barrage: "Searing Barrage deals 5 damage to target creature.
/// Adamant — If at least three red mana was spent to cast this spell, it deals
/// 3 damage to that creature's controller."
#[test]
fn searing_barrage_hits_the_controller_only_with_adamant() {
    for (red, other, life) in [(3, 2, 17), (2, 3, 20)] {
        let s = Scenario::new()
            .hand(P0, &[SEARING_BARRAGE])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Blue, other)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SEARING_BARRAGE,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
        assert_eq!(s.player(P1).life, life, "{red} red");
    }
}

/// Seven Dwarves: "+1/+1 for each other creature named Seven Dwarves you
/// control."
#[test]
fn seven_dwarves_grow_with_each_other_dwarf_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVEN_DWARVES, SEVEN_DWARVES, SEVEN_DWARVES])
        .battlefield(P1, &[SEVEN_DWARVES])
        .build();
    let dwarves = s.find_all_on_battlefield(P0, &SEVEN_DWARVES);
    assert_eq!(s.power(dwarves[0]), Some(4));
    assert_eq!(s.toughness(dwarves[0]), Some(4));
    let theirs = s.find_on_battlefield(P1, &SEVEN_DWARVES).unwrap();
    assert_eq!(s.power(theirs), Some(2), "your opponents' don't count");
}

/// Skullknocker Ogre: "Whenever this creature deals damage to an opponent,
/// that player discards a card at random. If the player does, they draw a
/// card."
#[test]
fn skullknocker_ogre_makes_the_opponent_discard_at_random_then_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULLKNOCKER_OGRE])
        .hand(P1, &[BEAR_CUB, ISLAND])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let ogre = s.find_on_battlefield(P0, &SKULLKNOCKER_OGRE).unwrap();
    let s = attack(&s, P0, &[ogre], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 1, "one discarded");
    assert_eq!(s.player(P1).hand.len(), 2, "and one drawn");
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn skullknocker_ogre_draws_nothing_when_there_is_nothing_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULLKNOCKER_OGRE])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let ogre = s.find_on_battlefield(P0, &SKULLKNOCKER_OGRE).unwrap();
    let s = attack(&s, P0, &[ogre], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Slaying Fire: "Slaying Fire deals 3 damage to any target. Adamant — If at
/// least three red mana was spent to cast this spell, it deals 4 damage
/// instead."
#[test]
fn slaying_fire_deals_three_or_four_with_adamant() {
    for (red, other, life) in [(3, 0, 16), (2, 1, 17)] {
        let s = Scenario::new()
            .hand(P0, &[SLAYING_FIRE])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Green, other)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SLAYING_FIRE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, life, "{red} red");
    }
}

/// Sundering Stroke: "7 damage divided as you choose among one, two, or three
/// targets. If at least seven red mana was spent to cast this spell, instead
/// it deals 7 damage to each of those permanents and/or players."
#[test]
fn sundering_stroke_divides_seven_damage() {
    let s = Scenario::new()
        .hand(P0, &[SUNDERING_STROKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut targets = vec![Target::Player(P1); 3];
    targets.extend(vec![Target::Object(angel); 4]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNDERING_STROKE,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn sundering_stroke_with_seven_red_mana_deals_seven_to_each_target() {
    let s = Scenario::new()
        .hand(P0, &[SUNDERING_STROKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut targets = vec![Target::Player(P1); 3];
    targets.extend(vec![Target::Object(angel); 4]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNDERING_STROKE,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Syr Carah, the Bold: "Whenever Syr Carah or an instant or sorcery spell
/// you control deals damage to a player, exile the top card of your library.
/// You may play that card this turn. {T}: Syr Carah deals 1 damage to any
/// target."
#[test]
fn syr_carah_pings_and_exiles_a_card_when_she_damages_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_CARAH_THE_BOLD])
        .library(P0, &[ISLAND, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let carah = s.find_on_battlefield(P0, &SYR_CARAH_THE_BOLD).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, carah, "1 damage");
    // At a creature: no trigger.
    let on_cub = resolve_top(
        &activate(
            &s,
            P0,
            carah,
            index,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(on_cub.stack.is_empty());
    assert_eq!(on_cub.object(cub).unwrap().damage, 1);
    // At a player: exile the top card, which may be played.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            carah,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    let island = exiled(&s, &ISLAND);
    let s = play_land_from(&s, P0, island);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

fn play_land_from(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    act(s, GameAction::play_land(player, card).build())
}

#[test]
fn syr_carah_triggers_for_your_instant_damaging_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_CARAH_THE_BOLD])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    exiled(&s, &ISLAND);
}

/// Torbran, Thane of Red Fell: "If a red source you control would deal damage
/// to an opponent or a permanent an opponent controls, it deals that much
/// damage plus 2 instead."
#[test]
fn torbran_adds_two_to_red_damage_against_opponents_and_their_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // To an opponent: 3 + 2.
    let to_player = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(to_player.player(P1).life, 15);
    // To an opponent's permanent: 3 + 2.
    let to_angel = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        to_angel.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "5 damage kills a 4/4"
    );
    // To yourself or your own permanents: unchanged.
    let to_self = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(to_self.player(P0).life, 17);
    let to_cub = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(to_cub.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn torbran_ignores_nonred_sources_and_the_opponents_red_sources() {
    // A white creature of yours: unchanged.
    let s = Scenario::new()
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let hit = attack(&s, P0, &[lions], P1);
    let hit = advance_until(&hit, |s| s.player(P1).life < 20);
    assert_eq!(hit.player(P1).life, 18, "2 damage, not 4");
    // The opponent's red source: unchanged.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
}

/// Weaselback Redcap: "{1}{R}: This creature gets +2/+0 until end of turn."
#[test]
fn weaselback_redcap_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[WEASELBACK_REDCAP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let redcap = s.find_on_battlefield(P0, &WEASELBACK_REDCAP).unwrap();
    let index = ability_index(&s, redcap, "+2/+0");
    let s = resolve_top(&activate(&s, P0, redcap, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(redcap), s.toughness(redcap)), (Some(3), Some(1)));
}

/// Rowan, Fearless Sparkmage.
#[test]
fn rowan_plus_one_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_FEARLESS_SPARKMAGE, BEAR_CUB])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, rowan, "+3/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rowan,
            index,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(cub), Some(5));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn rowan_plus_one_may_have_no_target() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_FEARLESS_SPARKMAGE])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let index = ability_index(&s, rowan, "+3/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rowan,
            index,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn rowan_minus_two_pings_two_creatures_that_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_FEARLESS_SPARKMAGE, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, rowan, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rowan,
            index,
            vec![Target::Object(cub), Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(cub).unwrap().damage, 1);
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 3);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareAttackers && s.pending.is_some()
    });
    let _ = s;
}

#[test]
fn rowan_minus_nine_steals_all_creatures_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_FEARLESS_SPARKMAGE])
        .counters(P0, &ROWAN_FEARLESS_SPARKMAGE, CounterKind::Loyalty, 4)
        .battlefield_tapped(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, rowan, "Gain control");
    let s = resolve_top(&activate(&s, P0, rowan, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
}

/// Rowan's Battleguard: "First strike. As long as you control a Rowan
/// planeswalker, this creature gets +3/+0."
#[test]
fn rowans_battleguard_gets_plus_three_with_your_rowan() {
    let build = |p0: &[OracleId], p1: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ROWANS_BATTLEGUARD])
            .battlefield(P0, p0)
            .battlefield(P1, p1)
            .build()
    };
    let power = |s: &GameState| {
        let guard = s.find_on_battlefield(P0, &ROWANS_BATTLEGUARD).unwrap();
        assert!(s.has_keyword(guard, Keyword::FirstStrike));
        s.power(guard)
    };
    assert_eq!(power(&build(&[], &[])), Some(3));
    assert_eq!(power(&build(&[ROWAN_FEARLESS_SPARKMAGE], &[])), Some(6));
    assert_eq!(power(&build(&[], &[ROWAN_FEARLESS_SPARKMAGE])), Some(3));
}

/// Rowan's Stalwarts: "When this creature enters, you may search your library
/// and/or graveyard for a card named Rowan, Fearless Sparkmage, reveal it, and
/// put it into your hand."
#[test]
fn rowans_stalwarts_fetches_rowan_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ROWANS_STALWARTS])
        .graveyard(P0, &[ROWAN_FEARLESS_SPARKMAGE, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROWANS_STALWARTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&option(&s, P0, 1), P0, 1); // yes; the graveyard
    let rowan = s.find_in_graveyard(P0, &ROWAN_FEARLESS_SPARKMAGE).unwrap();
    let s = choose(&s, P0, vec![rowan]);
    assert!(s.find_in_hand(P0, &ROWAN_FEARLESS_SPARKMAGE).is_some());
}

/// Embereth Skyblazer: "During your turn, this creature has flying. Whenever
/// this creature attacks, you may pay {2}{R}. If you do, creatures you control
/// get +X/+0 until end of turn, where X is the number of opponents you have."
#[test]
fn embereth_skyblazer_flies_only_on_your_turn() {
    let mine = Scenario::new()
        .battlefield(P0, &[EMBERETH_SKYBLAZER])
        .build();
    let blazer = mine.find_on_battlefield(P0, &EMBERETH_SKYBLAZER).unwrap();
    assert!(mine.has_keyword(blazer, Keyword::Flying));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMBERETH_SKYBLAZER])
        .build();
    let blazer = theirs.find_on_battlefield(P0, &EMBERETH_SKYBLAZER).unwrap();
    assert!(!theirs.has_keyword(blazer, Keyword::Flying));
}

#[test]
fn embereth_skyblazer_pumps_your_creatures_when_you_pay() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[EMBERETH_SKYBLAZER, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .step(Step::DeclareAttackers)
            .build();
        let blazer = s.find_on_battlefield(P0, &EMBERETH_SKYBLAZER).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = attack(&s, P0, &[blazer], P1);
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if pay_it {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let bonus = i32::from(pay_it);
        assert_eq!(s.power(blazer), Some(4 + bonus));
        assert_eq!(s.power(cub), Some(2 + bonus));
        assert_eq!(s.power(angel), Some(4), "only your creatures");
    }
}

// ----- Exact wording and rulings -------------------------------------------------------------

fn fx_block(
    s: &GameState,
    p: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(p, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

/// Rowan, Fearless Sparkmage −2: "Those creatures can't block this turn."
#[test]
fn fx_rowan_minus_two_stops_the_damaged_creatures_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[ROWAN_FEARLESS_SPARKMAGE, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, HILL_GIANT])
        .build();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, rowan, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rowan,
            index,
            vec![Target::Object(cub), Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        fx_block(&s, P1, cub, lions).is_err(),
        "damaged: can't block"
    );
    assert!(
        fx_block(&s, P1, angel, lions).is_err(),
        "damaged: can't block"
    );
    assert!(
        fx_block(&s, P1, giant, lions).is_ok(),
        "an untouched creature can"
    );
}

/// Torbran: your own permanents are dealt damage unchanged.
#[test]
fn fx_torbran_leaves_damage_to_your_own_permanents_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 3, "3, not 5");
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Fervent Champion: "another target attacking Knight you control".
#[test]
fn fx_fervent_champion_can_only_target_another_attacking_knight_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FERVENT_CHAMPION, YOUTHFUL_KNIGHT, LOST_LEGION])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .build();
    let champion = s.find_on_battlefield(P0, &FERVENT_CHAMPION).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let home = s.find_on_battlefield(P0, &LOST_LEGION).unwrap();
    let theirs = s.find_on_battlefield(P1, &KNIGHT_OF_THE_KEEP).unwrap();
    let s = attack(&s, P0, &[champion, knight], P1);
    assert!(
        refused_targets(&s, vec![Target::Object(champion)]),
        "another"
    );
    assert!(
        refused_targets(&s, vec![Target::Object(home)]),
        "a Knight that isn't attacking"
    );
    assert!(
        refused_targets(&s, vec![Target::Object(theirs)]),
        "a Knight you control"
    );
    let s = settle(&pick(&s, knight));
    assert_eq!(s.power(knight), Some(3));
}

/// Bonecrusher Giant: an ability that targets it doesn't trigger it, and a
/// spell that targets it twice triggers it only once.
#[test]
fn fx_bonecrusher_giant_triggers_for_spells_only_and_once_per_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BONECRUSHER_GIANT_STOMP])
        .battlefield(P1, &[SYR_CARAH_THE_BOLD])
        .build();
    let giant = s.find_on_battlefield(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let carah = s.find_on_battlefield(P1, &SYR_CARAH_THE_BOLD).unwrap();
    let index = ability_index(&s, carah, "1 damage");
    let s = settle(
        &activate(
            &s,
            P1,
            carah,
            index,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 20, "an ability isn't a spell");
    assert_eq!(s.object(giant).unwrap().damage, 1);

    // A spell with two target words naming the Giant twice: one trigger.
    let double = CardDefinition::instant(OracleId::new("fx-double-target"), "Double Target", "{0}")
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::creature().separate_word(),
            ],
            Effect::pump(0, 0, 0),
        );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BONECRUSHER_GIANT_STOMP])
        .card_in_hand(P1, double)
        .build();
    let giant = s.find_on_battlefield(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = cast(
        &s,
        P1,
        &OracleId::new("fx-double-target"),
        vec![Target::Object(giant), Target::Object(giant)],
        Payment::default(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "2 damage once, not 4");
}

/// Stomp: "Damage can't be prevented this turn."
#[test]
fn fx_stomp_makes_damage_unpreventable_this_turn() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BONECRUSHER_GIANT_STOMP, LIGHTNING_BOLT])
            .battlefield(P1, &[OATHSWORN_KNIGHT])
            .counters(P1, &OATHSWORN_KNIGHT, CounterKind::PlusOnePlusOne, 4)
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    // Without Stomp the Knight prevents the Bolt.
    let s = build();
    let knight = s.find_on_battlefield(P1, &OATHSWORN_KNIGHT).unwrap();
    let plain = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(knight)]);
    assert_eq!(plain.object(knight).unwrap().damage, 0);
    // After Stomp resolves, the Bolt's damage goes through.
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = settle(
        &cast_adventure(
            &s,
            P0,
            giant,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(knight)]);
    // The damage is dealt (and the Knight still loses a counter, per its
    // ruling): 3 damage on a 3/3.
    assert!(s.find_in_graveyard(P1, &OATHSWORN_KNIGHT).is_some());
}

/// Robber of the Rich: the permission lasts through later turns in which you
/// attack with a Rogue, and the trigger rechecks the hands as it resolves.
#[test]
fn fx_robber_of_the_rich_permission_returns_on_a_later_attacking_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ROBBER_OF_THE_RICH])
        .unknown_hand(P1, 3)
        .library(P1, &[LIGHTNING_BOLT, ISLAND, ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 6)
        .step(Step::DeclareAttackers)
        .build();
    let robber = s.find_on_battlefield(P0, &ROBBER_OF_THE_RICH).unwrap();
    let s = attack(&s, P0, &[robber], P1);
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // On a turn without a Rogue attacking, it can't be cast.
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::PrecombatMain
    });
    let mut late = s.clone();
    late.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    assert!(
        cast_from(
            &late,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Two turns later, after attacking with the Rogue again, it can.
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[robber], P1);
    let mut s = settle(&s);
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let before = s.player(P1).life;
    let s =
        settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, before - 3);
}

#[test]
fn fx_robber_of_the_rich_does_nothing_if_the_hands_even_out_in_response() {
    let draw_two = CardDefinition::instant(OracleId::new("fx-draw-two"), "Draw Two", "{0}")
        .spell(vec![], Effect::draw(2));
    let s = Scenario::new()
        .battlefield(P0, &[ROBBER_OF_THE_RICH])
        .card_in_hand(P0, draw_two)
        .unknown_hand(P0, 2)
        .unknown_hand(P1, 4)
        .library(P1, &[LIGHTNING_BOLT, ISLAND])
        .unknown_library(P0, 4)
        .step(Step::DeclareAttackers)
        .build();
    let robber = s.find_on_battlefield(P0, &ROBBER_OF_THE_RICH).unwrap();
    let s = attack(&s, P0, &[robber], P1);
    assert_eq!(s.stack.len(), 1, "P1 holds 4, P0 holds 3: it triggers");
    // In response P0 draws two: 4 cards each as the trigger resolves.
    let s = cast(
        &s,
        P0,
        &OracleId::new("fx-draw-two"),
        vec![],
        Payment::default(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.exile.is_empty(), "the ability did nothing");
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Syr Carah: the card may be played only this turn; combat damage counts.
#[test]
fn fx_syr_carah_exiled_card_is_playable_only_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_CARAH_THE_BOLD])
        .library(P0, &[ISLAND, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .unknown_library(P1, 6)
        .build();
    let carah = s.find_on_battlefield(P0, &SYR_CARAH_THE_BOLD).unwrap();
    let index = ability_index(&s, carah, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            carah,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    let island = exiled(&s, &ISLAND);
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && n.turn.step == Step::PrecombatMain
    });
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the permission ended with the turn"
    );
}

#[test]
fn fx_syr_carah_exiles_a_card_when_she_deals_combat_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYR_CARAH_THE_BOLD])
        .library(P0, &[ISLAND, BEAR_CUB])
        .build();
    let carah = s.find_on_battlefield(P0, &SYR_CARAH_THE_BOLD).unwrap();
    let s = attack(&s, P0, &[carah], P1);
    let s = advance_until(&s, |n| n.player(P1).life < 20);
    let s = settle(&s);
    exiled(&s, &ISLAND);
}

/// Joust: if the creature you don't control is an illegal target as it
/// resolves, the Knight still gets +2/+1.
#[test]
fn fx_joust_still_pumps_the_knight_when_the_other_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[JOUST, LIGHTNING_BOLT])
        .battlefield(P0, &[LOST_LEGION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let knight = s.find_on_battlefield(P0, &LOST_LEGION).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &JOUST,
        vec![Target::Object(knight), Target::Object(bears)],
        Payment::from_pool(),
    );
    // In response, the Bears die.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.power(knight), Some(4), "+2/+1 without the fight");
}

/// Opportunistic Dragon: the stolen permanent can't block either.
#[test]
fn fx_opportunistic_dragon_s_stolen_permanent_can_t_block() {
    let s = Scenario::new()
        .hand(P0, &[OPPORTUNISTIC_DRAGON])
        .battlefield(P1, &[CLOCKWORK_SERVANT, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let servant = s.find_on_battlefield(P1, &CLOCKWORK_SERVANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPPORTUNISTIC_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(servant)]));
    assert_eq!(s.object(servant).unwrap().controller, P0);
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(fx_block(&s, P0, servant, cub).is_err(), "can't block");
}

/// Burning-Yard Trainer: "another target Knight you control" can be a
/// noncreature Knight permanent (a changeling artifact).
#[test]
fn burning_yard_trainer_can_target_a_noncreature_knight() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_YARD_TRAINER])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_YARD_TRAINER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(core)]));
    assert!(s.has_keyword(core, Keyword::Trample));
    assert!(s.has_keyword(core, Keyword::Haste));
}

/// Rules 120.3 / 614.9: a red target, whose damage a white creature is dealt.
#[test]
fn redcap_melee_looks_at_what_the_damage_was_dealt_to() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[REDCAP_MELEE])
        .battlefield(P1, &[SHAMAN_EN_KOR, HILL_GIANT])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let shaman = bf(&s, P1, &SHAMAN_EN_KOR);
    let at = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = cast(&s, P0, &REDCAP_MELEE, vec![at], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = s.stack[0].source_object();
    let i = ability_index(&s, shaman, "source of your choice");
    let s = activate(&s, P1, shaman, i, vec![at], Payment::from_pool()).unwrap();
    let s = choose(&resolve_top(&s), P1, vec![spell]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}
