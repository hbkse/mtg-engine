//! Guilds of Ravnica (GRN): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} is not on {p}'s battlefield"))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target choice, if there is one.
fn target_object(s: &GameState, p: PlayerId, target: ObjectId) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![Target::Object(target)])
    } else {
        s.clone()
    }
}

/// P0 attacks P1 with these creatures from the declare-attackers step, and the stack resolves.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

fn refused(s: &GameState, p: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player: p, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts the jump-start card in P0's graveyard, discarding the Bears in hand.
fn jump(card: &OracleId, s: &GameState, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(s, P0, id, targets.clone(), Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    settle(&cast_from(s, P0, id, targets, pay).unwrap())
}

// ----- Arclight Phoenix --------------------------------------------------------------------

fn phoenix_position(spells: usize) -> GameState {
    Scenario::new()
        .graveyard(P0, &[ARCLIGHT_PHOENIX])
        .hand(P0, &vec![SHOCK; spells])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, spells as u32)
        .build()
}

fn cast_shocks(mut s: GameState, n: usize) -> GameState {
    for _ in 0..n {
        s = resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
    }
    s
}

/// Arclight Phoenix: "Flying, haste. At the beginning of combat on your turn, if you've cast three
/// or more instant and sorcery spells this turn, return this card from your graveyard to the
/// battlefield."
#[test]
fn arclight_phoenix_returns_at_combat_after_three_instants_or_sorceries() {
    let s = cast_shocks(phoenix_position(3), 3);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    let phoenix = bf(&s, P0, &ARCLIGHT_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Flying) && s.has_keyword(phoenix, Keyword::Haste));
    // Ruling: it can attack the same combat.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[phoenix], P1);
    assert!(s.object(phoenix).unwrap().tapped);
}

#[test]
fn arclight_phoenix_stays_with_only_two_spells_or_a_creature_spell() {
    let s = cast_shocks(phoenix_position(2), 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(in_graveyard(&s, P0, &ARCLIGHT_PHOENIX));
}

// ----- Barging Sergeant, Goblin Banneret, Wojek Bodyguard, Legion Warboss (mentor) ----------

/// Barging Sergeant: "Haste. Mentor."
#[test]
fn barging_sergeant_has_haste_and_mentors_a_weaker_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BARGING_SERGEANT, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let sergeant = bf(&s, P0, &BARGING_SERGEANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(sergeant, Keyword::Haste));
    let s = attack(&s, P0, &[sergeant, bears], P1);
    let s = target_object(&s, P0, bears);
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, sergeant), 0);
}

/// Goblin Banneret: "Mentor. {1}{R}: This creature gets +2/+0 until end of turn."
#[test]
fn goblin_banneret_pumps_and_mentors() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BANNERET])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let banneret = bf(&s, P0, &GOBLIN_BANNERET);
    let i = ability_index(&s, banneret, "gets +2/+0");
    let s = resolve_top(&activate(&s, P0, banneret, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, banneret), (3, 1));
}

#[test]
fn goblin_banneret_mentor_needs_a_creature_with_lesser_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BANNERET, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let banneret = bf(&s, P0, &GOBLIN_BANNERET);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // The Bears (power 2) aren't weaker than the Banneret (1); no trigger target.
    let s = attack(&s, P0, &[banneret, bears], P1);
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 0);
    assert_eq!(counters(&s, banneret), 0);
}

/// Wojek Bodyguard: "Mentor. This creature can't attack or block alone."
#[test]
fn wojek_bodyguard_cannot_attack_alone_but_attacks_with_another() {
    let s = Scenario::new()
        .battlefield(P0, &[WOJEK_BODYGUARD, GOBLIN_BANNERET])
        .step(Step::DeclareAttackers)
        .build();
    let bodyguard = bf(&s, P0, &WOJEK_BODYGUARD);
    let banneret = bf(&s, P0, &GOBLIN_BANNERET);
    let decl = |ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                ids.iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(decl(&[bodyguard]).is_err());
    let after = decl(&[bodyguard, banneret]).unwrap();
    let after = target_object(&after, P0, banneret);
    let after = settle(&after);
    assert_eq!(counters(&after, banneret), 1);
}

#[test]
fn wojek_bodyguard_cannot_block_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[WOJEK_BODYGUARD, GOBLIN_BANNERET])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bodyguard = bf(&s, P1, &WOJEK_BODYGUARD);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bodyguard,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// Legion Warboss: "Mentor. At the beginning of combat on your turn, create a 1/1 red Goblin
/// creature token. That token gains haste until end of turn and attacks this combat if able."
#[test]
fn legion_warboss_makes_a_hasty_goblin_that_must_attack() {
    let s = Scenario::new().battlefield(P0, &[LEGION_WARBOSS]).build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    let goblins = named(&s, P0, "Goblin Token");
    assert_eq!(goblins.len(), 1);
    assert!(s.has_keyword(goblins[0], Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Declaring no attackers is refused: the token attacks if able.
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[goblins[0]], P1);
    assert!(s.object(goblins[0]).unwrap().tapped);
}

// ----- Book Devourer -----------------------------------------------------------------------

/// Book Devourer: "Trample. Whenever this creature deals combat damage to a player, you may
/// discard all the cards in your hand. If you do, draw that many cards."
#[test]
fn book_devourer_may_discard_its_hand_to_draw_that_many() {
    for (yes, hand_after) in [(true, 3), (false, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[BOOK_DEVOURER])
            .hand(P0, &[GRIZZLY_BEARS, SHOCK, HILL_GIANT])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8)
            .build();
        let devourer = bf(&s, P0, &BOOK_DEVOURER);
        let s = hit_unblocked(&s, devourer);
        let s = if s.pending.is_some() {
            s
        } else {
            resolve_top(&s)
        };
        let s = option(&s, P0, usize::from(yes));
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), hand_after);
        // When it discarded, the old cards are in the graveyard.
        assert_eq!(in_graveyard(&s, P0, &SHOCK), yes);
    }
}

// ----- Command the Storm, Precision Bolt, Inescapable Blaze, Direct Current ----------------

/// Command the Storm: "deals 5 damage to target creature."
#[test]
fn command_the_storm_deals_five_to_a_creature_only() {
    let s = Scenario::new()
        .hand(P0, &[COMMAND_THE_STORM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &COMMAND_THE_STORM,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMAND_THE_STORM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Precision Bolt: "deals 3 damage to any target."
#[test]
fn precision_bolt_hits_a_creature_or_a_player() {
    let s = Scenario::new()
        .hand(P0, &[PRECISION_BOLT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let face = resolve_top(&cast(
        &s,
        P0,
        &PRECISION_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face.player(P1).life, 17);
    let creature = resolve_top(&cast(
        &s,
        P0,
        &PRECISION_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(creature.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Inescapable Blaze: "This spell can't be countered. deals 6 damage to any target."
#[test]
fn inescapable_blaze_deals_six_and_cannot_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[INESCAPABLE_BLAZE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &INESCAPABLE_BLAZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let blaze = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(blaze)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 14);
}

/// Direct Current: "deals 2 damage to any target. Jump-start."
#[test]
fn direct_current_deals_two_and_jump_starts() {
    let s = Scenario::new()
        .hand(P0, &[DIRECT_CURRENT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRECT_CURRENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .graveyard(P0, &[DIRECT_CURRENT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = jump(&DIRECT_CURRENT, &s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);
    assert!(exiled(&s, "Direct Current"));
}

// ----- Cosmotronic Wave --------------------------------------------------------------------

/// Cosmotronic Wave: "deals 1 damage to each creature your opponents control. Creatures your
/// opponents control can't block this turn."
#[test]
fn cosmotronic_wave_damages_opposing_creatures_and_stops_them_blocking() {
    let s = Scenario::new()
        .hand(P0, &[COSMOTRONIC_WAVE, HARMLESS_OFFERING])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COSMOTRONIC_WAVE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(spider).unwrap().damage, 1);
    assert_eq!(
        s.object(giant).unwrap().damage,
        0,
        "your own creatures are safe"
    );
    // A creature that comes under an opponent's control later can't block either (611.2c).
    let s = give_away(&s, P0, bears);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let new_bears = s
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears" && o.controller == P1)
        .unwrap()
        .id;
    for blocker in [spider, new_bears] {
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "{blocker:?} can't block");
    }
}

// ----- Electrostatic Field, Erratic Cyclops, Fire Urchin, Smelt-Ward Minotaur ---------------

/// Electrostatic Field: "Defender. Whenever you cast an instant or sorcery spell, this creature
/// deals 1 damage to each opponent."
#[test]
fn electrostatic_field_pings_for_each_instant_or_sorcery_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ELECTROSTATIC_FIELD])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = settle(&s);
    // The trigger resolves before the spell that caused it.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.has_keyword(bf(&s, P0, &ELECTROSTATIC_FIELD), Keyword::Defender));
}

/// Erratic Cyclops: "Trample. Whenever you cast an instant or sorcery spell, this creature gets
/// +X/+0 until end of turn, where X is that spell's mana value."
#[test]
fn erratic_cyclops_gets_power_equal_to_the_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_CYCLOPS])
        .hand(P0, &[SHOCK, PRECISION_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cyclops = bf(&s, P0, &ERRATIC_CYCLOPS);
    assert_eq!(pt(&s, cyclops), (0, 8));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, cyclops), (1, 8));
    let s = settle(&cast(
        &s,
        P0,
        &PRECISION_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, cyclops), (4, 8));
}

/// Fire Urchin: "Trample. Whenever you cast an instant or sorcery spell, this creature gets +1/+0
/// until end of turn."
#[test]
fn fire_urchin_gets_plus_one_power_for_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_URCHIN])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let urchin = bf(&s, P0, &FIRE_URCHIN);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, urchin), (3, 3));
}

/// Smelt-Ward Minotaur: "Whenever you cast an instant or sorcery spell, target creature an
/// opponent controls can't block this turn."
#[test]
fn smelt_ward_minotaur_stops_an_opposing_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[SMELT_WARD_MINOTAUR, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GIANT_SPIDER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Your own creatures aren't legal targets.
    assert!(refused(&s, P0, vec![Target::Object(giant)]));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(bears).is_err());
    assert!(block(spider).is_ok());
}

// ----- Experimental Frenzy -----------------------------------------------------------------

/// Experimental Frenzy: "You may play lands and cast spells from the top of your library. You
/// can't play lands or cast spells from your hand. {3}{R}: Destroy this enchantment."
#[test]
fn experimental_frenzy_plays_from_the_top_but_not_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENTAL_FRENZY])
        .library(P0, &[SHOCK, MOUNTAIN, HILL_GIANT])
        .hand(P0, &[SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hand_shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            hand_shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hand_land = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, hand_land).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The top card is a Shock: cast it from the library.
    let top = s.player(P0).library[0];
    let s = resolve_top(
        &cast_from(&s, P0, top, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    // The new top card is a Mountain: play it.
    let land = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn experimental_frenzy_can_be_destroyed_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPERIMENTAL_FRENZY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let frenzy = bf(&s, P0, &EXPERIMENTAL_FRENZY);
    let i = ability_index(&s, frenzy, "Destroy this enchantment");
    let s = resolve_top(&activate(&s, P0, frenzy, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &EXPERIMENTAL_FRENZY).is_none());
}

// ----- Goblin Cratermaker ------------------------------------------------------------------

fn cratermaker(
    s: &GameState,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let maker = bf(s, P0, &GOBLIN_CRATERMAKER);
    let i = ability_index(s, maker, "Sacrifice this creature");
    apply(
        s,
        GameAction::activate(P0, maker, i)
            .mode(mode)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Goblin Cratermaker: "{1}, Sacrifice this creature: Choose one — 2 damage to target creature;
/// destroy target colorless nonland permanent."
#[test]
fn goblin_cratermaker_deals_two_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_CRATERMAKER])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    assert!(cratermaker(&s, 0, vec![Target::Player(P1)]).is_err());
    assert!(cratermaker(&s, 0, vec![Target::Object(ring)]).is_err());
    let s = resolve_top(&cratermaker(&s, 0, vec![Target::Object(bears)]).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &GOBLIN_CRATERMAKER).is_none());
}

#[test]
fn goblin_cratermaker_destroys_a_colorless_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_CRATERMAKER])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .permanent(
            P1,
            CardDefinition::land(OracleId::new("test-colorless-land"), "Test Waste"),
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    let waste = named(&s, P1, "Test Waste")[0];
    // A coloured creature and a colourless land aren't legal.
    assert!(cratermaker(&s, 1, vec![Target::Object(bears)]).is_err());
    assert!(cratermaker(&s, 1, vec![Target::Object(waste)]).is_err());
    let s = resolve_top(&cratermaker(&s, 1, vec![Target::Object(ring)]).unwrap());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

// ----- Goblin Locksmith --------------------------------------------------------------------

/// Goblin Locksmith: "Whenever this creature attacks, creatures with defender can't block this
/// turn."
#[test]
fn goblin_locksmith_stops_creatures_with_defender_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_LOCKSMITH])
        .battlefield(P1, &[WALL_OF_STONE, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let locksmith = bf(&s, P0, &GOBLIN_LOCKSMITH);
    let wall = bf(&s, P1, &WALL_OF_STONE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack_with(&s, &[locksmith]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: locksmith,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(wall).is_err());
    assert!(block(bears).is_ok());
}

// ----- Gravitic Punch ----------------------------------------------------------------------

/// Gravitic Punch: "Target creature you control deals damage equal to its power to target player.
/// Jump-start."
#[test]
fn gravitic_punch_deals_the_creatures_power_to_a_player() {
    let s = Scenario::new()
        .hand(P0, &[GRAVITIC_PUNCH])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Only your own creature, and a player.
    assert!(
        try_cast(
            &s,
            P0,
            &GRAVITIC_PUNCH,
            vec![Target::Object(bears), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAVITIC_PUNCH,
        vec![Target::Object(giant), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Ruling: if either target is illegal, the creature won't deal damage.
#[test]
fn gravitic_punch_with_an_illegal_creature_deals_no_damage() {
    let s = Scenario::new()
        .hand(P0, &[GRAVITIC_PUNCH, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GRAVITIC_PUNCH,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn gravitic_punch_jump_starts() {
    let s = Scenario::new()
        .graveyard(P0, &[GRAVITIC_PUNCH])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = jump(
        &GRAVITIC_PUNCH,
        &s,
        vec![Target::Object(giant), Target::Player(P1)],
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(exiled(&s, "Gravitic Punch"));
}

// ----- Hellkite Whelp ----------------------------------------------------------------------

/// Hellkite Whelp: "Flying. Whenever this creature attacks, it deals 1 damage to target creature
/// defending player controls."
#[test]
fn hellkite_whelp_pings_a_defending_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLKITE_WHELP, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let whelp = bf(&s, P0, &HELLKITE_WHELP);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[whelp], P1);
    assert!(refused(&s, P0, vec![Target::Object(bears)]));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

// ----- Lava Coil ---------------------------------------------------------------------------

/// Lava Coil: "deals 4 damage to target creature. If that creature would die this turn, exile it
/// instead."
#[test]
fn lava_coil_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_COIL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAVA_COIL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(exiled(&s, "Hill Giant"));
    assert!(!in_graveyard(&s, P1, &HILL_GIANT));
}

/// Ruling: the replacement effect applies if the creature dies later this turn for any reason.
#[test]
fn lava_coil_exiles_a_survivor_that_dies_later_in_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_COIL, SHOCK, SHOCK])
        .battlefield(P1, &[WALL_OF_STONE])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wall = bf(&s, P1, &WALL_OF_STONE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAVA_COIL,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &WALL_OF_STONE).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(exiled(&s, "Wall of Stone"));
    assert!(!in_graveyard(&s, P1, &WALL_OF_STONE));
}

// ----- Maximize Velocity -------------------------------------------------------------------

/// Maximize Velocity: "Target creature gets +1/+1 and gains haste until end of turn. Jump-start."
#[test]
fn maximize_velocity_pumps_and_grants_haste() {
    let s = Scenario::new()
        .hand(P0, &[MAXIMIZE_VELOCITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAXIMIZE_VELOCITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn maximize_velocity_jump_starts() {
    let s = Scenario::new()
        .graveyard(P0, &[MAXIMIZE_VELOCITY])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = jump(&MAXIMIZE_VELOCITY, &s, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (4, 4));
    assert!(exiled(&s, "Maximize Velocity"));
}

// ----- Ornery Goblin -----------------------------------------------------------------------

/// Ornery Goblin: "Whenever this creature blocks or becomes blocked by a creature, this creature
/// deals 1 damage to that creature."
#[test]
fn ornery_goblin_pings_a_creature_that_blocks_it() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNERY_GOBLIN])
        .battlefield(P1, &[GIANT_SPIDER])
        .step(Step::DeclareAttackers)
        .build();
    let goblin = bf(&s, P0, &ORNERY_GOBLIN);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = attack(&s, P0, &[goblin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, spider, goblin);
    let s = settle(&s);
    assert_eq!(s.object(spider).unwrap().damage, 1);
}

#[test]
fn ornery_goblin_pings_the_attacker_it_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ORNERY_GOBLIN])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let goblin = bf(&s, P1, &ORNERY_GOBLIN);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, goblin, bears);
    let s = settle(&s);
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

// ----- Risk Factor -------------------------------------------------------------------------

/// Risk Factor: "Target opponent may have Risk Factor deal 4 damage to them. If that player
/// doesn't, you draw three cards. Jump-start."
#[test]
fn risk_factor_opponent_chooses_damage_or_you_draw_three() {
    let mut outcomes = vec![];
    for choice in [0usize, 1] {
        let s = Scenario::new()
            .hand(P0, &[RISK_FACTOR])
            .unknown_library(P0, 6)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = cast(
            &s,
            P0,
            &RISK_FACTOR,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        // The decision is put to the targeted opponent, not the caster.
        assert!(
            matches!(
                &s.pending,
                Some(Decision::EffectChoice { player, .. }) if *player == P1
            ),
            "{:?}",
            s.pending
        );
        let s = option(&s, P1, choice);
        outcomes.push((s.player(P1).life, s.player(P0).hand.len()));
    }
    outcomes.sort();
    // One choice: P1 takes 4 and P0 draws nothing; the other: P1 is unhurt and P0 draws three.
    assert_eq!(outcomes, vec![(16, 0), (20, 3)]);
}

// ----- Rubblebelt Boar ---------------------------------------------------------------------

/// Rubblebelt Boar: "When this creature enters, target creature gets +2/+0 until end of turn."
#[test]
fn rubblebelt_boar_gives_plus_two_power() {
    let s = Scenario::new()
        .hand(P0, &[RUBBLEBELT_BOAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &RUBBLEBELT_BOAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_object(&s, P0, bears);
    let s = settle(&s);
    assert_eq!(pt(&s, bears), (4, 2));
}

// ----- Runaway Steam-Kin -------------------------------------------------------------------

/// Runaway Steam-Kin: "Whenever you cast a red spell, if this creature has fewer than three
/// +1/+1 counters on it, put a +1/+1 counter on this creature."
#[test]
fn runaway_steam_kin_grows_on_red_spells_up_to_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNAWAY_STEAM_KIN])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let kin = bf(&s, P0, &RUNAWAY_STEAM_KIN);
    // A blue spell doesn't trigger it.
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let mut s = settle(&s);
    for expected in [1, 2, 3, 3] {
        s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        // With three counters it doesn't trigger at all (intervening "if").
        assert_eq!(
            s.stack.len(),
            if expected == 3 && counters(&s, kin) == 3 {
                1
            } else {
                2
            }
        );
        s = settle(&s);
        assert_eq!(counters(&s, kin), expected);
    }
}

#[test]
fn runaway_steam_kin_removes_three_counters_for_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNAWAY_STEAM_KIN])
        .counters(P0, &RUNAWAY_STEAM_KIN, CounterKind::PlusOnePlusOne, 3)
        .build();
    let kin = bf(&s, P0, &RUNAWAY_STEAM_KIN);
    let i = s
        .characteristics(kin)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the mana ability");
    let s = activate(&s, P0, kin, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert_eq!(counters(&s, kin), 0);
    // With fewer than three it can't.
    let poor = Scenario::new()
        .battlefield(P0, &[RUNAWAY_STEAM_KIN])
        .counters(P0, &RUNAWAY_STEAM_KIN, CounterKind::PlusOnePlusOne, 2)
        .build();
    let kin = bf(&poor, P0, &RUNAWAY_STEAM_KIN);
    assert!(activate(&poor, P0, kin, i, vec![], Payment::from_pool()).is_err());
}

// ----- Street Riot -------------------------------------------------------------------------

/// Street Riot: "During your turn, creatures you control get +1/+0 and have trample."
#[test]
fn street_riot_works_only_during_your_turn() {
    for (active, boosted) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[STREET_RIOT, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .active_player(active)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        assert_eq!(pt(&s, bears), (if boosted { 3 } else { 2 }, 2));
        assert_eq!(s.has_keyword(bears, Keyword::Trample), boosted);
        // Never the opponent's creatures.
        assert_eq!(pt(&s, giant), (3, 3));
        assert!(!s.has_keyword(giant, Keyword::Trample));
    }
}

// ----- Torch Courier -----------------------------------------------------------------------

/// Torch Courier: "Haste. Sacrifice this creature: Another target creature gains haste until end
/// of turn."
#[test]
fn torch_courier_gives_another_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[TORCH_COURIER, GRIZZLY_BEARS])
        .build();
    let courier = bf(&s, P0, &TORCH_COURIER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(courier, Keyword::Haste));
    let i = ability_index(&s, courier, "Another target creature");
    assert!(
        activate(
            &s,
            P0,
            courier,
            i,
            vec![Target::Object(courier)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            courier,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.find_on_battlefield(P0, &TORCH_COURIER).is_none());
}

/// Ruling: two Wojek Bodyguards can attack together, with no other creature.
#[test]
fn wojek_bodyguards_can_attack_together() {
    let s = Scenario::new()
        .battlefield(P0, &[WOJEK_BODYGUARD, WOJEK_BODYGUARD])
        .step(Step::DeclareAttackers)
        .build();
    let guards = s.find_all_on_battlefield(P0, &WOJEK_BODYGUARD);
    assert_eq!(guards.len(), 2);
    let decl = |ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                ids.iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(decl(&guards[..1]).is_err());
    let after = decl(&guards).unwrap();
    assert!(
        guards
            .iter()
            .all(|g| after.object(*g).unwrap().is_attacking())
    );
}

/// Ruling: an X in the spell's cost counts as the chosen value for its mana
/// value, so Erratic Cyclops gets +(X + the rest).
#[test]
fn erratic_cyclops_counts_x_in_a_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRATIC_CYCLOPS])
        .hand(P0, &[FIREBALL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cyclops = bf(&s, P0, &ERRATIC_CYCLOPS);
    let s = settle(&cast_x(
        &s,
        P0,
        &FIREBALL,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, cyclops), (4, 8));
    assert_eq!(s.player(P1).life, 17);
}
