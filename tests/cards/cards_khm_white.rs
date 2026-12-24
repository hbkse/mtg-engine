//! Behaviour tests for the white Kaldheim (KHM) cards, each checked against
//! its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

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

/// Declares `attackers` from P0's declare-attackers step and settles the
/// attack triggers.
fn attack_from_step(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

fn declare_step() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

/// Foretells `card` from P0's hand (paying {2} from the pool), then runs to
/// P0's next turn's precombat main phase and returns the foretold object.
fn foretell_and_wait(s: &GameState, card: &OracleId, lands: &[ObjectId]) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(
        s,
        GameAction::Foretell {
            player: P0,
            card: id,
            payment: Payment::tap(&lands[..2]),
        },
    );
    let foretold = exiled(&s, card);
    assert!(s.object(foretold).unwrap().face_down);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    (g.s, foretold)
}

fn foretell_position(card: &OracleId, extra_mana: usize) -> Scenario {
    Scenario::new()
        .battlefield(P0, &vec![PLAINS; 2 + extra_mana])
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
}

// ---------------------------------------------------------------------------
// Axgard Braggart

/// "Boast — {1}{W}: Untap this creature. Put a +1/+1 counter on it."
/// Only if it attacked this turn.
#[test]
fn axgard_braggart_boasts_after_attacking() {
    let s = declare_step()
        .battlefield(P0, &[AXGARD_BRAGGART])
        .mana(P0, ManaType::White, 4)
        .build();
    let braggart = s.find_on_battlefield(P0, &AXGARD_BRAGGART).unwrap();
    let index = ability_index(&s, braggart, "Boast");
    assert!(
        activate(&s, P0, braggart, index, vec![], Payment::from_pool()).is_err(),
        "hasn't attacked"
    );
    let s = attack_from_step(&s, &[braggart]);
    assert!(s.object(braggart).unwrap().tapped);
    let s = settle(&activate(&s, P0, braggart, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(braggart).unwrap().tapped);
    assert_eq!(plus_counters(&s, braggart), 1);
    assert!(
        activate(&s, P0, braggart, index, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

// ---------------------------------------------------------------------------
// Battershield Warrior

#[test]
fn battershield_warrior_boast_pumps_your_creatures() {
    let s = declare_step()
        .battlefield(P0, &[BATTERSHIELD_WARRIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let warrior = s.find_on_battlefield(P0, &BATTERSHIELD_WARRIOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, warrior, "Boast");
    let s = attack_from_step(&s, &[warrior]);
    let s = settle(&activate(&s, P0, warrior, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(warrior), Some(3));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(2));
}

// ---------------------------------------------------------------------------
// Battlefield Raptor

#[test]
fn battlefield_raptor_has_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_RAPTOR])
        .build();
    let raptor = s.find_on_battlefield(P0, &BATTLEFIELD_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
    assert!(s.has_keyword(raptor, Keyword::FirstStrike));
}

// ---------------------------------------------------------------------------
// Beskir Shieldmate

#[test]
fn beskir_shieldmate_leaves_a_human_warrior_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BESKIR_SHIELDMATE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shieldmate = s.find_on_battlefield(P0, &BESKIR_SHIELDMATE).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(shieldmate)]);
    assert_eq!(count_named(&s, P0, "Human Warrior Token"), 1);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Human Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(token), Some(1));
}

// ---------------------------------------------------------------------------
// Bound in Gold

/// "Enchanted permanent can't attack, block, or crew Vehicles, and its
/// activated abilities can't be activated unless they're mana abilities."
#[test]
fn bound_in_gold_stops_attacking_and_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SPINNING_WHEEL])
        .hand(P0, &[BOUND_IN_GOLD])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wheel = s.find_on_battlefield(P0, &SPINNING_WHEEL).unwrap();
    let s = cast_settle(&s, &BOUND_IN_GOLD, vec![Target::Object(wheel)]);
    let index = ability_index(&s, wheel, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            wheel,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "its non-mana ability is shut off"
    );
    let mana_index = s
        .abilities_of(wheel)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    assert!(
        activate_for_mana(&s, P0, wheel, mana_index, Payment::default(), ManaType::Red).is_ok()
    );
}

#[test]
fn bound_in_gold_on_a_creature_cant_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BOUND_IN_GOLD])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &BOUND_IN_GOLD, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ---------------------------------------------------------------------------
// Clarion Spirit, Doomskar Oracle: the second spell each turn

/// "Whenever you cast your second spell each turn, create a 1/1 white Spirit
/// creature token with flying."
#[test]
fn clarion_spirit_triggers_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CLARION_SPIRIT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 0);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 1);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 1, "the third doesn't");
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// "Whenever you cast your second spell each turn, you gain 2 life."
#[test]
fn doomskar_oracle_gains_two_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMSKAR_ORACLE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 20);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 22);
}

// ---------------------------------------------------------------------------
// Divine Gambit

fn gambit_position() -> GameState {
    Scenario::new()
        .hand(P0, &[DIVINE_GAMBIT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HERALDIC_BANNER, MOUNTAIN])
        .hand(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .build()
}

/// "Exile target artifact, creature, or enchantment an opponent controls.
/// That player may put a permanent card from their hand onto the
/// battlefield."
#[test]
fn divine_gambit_exiles_and_the_opponent_may_put_a_permanent_in() {
    let s = gambit_position();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    for bad in [bears, mountain] {
        assert!(
            try_cast(
                &s,
                P0,
                &DIVINE_GAMBIT,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_GAMBIT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = settle(&choose(&s, P1, vec![giant]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn divine_gambit_lets_the_opponent_decline() {
    let s = gambit_position();
    let banner = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_GAMBIT,
        vec![Target::Object(banner)],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P1, vec![]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

// ---------------------------------------------------------------------------
// Doomskar

#[test]
fn doomskar_destroys_all_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DOOMSKAR])
        .battlefield(P0, &[GRIZZLY_BEARS, HERALDIC_BANNER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = cast_settle(&s, &DOOMSKAR, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &HERALDIC_BANNER).is_some());
}

/// "Foretell {1}{W}{W}": foretold for {2}, cast on a later turn for {1}{W}{W}.
#[test]
fn doomskar_can_be_foretold() {
    let s = foretell_position(&DOOMSKAR, 3)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let (s, foretold) = foretell_and_wait(&s, &DOOMSKAR, &lands);
    let s = settle(
        &cast_from(
            &s,
            P0,
            foretold,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&lands)
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

// ---------------------------------------------------------------------------
// Giant Ox

/// "This creature crews Vehicles using its toughness rather than its power."
#[test]
fn giant_ox_crews_with_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_OX, HAUNTED_HELLRIDE])
        .build();
    let ox = s.find_on_battlefield(P0, &GIANT_OX).unwrap();
    let ride = s.find_on_battlefield(P0, &HAUNTED_HELLRIDE).unwrap();
    let index = ability_index(&s, ride, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ride,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![ox])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(ride), Some(3));
    assert!(s.object(ox).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Glorious Protector

fn protector_position() -> GameState {
    Scenario::new()
        .hand(P0, &[GLORIOUS_PROTECTOR, BAKE_INTO_A_PIE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 4)
        .build()
}

/// "When this creature enters, you may exile any number of non-Angel
/// creatures you control until this creature leaves the battlefield."
#[test]
fn glorious_protector_exiles_non_angels_until_it_leaves() {
    let s = protector_position();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLORIOUS_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an Angel can't be chosen"
    );
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // Destroying the Protector brings the Bears back.
    let protector = s.find_on_battlefield(P0, &GLORIOUS_PROTECTOR).unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(protector)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn glorious_protector_may_exile_nothing() {
    let s = protector_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLORIOUS_PROTECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

// ---------------------------------------------------------------------------
// Gods' Hall Guardian

#[test]
fn gods_hall_guardian_has_vigilance_and_foretell() {
    let s = foretell_position(&GODS_HALL_GUARDIAN, 4).build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let (s, foretold) = foretell_and_wait(&s, &GODS_HALL_GUARDIAN, &lands);
    let s = settle(
        &cast_from(
            &s,
            P0,
            foretold,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&lands)
            },
        )
        .unwrap(),
    );
    let guardian = s.find_on_battlefield(P0, &GODS_HALL_GUARDIAN).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Vigilance));
}

// ---------------------------------------------------------------------------
// Goldmaw Champion

#[test]
fn goldmaw_champion_boast_taps_a_creature() {
    let s = declare_step()
        .battlefield(P0, &[GOLDMAW_CHAMPION])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let champion = s.find_on_battlefield(P0, &GOLDMAW_CHAMPION).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, champion, "Boast");
    let s = attack_from_step(&s, &[champion]);
    let s = settle(
        &activate(
            &s,
            P0,
            champion,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Halvar, God of Battle // Sword of the Realms

/// "Creatures you control that are enchanted or equipped have double
/// strike."
#[test]
fn halvar_gives_double_strike_to_enchanted_and_equipped_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .attached(P0, &CRYSTAL_SLIPPER, P0, &GRIZZLY_BEARS)
        .attached(P0, &TALL_AS_A_BEANSTALK, P0, &SAVANNAH_LIONS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
    assert!(!s.has_keyword(giant, Keyword::DoubleStrike));
}

/// "At the beginning of each combat, you may attach target Aura or Equipment
/// attached to a creature you control to target creature you control."
#[test]
fn halvar_moves_an_equipment_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .attached(P0, &CRYSTAL_SLIPPER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let slipper = s.find_on_battlefield(P0, &CRYSTAL_SLIPPER).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.pending.is_some()
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(slipper), Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.power(giant), Some(4));
    assert_eq!(s.power(bears), Some(2));
}

/// The Sword of the Realms: "Equipped creature gets +2/+0 and has vigilance.
/// Whenever equipped creature dies, return it to its owner's hand."
#[test]
fn sword_of_the_realms_pumps_and_returns_the_creature() {
    let s = Scenario::new()
        .hand(
            P0,
            &[HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &try_cast_back_face(
            &s,
            P0,
            &HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let sword = s
        .find_on_battlefield(P0, &HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS)
        .unwrap();
    let index = ability_index(&s, sword, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            sword,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Iron Verdict

#[test]
fn iron_verdict_hits_only_tapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[IRON_VERDICT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &IRON_VERDICT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_settle(&s, &IRON_VERDICT, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ---------------------------------------------------------------------------
// Kaya's Onslaught

#[test]
fn kayas_onslaught_can_be_foretold_for_w() {
    let s = foretell_position(&KAYAS_ONSLAUGHT, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let (s, foretold) = foretell_and_wait(&s, &KAYAS_ONSLAUGHT, &lands);
    let s = settle(
        &cast_from(
            &s,
            P0,
            foretold,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&lands[2..])
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn kayas_onslaught_pumps_and_gives_double_strike() {
    let s = Scenario::new()
        .hand(P0, &[KAYAS_ONSLAUGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &KAYAS_ONSLAUGHT, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

// ---------------------------------------------------------------------------
// Master Skald

fn skald_position(graveyard: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[MASTER_SKALD])
        .graveyard(P0, graveyard)
        .mana(P0, ManaType::White, 5)
        .build()
}

/// "When this creature enters, you may exile a creature card from your
/// graveyard. If you do, return target artifact or enchantment card from
/// your graveyard to your hand."
#[test]
fn master_skald_exiles_a_creature_card_to_return_an_artifact() {
    let s = skald_position(&[GRIZZLY_BEARS, HERALDIC_BANNER]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let banner = s.find_in_graveyard(P0, &HERALDIC_BANNER).unwrap();
    let s = resolve_top(&cast(&s, P0, &MASTER_SKALD, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(banner)]);
    let s = resolve_top(&s);
    let s = settle(
        &if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose(&s, P0, vec![bears])
        } else {
            s
        },
    );
    assert!(s.find_in_hand(P0, &HERALDIC_BANNER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn master_skald_returns_nothing_if_you_do_not_exile() {
    let s = skald_position(&[GRIZZLY_BEARS, HERALDIC_BANNER]);
    let banner = s.find_in_graveyard(P0, &HERALDIC_BANNER).unwrap();
    let s = resolve_top(&cast(&s, P0, &MASTER_SKALD, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(banner)]);
    let s = resolve_top(&s);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_hand(P0, &HERALDIC_BANNER).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Rally the Ranks

#[test]
fn rally_the_ranks_pumps_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[RALLY_THE_RANKS])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RALLY_THE_RANKS,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    let s = settle(&s);
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

// ---------------------------------------------------------------------------
// Reidane, God of the Worthy // Valkmira, Protector's Shield

#[test]
fn reidane_taps_opponents_snow_lands_and_taxes_big_noncreature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD])
        .hand(P1, &[SNOW_COVERED_FOREST, FOREST, BAKE_INTO_A_PIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let reidane = s
        .find_on_battlefield(P0, &REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD)
        .unwrap();
    assert!(s.has_keyword(reidane, Keyword::Flying));
    assert!(s.has_keyword(reidane, Keyword::Vigilance));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Mana value 4 costs {2} more: four mana aren't enough.
    assert!(
        try_cast(
            &s,
            P1,
            &BAKE_INTO_A_PIE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Snow lands enter tapped, other lands don't.
    let snow = s.find_in_hand(P1, &SNOW_COVERED_FOREST).unwrap();
    let s2 = act(&s, GameAction::play_land(P1, snow).build());
    let snow = s2.find_on_battlefield(P1, &SNOW_COVERED_FOREST).unwrap();
    assert!(s2.object(snow).unwrap().tapped);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s3 = act(&s, GameAction::play_land(P1, forest).build());
    let forest = s3.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(!s3.object(forest).unwrap().tapped);
}

#[test]
fn reidane_tax_is_paid_with_six_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD])
        .hand(P1, &[BAKE_INTO_A_PIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &BAKE_INTO_A_PIE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

fn valkmira_position() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
}

/// Valkmira: "If a source an opponent controls would deal damage to you or
/// a permanent you control, prevent 1 of that damage."
#[test]
fn valkmira_prevents_one_combat_damage_to_you() {
    let s = valkmira_position().step(Step::DeclareAttackers).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn valkmira_prevents_one_combat_damage_to_your_creature() {
    let s = valkmira_position().step(Step::DeclareAttackers).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, giant, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// "Whenever you or another permanent you control becomes the target of a
/// spell or ability an opponent controls, counter that spell or ability
/// unless its controller pays {1}."
#[test]
fn valkmira_counters_a_spell_targeting_you_unless_its_controller_pays() {
    let s = valkmira_position().build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18, "3 damage less the 1 prevented");
}

#[test]
fn valkmira_counters_a_spell_targeting_your_permanent_if_unpaid() {
    let s = valkmira_position().build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(card.clone()))
    })
}

fn settle_targets(mut s: GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resplendent Marshal.
fn marshal_enters(decline: bool) -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[RESPLENDENT_MARSHAL])
        .graveyard(P0, &[YOUTHFUL_VALKYRIE, GRIZZLY_BEARS])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESPLENDENT_MARSHAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let valkyrie = s.find_in_graveyard(P0, &YOUTHFUL_VALKYRIE).unwrap();
    let s = if decline {
        choose(&s, P0, vec![])
    } else {
        choose(&s, P0, vec![valkyrie])
    };
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    (s, angel, bears, giant)
}

#[test]
fn resplendent_marshal_pumps_creatures_sharing_a_type_with_the_exiled_card() {
    let (s, angel, bears, giant) = marshal_enters(false);
    assert!(in_exile(&s, &YOUTHFUL_VALKYRIE));
    // Serra Angel is an Angel; the Marshal itself (an Angel) is excluded.
    assert_eq!(plus(&s, angel), 1);
    assert_eq!(plus(&s, bears), 0);
    assert_eq!(plus(&s, giant), 0);
    let marshal = s.find_on_battlefield(P0, &RESPLENDENT_MARSHAL).unwrap();
    assert_eq!(plus(&s, marshal), 0);
    assert!(s.has_keyword(marshal, Keyword::Flying));
}

#[test]
fn resplendent_marshal_may_decline_to_exile() {
    let (s, angel, _, _) = marshal_enters(true);
    assert!(s.find_in_graveyard(P0, &YOUTHFUL_VALKYRIE).is_some());
    assert_eq!(plus(&s, angel), 0);
}

#[test]
fn resplendent_marshal_works_again_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RESPLENDENT_MARSHAL, SERRA_ANGEL])
        .graveyard(P0, &[YOUTHFUL_VALKYRIE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let marshal = s.find_on_battlefield(P0, &RESPLENDENT_MARSHAL).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(marshal)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let valkyrie = s.find_in_graveyard(P0, &YOUTHFUL_VALKYRIE).unwrap();
    let s = choose(&s, P0, vec![valkyrie]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(plus(&s, angel), 1);
}

/// Righteous Valkyrie.
#[test]
fn righteous_valkyrie_gains_life_equal_to_toughness_of_angels_and_clerics() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, STORY_SEEKER])
        .battlefield(P0, &[RIGHTEOUS_VALKYRIE])
        .mana(P0, ManaType::White, 7)
        .mana(P0, ManaType::Green, 2)
        .build();
    let valkyrie = s.find_on_battlefield(P0, &RIGHTEOUS_VALKYRIE).unwrap();
    assert!(s.has_keyword(valkyrie, Keyword::Flying));
    // An Angel with toughness 4.
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    // A Cleric with toughness 2.
    let s = cast(&s, P0, &STORY_SEEKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 26);
    // Neither: nothing.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn righteous_valkyrie_pumps_with_seven_extra_life() {
    for (life, pumped) in [(27, true), (26, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[RIGHTEOUS_VALKYRIE, GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .life(P0, life)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        assert_eq!(
            pt(&s, bears),
            if pumped {
                (Some(4), Some(4))
            } else {
                (Some(2), Some(2))
            }
        );
        assert_eq!(pt(&s, cub), (Some(2), Some(2)));
    }
}

/// Rune of Sustenance.
#[test]
fn rune_of_sustenance_draws_and_gives_a_creature_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_SUSTENANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNE_OF_SUSTENANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

#[test]
fn rune_of_sustenance_on_an_equipment_gives_the_equipped_creature_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHINING_ARMOR, P0, &GRIZZLY_BEARS)
        .attached(P0, &RUNE_OF_SUSTENANCE, P0, &SHINING_ARMOR)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let armor = s.find_on_battlefield(P0, &SHINING_ARMOR).unwrap();
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(armor, Keyword::Lifelink));
    // An unattached Armor on the Rune: nobody has it.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SHINING_ARMOR])
        .attached(P0, &RUNE_OF_SUSTENANCE, P0, &SHINING_ARMOR)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
}

/// Runeforge Champion.
#[test]
fn runeforge_champion_fetches_a_rune() {
    let s = Scenario::new()
        .hand(P0, &[RUNEFORGE_CHAMPION])
        .library(P0, &[GRIZZLY_BEARS, RUNE_OF_SUSTENANCE, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNEFORGE_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // "You may": yes, then the library only.
    let mut s = option(&s, P0, 1);
    for _ in 0..3 {
        let is_cards = matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        );
        if is_cards || s.pending.is_none() {
            break;
        }
        s = option(&s, P0, 0);
    }
    let rune = find_in_library(&s, P0, &RUNE_OF_SUSTENANCE).unwrap();
    let s = choose(&s, P0, vec![rune]);
    assert!(s.find_in_hand(P0, &RUNE_OF_SUSTENANCE).is_some());
}

#[test]
fn runeforge_champion_lets_you_cast_runes_for_one() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_SUSTENANCE, GRIZZLY_BEARS])
        .battlefield(P0, &[RUNEFORGE_CHAMPION, HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &RUNE_OF_SUSTENANCE).unwrap();
    let paid = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(giant)],
        Payment {
            alternative: Some(AlternativeCost::Allowed),
            ..Payment::from_pool()
        },
    );
    assert!(paid.is_ok(), "{paid:?}");
    // Not for a non-Rune.
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bears,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Allowed),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Shepherd of the Cosmos.
#[test]
fn shepherd_of_the_cosmos_returns_a_cheap_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[SHEPHERD_OF_THE_COSMOS])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHEPHERD_OF_THE_COSMOS,
        vec![],
        Payment::from_pool(),
    ));
    // Mana value 4 and a non-permanent card are not legal targets.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [giant, bolt] {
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
    let s = settle_targets(s, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn shepherd_of_the_cosmos_can_be_foretold_and_cast_later() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[SHEPHERD_OF_THE_COSMOS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let card = s.find_in_hand(P0, &SHEPHERD_OF_THE_COSMOS).unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&plains[..2]),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let card = exiled(&s, &SHEPHERD_OF_THE_COSMOS);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let s = cast_from(
        &g.s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Foretell),
            ..Payment::tap(&plains)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SHEPHERD_OF_THE_COSMOS).is_some());
}

/// Sigrid, God-Favored.
#[test]
fn sigrid_exiles_an_attacker_until_she_leaves() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[SIGRID_GOD_FAVORED, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SIGRID_GOD_FAVORED, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = settle_targets_for(s, P0, vec![Target::Object(bears)]);
    assert!(in_exile(&s, &GRIZZLY_BEARS));
    let sigrid = s.find_on_battlefield(P0, &SIGRID_GOD_FAVORED).unwrap();
    assert!(s.has_keyword(sigrid, Keyword::FirstStrike));
    // When Sigrid leaves, the creature comes back.
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sigrid)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

fn settle_targets_for(mut s: GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, p, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn sigrid_can_only_exile_attacking_or_blocking_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SIGRID_GOD_FAVORED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGRID_GOD_FAVORED,
        vec![],
        Payment::from_pool(),
    ));
    // "Up to one": the trigger resolves with no target and exiles nothing.
    let s = settle_targets(s, vec![Target::Unchosen]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Spectral Steel.
#[test]
fn spectral_steel_pumps_and_recurs_another_aura() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_STEEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRAL_STEEL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    // From the graveyard.
    let s = Scenario::new()
        .graveyard(P0, &[SPECTRAL_STEEL, ARMOR_OF_FAITH, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let steel = s.find_in_graveyard(P0, &SPECTRAL_STEEL).unwrap();
    let aura = s.find_in_graveyard(P0, &ARMOR_OF_FAITH).unwrap();
    let creature = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, steel, "Exile this card");
    for bad in [steel, creature] {
        assert!(
            activate(
                &s,
                P0,
                steel,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            steel,
            i,
            vec![Target::Object(aura)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &ARMOR_OF_FAITH).is_some());
    assert!(in_exile(&s, &SPECTRAL_STEEL));
}

/// Stalwart Valkyrie.
#[test]
fn stalwart_valkyrie_costs_two_and_a_graveyard_creature() {
    let s = Scenario::new()
        .hand(P0, &[STALWART_VALKYRIE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &STALWART_VALKYRIE).unwrap();
    // Without the exile it can't be cast this way.
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: vec![AdditionalCost::Exile(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let v = s.find_on_battlefield(P0, &STALWART_VALKYRIE).unwrap();
    assert!(s.has_keyword(v, Keyword::Flying));
    assert!(in_exile(&s, &GRIZZLY_BEARS));
}

/// Starnheim Courser and Starnheim Aspirant.
#[test]
fn starnheim_courser_discounts_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[SHINING_ARMOR, DEAFENING_SILENCE, GRIZZLY_BEARS])
        .battlefield(P0, &[STARNHEIM_COURSER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    // Shining Armor {1}{W} costs {W}; the Bears {1}{G} are not discounted.
    assert!(try_cast(&s, P0, &SHINING_ARMOR, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    let s2 = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[STARNHEIM_COURSER])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s2, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let c = s.find_on_battlefield(P0, &STARNHEIM_COURSER).unwrap();
    assert!(s.has_keyword(c, Keyword::Flying));
}

#[test]
fn starnheim_aspirant_discounts_angels_by_two() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P0, &[STARNHEIM_ASPIRANT])
        .mana(P0, ManaType::White, 3)
        .build();
    // Serra Angel {3}{W}{W} costs {1}{W}{W}.
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok());
    let s2 = Scenario::new()
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(try_cast(&s2, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_err());
}

/// Story Seeker.
#[test]
fn story_seeker_has_lifelink() {
    let s = Scenario::new().battlefield(P0, &[STORY_SEEKER]).build();
    let seeker = s.find_on_battlefield(P0, &STORY_SEEKER).unwrap();
    assert!(s.has_keyword(seeker, Keyword::Lifelink));
    assert_eq!(pt(&s, seeker), (Some(2), Some(2)));
}

/// Valor of the Worthy.
#[test]
fn valor_of_the_worthy_pumps_and_leaves_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[VALOR_OF_THE_WORTHY, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VALOR_OF_THE_WORTHY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    // Three damage doesn't kill a 3/3.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let spirit = s
        .find_on_battlefield_named(P0, "Spirit Token")
        .expect("a Spirit");
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// Warhorn Blast.
#[test]
fn warhorn_blast_pumps_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WARHORN_BLAST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &WARHORN_BLAST, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, bears), (Some(4), Some(3)));
    assert_eq!(pt(&s, cub), (Some(2), Some(2)));
}

/// Wings of the Cosmos.
#[test]
fn wings_of_the_cosmos_pumps_grants_flying_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[WINGS_OF_THE_COSMOS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGS_OF_THE_COSMOS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Valkyrie Harbinger.
#[test]
fn valkyrie_harbinger_makes_an_angel_after_gaining_four_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VALKYRIE_HARBINGER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let harbinger = s.find_on_battlefield(P0, &VALKYRIE_HARBINGER).unwrap();
    let s = attack(&s, P0, &[harbinger], P1);
    let s = advance_until(&s, |s| s.player(P0).life > 20);
    assert_eq!(s.player(P0).life, 24);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let angel = s
        .find_on_battlefield_named(P0, "Angel Token")
        .expect("an Angel");
    assert_eq!(pt(&s, angel), (Some(4), Some(4)));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn valkyrie_harbinger_needs_the_life() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[VALKYRIE_HARBINGER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Armed and Armored.
#[test]
fn armed_and_armored_animates_vehicles_and_attaches_equipment() {
    let s = Scenario::new()
        .hand(P0, &[ARMED_AND_ARMORED])
        .battlefield(P0, &[STORY_SEEKER, HAUNTED_HELLRIDE, SHINING_ARMOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let hellride = s.find_on_battlefield(P0, &HAUNTED_HELLRIDE).unwrap();
    let armor = s.find_on_battlefield(P0, &SHINING_ARMOR).unwrap();
    let seeker = s.find_on_battlefield(P0, &STORY_SEEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARMED_AND_ARMORED,
        vec![],
        Payment::from_pool(),
    ));
    // The Vehicle is a creature this turn.
    assert!(
        s.characteristics(hellride)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    // The only Dwarf is chosen for us or asked; then any number of Equipment.
    let s = choose(&s, P0, vec![armor]);
    assert_eq!(s.toughness(seeker), Some(4));
}

/// Usher of the Fallen: "Boast — {1}{W}: Create a 1/1 white Human Warrior
/// creature token."
#[test]
fn usher_of_the_fallen_boasts_only_after_attacking_and_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[USHER_OF_THE_FALLEN])
        .mana(P0, ManaType::White, 4)
        .build();
    let usher = s.find_on_battlefield(P0, &USHER_OF_THE_FALLEN).unwrap();
    let i = ability_index(&s, usher, "Boast");
    let s = attack(&s, P0, &[usher], P1);
    let s = resolve_top(&activate(&s, P0, usher, i, vec![], Payment::from_pool()).unwrap());
    let token = s
        .find_on_battlefield_named(P0, "Human Warrior Token")
        .expect("a token");
    assert_eq!(pt(&s, token), (Some(1), Some(1)));
    // Only once each turn.
    assert!(activate(&s, P0, usher, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn usher_of_the_fallen_can_t_boast_without_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[USHER_OF_THE_FALLEN])
        .mana(P0, ManaType::White, 2)
        .build();
    let usher = s.find_on_battlefield(P0, &USHER_OF_THE_FALLEN).unwrap();
    let i = ability_index(&s, usher, "Boast");
    assert!(activate(&s, P0, usher, i, vec![], Payment::from_pool()).is_err());
}

/// Valkyrie's Sword.
fn sword_cast() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VALKYRIES_SWORD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    // {1}{W} for the Sword, leaving {4}{W} for its trigger.
    let s = cast(&s, P0, &VALKYRIES_SWORD, vec![], Payment::from_pool());
    resolve_top(&s)
}

#[test]
fn valkyries_sword_pays_for_an_angel_and_attaches() {
    let s = sword_cast();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        s
    };
    let angel = s
        .find_on_battlefield_named(P0, "Angel Warrior Token")
        .expect("an Angel");
    assert_eq!(pt(&s, angel), (Some(6), Some(5)));
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn valkyries_sword_can_decline_the_payment() {
    let s = sword_cast();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(
        s.find_on_battlefield_named(P0, "Angel Warrior Token")
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &VALKYRIES_SWORD).is_some());
}

/// Warchanter Skald: "Whenever this creature becomes tapped, if it's
/// enchanted or equipped, create a 2/1 red Dwarf Berserker creature token."
#[test]
fn warchanter_skald_makes_a_dwarf_when_tapped_while_enchanted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARCHANTER_SKALD])
        .attached(P0, &ARMOR_OF_FAITH, P0, &WARCHANTER_SKALD)
        .build();
    let skald = s.find_on_battlefield(P0, &WARCHANTER_SKALD).unwrap();
    let s = attack(&s, P0, &[skald], P1);
    let s = settle_targets(s, vec![]);
    let dwarf = s
        .find_on_battlefield_named(P0, "Dwarf Berserker Token")
        .expect("a Dwarf Berserker");
    assert_eq!(pt(&s, dwarf), (Some(2), Some(1)));
}

#[test]
fn warchanter_skald_needs_to_be_enchanted_or_equipped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARCHANTER_SKALD])
        .build();
    let skald = s.find_on_battlefield(P0, &WARCHANTER_SKALD).unwrap();
    let s = attack(&s, P0, &[skald], P1);
    let s = settle_targets(s, vec![]);
    assert_eq!(count_named(&s, P0, "Dwarf Berserker Token"), 0);
}

/// Codespell Cleric: "When this creature enters, if it was the second spell
/// you cast this turn, put a +1/+1 counter on target creature."
#[test]
fn codespell_cleric_counts_as_the_spell_it_was() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CODESPELL_CLERIC])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CODESPELL_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let cleric = s.find_on_battlefield(P0, &CODESPELL_CLERIC).unwrap();
    assert!(s.has_keyword(cleric, Keyword::Vigilance));

    // As the first spell of the turn: no trigger.
    let s = Scenario::new()
        .hand(P0, &[CODESPELL_CLERIC])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CODESPELL_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Foretells `card` (in P0's hand) paying with two of P0's lands, then
/// advances to P0's next main phase: the card is castable from exile.
fn foretold_next_turn(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && !o.tapped && o.card.is_land())
        .map(|o| o.id)
        .take(2)
        .collect();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = apply(
        s,
        GameAction::Foretell {
            player: P0,
            card: id,
            payment: Payment::tap(&lands),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let exiled = *s.exile.last().unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    (s, exiled)
}

/// Starnheim Unleashed: one Angel from hand; X Angels if it was foretold.
#[test]
fn starnheim_unleashed_makes_x_angels_when_foretold() {
    let angels = |s: &GameState| s.permanents().filter(|o| o.card.is_token).count();
    let s = Scenario::new()
        .hand(P0, &[STARNHEIM_UNLEASHED])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARNHEIM_UNLEASHED,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(angels(&s), 1);

    let s = Scenario::new()
        .hand(P0, &[STARNHEIM_UNLEASHED])
        .battlefield(P0, &[PLAINS; 7])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let (s, exiled) = foretold_next_turn(&s, &STARNHEIM_UNLEASHED);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = apply(
        &s,
        GameAction::cast(P0, exiled)
            .x(3)
            .payment(Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&plains)
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(angels(&s), 3);
}

/// Search for Glory: finds a legendary card, and gains 1 life per {S}
/// spent.
#[test]
fn search_for_glory_counts_snow_mana() {
    let s = Scenario::new()
        .hand(P0, &[SEARCH_FOR_GLORY])
        .battlefield(P0, &[SNOW_COVERED_PLAINS, SNOW_COVERED_PLAINS, PLAINS])
        .library(P0, &[GRIZZLY_BEARS, INGA_RUNE_EYES])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEARCH_FOR_GLORY,
        vec![],
        Payment::tap(&lands),
    ));
    let inga = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Inga Rune-Eyes")
        .unwrap();
    let s = choose(&s, P0, vec![inga]);
    assert!(s.find_in_hand(P0, &INGA_RUNE_EYES).is_some());
    assert_eq!(s.player(P0).life, 22);
}

// ---------------------------------------------------------------------------

/// Resplendent Marshal: "another" creature card: its own card in the
/// graveyard is never chosen when it dies.
#[test]
fn resplendent_marshal_cannot_exile_itself_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RESPLENDENT_MARSHAL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let marshal = s.find_on_battlefield(P0, &RESPLENDENT_MARSHAL).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(marshal)]);
    assert!(s.pending.is_none(), "no other creature card to choose");
    assert!(s.find_in_graveyard(P0, &RESPLENDENT_MARSHAL).is_some());
    assert!(s.exile.is_empty());
}

/// Sigrid, God-Favored: protection from God creatures only; a God that isn't
/// a creature can still target her.
#[test]
fn sigrid_has_protection_from_god_creatures_only() {
    let god = |creature: bool| {
        let id = OracleId::new(if creature { "test-god-c" } else { "test-god-n" });
        let base = if creature {
            CardDefinition::creature(id, "Test God", "{0}", &["God"], 1, 1)
        } else {
            CardDefinition::artifact(id, "Test God", "{0}").with_subtypes(&["God"])
        };
        base.with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: Test God deals 1 damage to target creature."),
        )
    };
    let build = |creature: bool| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SIGRID_GOD_FAVORED])
            .permanent(P1, god(creature))
            .build()
    };
    for (creature, allowed) in [(true, false), (false, true)] {
        let s = build(creature);
        let sigrid = s.find_on_battlefield(P0, &SIGRID_GOD_FAVORED).unwrap();
        let god = s.find_on_battlefield_named(P1, "Test God").unwrap();
        let i = ability_index(&s, god, "Test God deals 1 damage");
        let result = activate(
            &s,
            P1,
            god,
            i,
            vec![Target::Object(sigrid)],
            Payment::default(),
        );
        assert_eq!(result.is_ok(), allowed, "God creature: {creature}");
    }
}

/// Bound in Gold: the enchanted creature can't be tapped to crew a Vehicle.
#[test]
fn bound_in_gold_stops_crewing() {
    let s = Scenario::new()
        .battlefield(P0, &[CULTIVATORS_CARAVAN, SIEGE_WURM])
        .hand(P0, &[BOUND_IN_GOLD])
        .mana(P0, ManaType::White, 3)
        .build();
    let caravan = s.find_on_battlefield(P0, &CULTIVATORS_CARAVAN).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let crew = s
        .abilities_of(caravan)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 3")))
        .unwrap();
    let crew_with = |s: &GameState| {
        activate(
            s,
            P0,
            caravan,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![wurm])],
                ..Payment::from_pool()
            },
        )
    };
    assert!(crew_with(&s).is_ok(), "crewable before");
    let s = cast_settle(&s, &BOUND_IN_GOLD, vec![Target::Object(wurm)]);
    assert!(crew_with(&s).is_err(), "enchanted creatures can't crew");
}

/// Youthful Valkyrie: "another Angel you control enters" is any Angel
/// permanent, a noncreature changeling artifact too.
#[test]
fn youthful_valkyrie_grows_for_a_noncreature_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[YOUTHFUL_VALKYRIE])
        .hand(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let v = s.find_on_battlefield(P0, &YOUTHFUL_VALKYRIE).unwrap();
    let power = s.power(v).unwrap();
    let s = resolve_top(&cast(&s, P0, &FIRDOCH_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(v), Some(power + 1));
}
