//! Behaviour tests for the red Kaldheim (KHM) cards, each checked against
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

fn declare_step() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

fn attack_from_step(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

/// Foretells `card` from P0's hand (paying {2} from the lands), then runs to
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
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    (g.s, foretold)
}

// ---------------------------------------------------------------------------
// Basalt Ravager

/// "When this creature enters, it deals X damage to any target, where X is
/// the greatest number of creatures you control that have a creature type in
/// common."
#[test]
fn basalt_ravager_counts_creatures_sharing_a_type() {
    let s = Scenario::new()
        .hand(P0, &[BASALT_RAVAGER])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &BASALT_RAVAGER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18, "two Giants");
}

#[test]
fn basalt_ravager_alone_deals_one() {
    let s = Scenario::new()
        .hand(P0, &[BASALT_RAVAGER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BASALT_RAVAGER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

// ---------------------------------------------------------------------------
// Breakneck Berserker

#[test]
fn breakneck_berserker_has_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BREAKNECK_BERSERKER])
        .build();
    let berserker = s.find_on_battlefield(P0, &BREAKNECK_BERSERKER).unwrap();
    assert!(s.has_keyword(berserker, Keyword::Haste));
}

// ---------------------------------------------------------------------------
// Calamity Bearer

/// "If a Giant source you control would deal damage to a permanent or
/// player, it deals double that damage to that permanent or player instead."
#[test]
fn calamity_bearer_doubles_damage_from_your_giants_only() {
    let s = declare_step()
        .battlefield(P0, &[CALAMITY_BEARER, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[giant, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 20 - 6 - 2);
}

#[test]
fn calamity_bearer_ignores_the_opponents_giants() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CALAMITY_BEARER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 17);
}

// ---------------------------------------------------------------------------
// Cinderheart Giant

/// "When this creature dies, it deals 7 damage to a creature an opponent
/// controls chosen at random."
#[test]
fn cinderheart_giant_hits_a_random_opposing_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERHEART_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BAKE_INTO_A_PIE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &CINDERHEART_GIANT).unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn cinderheart_giant_does_nothing_without_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERHEART_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[BAKE_INTO_A_PIE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &CINDERHEART_GIANT).unwrap();
    let s = cast_settle(&s, &BAKE_INTO_A_PIE, vec![Target::Object(giant)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Craven Hulk

/// "This creature can't block alone."
#[test]
fn craven_hulk_blocks_only_with_another_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAVEN_HULK, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .build();
    let hulk = s.find_on_battlefield(P0, &CRAVEN_HULK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[lions, giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_blocks = |blocks: Vec<BlockDeclaration>| {
        apply(
            &s,
            GameAction::declare_blockers(P0, blocks).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_blocks(vec![BlockDeclaration {
            blocker: hulk,
            attacker: lions
        }])
        .is_err(),
        "alone"
    );
    assert!(
        try_blocks(vec![
            BlockDeclaration {
                blocker: hulk,
                attacker: lions
            },
            BlockDeclaration {
                blocker: bears,
                attacker: giant
            },
        ])
        .is_ok()
    );
}

// ---------------------------------------------------------------------------
// Crush the Weak

/// "Crush the Weak deals 2 damage to each creature. If a creature dealt
/// damage this way would die this turn, exile it instead."
#[test]
fn crush_the_weak_exiles_the_creatures_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[CRUSH_THE_WEAK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &CRUSH_THE_WEAK, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

// ---------------------------------------------------------------------------
// Demon Bolt

#[test]
fn demon_bolt_deals_four_damage_to_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEMON_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEMON_BOLT,
            vec![Target::Object(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_settle(&s, &DEMON_BOLT, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// "Foretell {R}": foretold for {2}, cast on a later turn for {R}.
#[test]
fn demon_bolt_can_be_foretold() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DEMON_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[MOUNTAIN; 6])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let (s, foretold) = foretell_and_wait(&s, &DEMON_BOLT, &lands);
    let s = settle(
        &cast_from(
            &s,
            P0,
            foretold,
            vec![Target::Object(angel)],
            Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&lands[2..])
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ---------------------------------------------------------------------------
// Doomskar Titan

#[test]
fn doomskar_titan_pumps_and_hastes_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DOOMSKAR_TITAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_settle(&s, &DOOMSKAR_TITAN, vec![]);
    let titan = s.find_on_battlefield(P0, &DOOMSKAR_TITAN).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(titan), Some(5));
    assert!(s.has_keyword(titan, Keyword::Haste));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Haste));
}

// ---------------------------------------------------------------------------
// Dual Strike

/// "When you next cast an instant or sorcery spell with mana value 4 or less
/// this turn, copy that spell." Only that next one.
#[test]
fn dual_strike_copies_the_next_cheap_spell_once() {
    let s = Scenario::new()
        .hand(P0, &[DUAL_STRIKE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_settle(&s, &DUAL_STRIKE, vec![]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = s;
    // The copy trigger: keep the same targets if asked.
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            // Keep the same target for the copy ("new targets" or its
            // trigger's targets).
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 14, "the spell and its copy");
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 11, "the next one isn't copied");
}

// ---------------------------------------------------------------------------
// Dwarven Hammer

/// "When this Equipment enters, you may pay {2}. If you do, create a 2/1 red
/// Dwarf Berserker creature token, then attach this Equipment to it.
/// Equipped creature gets +3/+0 and has trample."
#[test]
fn dwarven_hammer_makes_an_equipped_dwarf_when_you_pay() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_HAMMER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &DWARVEN_HAMMER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let dwarf = s
        .permanents()
        .find(|o| o.card.name == "Dwarf Berserker Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(dwarf), Some(5));
    assert!(s.has_keyword(dwarf, Keyword::Trample));
}

#[test]
fn dwarven_hammer_does_nothing_if_you_do_not_pay() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_HAMMER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &DWARVEN_HAMMER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P0, None));
    assert_eq!(count_named(&s, P0, "Dwarf Berserker Token"), 0);
}

// ---------------------------------------------------------------------------
// Dwarven Reinforcements

#[test]
fn dwarven_reinforcements_makes_two_dwarves() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_REINFORCEMENTS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast_settle(&s, &DWARVEN_REINFORCEMENTS, vec![]);
    assert_eq!(count_named(&s, P0, "Dwarf Berserker Token"), 2);
}

// ---------------------------------------------------------------------------
// Fearless Liberator, Fearless Pup, Hagi Mob: boast

#[test]
fn fearless_liberator_boast_makes_a_dwarf() {
    let s = declare_step()
        .battlefield(P0, &[FEARLESS_LIBERATOR])
        .mana(P0, ManaType::Red, 6)
        .build();
    let liberator = s.find_on_battlefield(P0, &FEARLESS_LIBERATOR).unwrap();
    let index = ability_index(&s, liberator, "Boast");
    assert!(activate(&s, P0, liberator, index, vec![], Payment::from_pool()).is_err());
    let s = attack_from_step(&s, &[liberator]);
    let s = settle(&activate(&s, P0, liberator, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Dwarf Berserker Token"), 1);
    assert!(activate(&s, P0, liberator, index, vec![], Payment::from_pool()).is_err());
}

#[test]
fn fearless_pup_boast_pumps_it() {
    let s = declare_step()
        .battlefield(P0, &[FEARLESS_PUP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let pup = s.find_on_battlefield(P0, &FEARLESS_PUP).unwrap();
    assert!(s.has_keyword(pup, Keyword::FirstStrike));
    let index = ability_index(&s, pup, "Boast");
    let s = attack_from_step(&s, &[pup]);
    let s = settle(&activate(&s, P0, pup, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(pup), Some(3));
}

#[test]
fn hagi_mob_boast_pings_any_target() {
    let s = declare_step()
        .battlefield(P0, &[HAGI_MOB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mob = s.find_on_battlefield(P0, &HAGI_MOB).unwrap();
    let index = ability_index(&s, mob, "Boast");
    let s = attack_from_step(&s, &[mob]);
    let s = settle(
        &activate(
            &s,
            P0,
            mob,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

// ---------------------------------------------------------------------------
// Frost Bite

/// "Frost Bite deals 2 damage to target creature or planeswalker. If you
/// control three or more snow permanents, it deals 3 damage instead."
#[test]
fn frost_bite_deals_two_or_three_with_snow_permanents() {
    let build = |snow: usize| {
        Scenario::new()
            .hand(P0, &[FROST_BITE])
            .battlefield(P0, &vec![SNOW_COVERED_FOREST; snow])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(2);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &FROST_BITE, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    let s = build(3);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(&s, &FROST_BITE, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

// ---------------------------------------------------------------------------
// Goldspan Dragon

/// "Whenever this creature attacks or becomes the target of a spell, create
/// a Treasure token."
#[test]
fn goldspan_dragon_makes_a_treasure_when_it_attacks() {
    let s = declare_step().battlefield(P0, &[GOLDSPAN_DRAGON]).build();
    let dragon = s.find_on_battlefield(P0, &GOLDSPAN_DRAGON).unwrap();
    let s = attack_from_step(&s, &[dragon]);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

#[test]
fn goldspan_dragon_makes_a_treasure_when_a_spell_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOLDSPAN_DRAGON])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let dragon = s.find_on_battlefield(P0, &GOLDSPAN_DRAGON).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// "Treasures you control have '{T}, Sacrifice this artifact: Add two mana
/// of any one color.'" Yours do, the opponent's don't.
#[test]
fn goldspan_dragon_makes_your_treasures_add_two_mana() {
    let treasure = || cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[GOLDSPAN_DRAGON])
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .map(|o| o.id)
        .unwrap();
    let theirs = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Treasure Token")
        .map(|o| o.id)
        .unwrap();
    let mana_abilities = |s: &GameState, id: ObjectId| -> Vec<usize> {
        s.abilities_of(id)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
            .map(|(i, _)| i)
            .collect()
    };
    let produced = |s: &GameState, player: PlayerId, id: ObjectId, i: usize| -> u32 {
        let after = activate_for_mana(s, player, id, i, Payment::default(), ManaType::Red).unwrap();
        after.player(player).mana_pool.total()
    };
    let mine_amounts: Vec<u32> = mana_abilities(&s, mine)
        .into_iter()
        .map(|i| produced(&s, P0, mine, i))
        .collect();
    assert!(
        mine_amounts.contains(&1) && mine_amounts.contains(&2),
        "{mine_amounts:?}"
    );
    let theirs_abilities = mana_abilities(&s, theirs);
    assert_eq!(theirs_abilities.len(), 1);
}

fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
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

/// Immersturm Raider.
#[test]
fn immersturm_raider_may_loot_when_it_enters() {
    for discard in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[IMMERSTURM_RAIDER, FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &IMMERSTURM_RAIDER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = if discard {
            choose(&s, P0, vec![forest])
        } else {
            choose(&s, P0, vec![])
        };
        assert_eq!(s.find_in_graveyard(P0, &FOREST).is_some(), discard);
        // Discarding replaced the Forest with a card.
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P0).library.len(), if discard { 2 } else { 3 });
    }
}

/// Magda, Brazen Outlaw.
#[test]
fn magda_pumps_other_dwarves_and_makes_treasures_when_they_tap() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAGDA_BRAZEN_OUTLAW, VAULT_ROBBER, GRIZZLY_BEARS])
        .battlefield(P1, &[VAULT_ROBBER])
        .build();
    let magda = s.find_on_battlefield(P0, &MAGDA_BRAZEN_OUTLAW).unwrap();
    let robber = s.find_on_battlefield(P0, &VAULT_ROBBER).unwrap();
    let theirs = s.find_on_battlefield(P1, &VAULT_ROBBER).unwrap();
    assert_eq!(pt(&s, magda), (Some(2), Some(1)));
    assert_eq!(pt(&s, robber), (Some(2), Some(3)));
    assert_eq!(pt(&s, theirs), (Some(1), Some(3)));
    // Two Dwarves tap to attack: two Treasures.
    let s = attack(&s, P0, &[magda, robber], P1);
    let s = settle_targets(s, vec![]);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);
}

#[test]
fn magda_ignores_other_creatures_tapping() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAGDA_BRAZEN_OUTLAW, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = settle_targets(s, vec![]);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

#[test]
fn magda_sacrifices_five_treasures_to_fetch_an_artifact_or_dragon() {
    let mut sc = Scenario::new()
        .battlefield(P0, &[MAGDA_BRAZEN_OUTLAW])
        .library(P0, &[GRIZZLY_BEARS, SOL_RING, SHIVAN_DRAGON]);
    for _ in 0..5 {
        sc = sc.permanent(P0, treasure());
    }
    let s = sc.build();
    let magda = s.find_on_battlefield(P0, &MAGDA_BRAZEN_OUTLAW).unwrap();
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, magda, "Search your library");
    let pay = |n: usize| Payment {
        additional: treasures[..n]
            .iter()
            .map(|t| AdditionalCost::Sacrifice(*t))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, magda, i, vec![], pay(4)).is_err());
    let s = resolve_top(&activate(&s, P0, magda, i, vec![], pay(5)).unwrap());
    let dragon = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
}

/// Provoke the Trolls.
#[test]
fn provoke_the_trolls_pumps_a_creature_it_damages() {
    let s = Scenario::new()
        .hand(P0, &[PROVOKE_THE_TROLLS, PROVOKE_THE_TROLLS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let hit = resolve_top(&cast(
        &s,
        P0,
        &PROVOKE_THE_TROLLS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&hit, angel), (Some(9), Some(4)));
    // A player takes the damage without any pump.
    let face = resolve_top(&cast(
        &s,
        P0,
        &PROVOKE_THE_TROLLS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face.player(P1).life, 17);
    assert_eq!(pt(&face, angel), (Some(4), Some(4)));
}

/// Quakebringer.
#[test]
fn quakebringer_stops_opponents_gaining_life() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[HEALING_SALVE])
        .battlefield(P0, &[QUAKEBRINGER])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P1,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 20);
}

fn upkeep_of_p0(board: &[OracleId], graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, board)
        .graveyard(P0, graveyard)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| {
        (s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.stack.is_empty())
            || !s.stack.is_empty()
    })
}

#[test]
fn quakebringer_burns_each_opponent_at_your_upkeep() {
    let s = upkeep_of_p0(&[QUAKEBRINGER], &[]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn quakebringer_works_from_the_graveyard_only_with_a_giant() {
    let with = upkeep_of_p0(&[HILL_GIANT], &[QUAKEBRINGER]);
    assert_eq!(with.stack.len(), 1);
    let with = resolve_top(&with);
    assert_eq!(with.player(P1).life, 18);
    let without = upkeep_of_p0(&[GRIZZLY_BEARS], &[QUAKEBRINGER]);
    assert!(without.stack.is_empty());
    assert_eq!(without.player(P1).life, 20);
}

/// Run Amok.
#[test]
fn run_amok_needs_an_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[RUN_AMOK])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &RUN_AMOK,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUN_AMOK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Rune of Speed.
#[test]
fn rune_of_speed_pumps_and_hastes_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_SPEED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNE_OF_SPEED,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn rune_of_speed_on_an_equipment_gives_the_equipped_creature_the_bonus() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHINING_ARMOR, P0, &GRIZZLY_BEARS)
        .attached(P0, &RUNE_OF_SPEED, P0, &SHINING_ARMOR)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Shining Armor gives +0/+2 and Rune +1/+0.
    assert_eq!(pt(&s, bears), (Some(3), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Shackles of Treachery.
#[test]
fn shackles_of_treachery_steals_untaps_and_hastes() {
    let s = Scenario::new()
        .hand(P0, &[SHACKLES_OF_TREACHERY])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P1, &SHINING_ARMOR, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHACKLES_OF_TREACHERY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn shackles_of_treachery_destroys_an_attached_equipment_when_it_deals_damage() {
    let s = Scenario::new()
        .hand(P0, &[SHACKLES_OF_TREACHERY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &SHINING_ARMOR, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHACKLES_OF_TREACHERY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let armor = s.find_on_battlefield(P1, &SHINING_ARMOR).unwrap();
    let s = settle_targets(s, vec![Target::Object(armor)]);
    assert!(s.find_on_battlefield(P1, &SHINING_ARMOR).is_none());
}

/// Smashing Success.
#[test]
fn smashing_success_makes_a_treasure_only_for_an_artifact() {
    for (target, treasures) in [(SOL_RING, 1), (FOREST, 0)] {
        let s = Scenario::new()
            .hand(P0, &[SMASHING_SUCCESS])
            .battlefield(P1, std::slice::from_ref(&target))
            .mana(P0, ManaType::Red, 4)
            .build();
        let t = s.find_on_battlefield(P1, &target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SMASHING_SUCCESS,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &target).is_none());
        assert_eq!(count_named(&s, P0, "Treasure Token"), treasures);
    }
}

/// Squash.
#[test]
fn squash_costs_three_less_with_a_giant() {
    for (field, mana, ok) in [
        (vec![HILL_GIANT], 2, true),
        (vec![GRIZZLY_BEARS], 2, false),
        (vec![GRIZZLY_BEARS], 5, true),
    ] {
        let s = Scenario::new()
            .hand(P0, &[SQUASH])
            .battlefield(P0, &field)
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, mana - 1)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let r = try_cast(
            &s,
            P0,
            &SQUASH,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        );
        assert_eq!(r.is_ok(), ok, "{field:?} with {mana}");
        if let Ok(r) = r {
            assert!(
                resolve_top(&r)
                    .find_in_graveyard(P1, &SERRA_ANGEL)
                    .is_some()
            );
        }
    }
}

/// Tormentor's Helm.
#[test]
fn tormentors_helm_pings_the_defending_player_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TORMENTORS_HELM, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    let s = settle_targets(s, vec![]);
    assert_eq!(s.player(P1).life, 19);
}

/// Tuskeri Firewalker.
#[test]
fn tuskeri_firewalker_boasts_to_exile_a_playable_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TUSKERI_FIREWALKER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = s.find_on_battlefield(P0, &TUSKERI_FIREWALKER).unwrap();
    let i = ability_index(&s, walker, "Boast");
    let s = attack(&s, P0, &[walker], P1);
    let s = resolve_top(&activate(&s, P0, walker, i, vec![], Payment::from_pool()).unwrap());
    let forest = exiled(&s, &FOREST);
    assert_eq!(s.player(P0).library.len(), 1);
    // It can be played this turn (once main phase comes; here: not a land
    // drop during combat).
    assert!(s.object(forest).is_some());
}

/// Vault Robber.
#[test]
fn vault_robber_exiles_a_creature_card_for_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[VAULT_ROBBER])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let robber = s.find_on_battlefield(P0, &VAULT_ROBBER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, robber, "Create a Treasure");
    let pay = |c| Payment {
        additional: vec![AdditionalCost::Exile(c)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, robber, i, vec![], pay(bolt)).is_err());
    let s = resolve_top(&activate(&s, P0, robber, i, vec![], pay(bears)).unwrap());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Surtland Flinger.
fn flinger(sacrifice: OracleId) -> GameState {
    flinger_after(sacrifice, None)
}

/// Surtland Flinger, after Amoeboid Changeling's ability `change` ("gains
/// all creature types" or "loses ...") resolved on the creature to throw.
fn flinger_after(sacrifice: OracleId, change: Option<&str>) -> GameState {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(
            P0,
            &[SURTLAND_FLINGER, sacrifice.clone(), AMOEBOID_CHANGELING],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = match change {
        None => s,
        Some(change) => {
            let changeling = s.find_on_battlefield(P0, &AMOEBOID_CHANGELING).unwrap();
            let victim = s.find_on_battlefield(P0, &sacrifice).unwrap();
            let i = ability_index(&s, changeling, change);
            let target = vec![Target::Object(victim)];
            resolve_top(&activate(&s, P0, changeling, i, target, Payment::default()).unwrap())
        }
    };
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let flinger = s.find_on_battlefield(P0, &SURTLAND_FLINGER).unwrap();
    let s = attack(&s, P0, &[flinger], P1);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let victim = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&sacrifice))
        .unwrap()
        .id;
    let s = choose(&s, P0, vec![victim]);
    settle_targets(s, vec![Target::Player(P1)])
}

#[test]
fn surtland_flinger_throws_a_creature_for_its_power() {
    let s = flinger(SHIVAN_DRAGON);
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_in_graveyard(P0, &SHIVAN_DRAGON).is_some());
}

#[test]
fn surtland_flinger_doubles_for_a_giant() {
    let s = flinger(HILL_GIANT);
    assert_eq!(s.player(P1).life, 14);
}

/// "If the sacrificed creature was a Giant" judges the creature as it last
/// existed on the battlefield (rule 608.2h): a Bear that was every creature
/// type there counts, a Giant that had lost its creature types doesn't, though
/// in the graveyard each is only its printed self.
#[test]
fn surtland_flinger_judges_the_sacrificed_creature_as_it_last_existed() {
    let s = flinger_after(GRIZZLY_BEARS, Some("gains all creature types"));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 16, "2 doubled: the Bears were a Giant");
    let s = flinger_after(HILL_GIANT, Some("loses all creature types"));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 17, "3, not doubled: no longer a Giant");
}

/// Bearded Axe.
#[test]
fn bearded_axe_counts_dwarves_equipment_and_vehicles() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                VAULT_ROBBER,
                HAUNTED_HELLRIDE,
                GILDED_ASSAULT_CART,
            ],
        )
        .battlefield(P1, &[VAULT_ROBBER])
        .attached(P0, &BEARDED_AXE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Dwarf, two Vehicles and the Axe itself: +4/+4.
    assert_eq!(pt(&s, bears), (Some(6), Some(6)));
}

/// Fire Giant's Fury.
#[test]
fn fire_giants_fury_exiles_cards_for_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[FIRE_GIANTS_FURY])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Only a Giant is a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &FIRE_GIANTS_FURY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRE_GIANTS_FURY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, giant), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.exile.len(), 5);
}

/// Gilded Assault Cart.
#[test]
fn gilded_assault_cart_crews_and_returns_for_two_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[GILDED_ASSAULT_CART, GRIZZLY_BEARS])
        .build();
    let cart = s.find_on_battlefield(P0, &GILDED_ASSAULT_CART).unwrap();
    assert_eq!(
        s.characteristics(cart).unwrap().power,
        Some(5),
        "a noncreature Vehicle"
    );
    let s = Scenario::new()
        .graveyard(P0, &[GILDED_ASSAULT_CART])
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .build();
    let cart = s.find_in_graveyard(P0, &GILDED_ASSAULT_CART).unwrap();
    let i = ability_index(&s, cart, "Return this card");
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let pay = |n: usize| Payment {
        additional: treasures[..n]
            .iter()
            .map(|t| AdditionalCost::Sacrifice(*t))
            .collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, cart, i, vec![], pay(1)).is_err());
    let s = resolve_top(&activate(&s, P0, cart, i, vec![], pay(2)).unwrap());
    assert!(s.find_in_hand(P0, &GILDED_ASSAULT_CART).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Toralf, God of Fury: excess noncombat damage to a creature an opponent
/// controls is dealt again, the excess of it, to another target.
#[test]
fn toralf_deals_the_excess_again() {
    let s = Scenario::new()
        .battlefield(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19, "3 damage to a 2/2: 1 excess");
}

/// Toralf's Hammer: the equipped creature's granted ability unattaches the
/// Hammer as a cost, the Hammer deals 3 damage, and returns to its owner's
/// hand; +3/+0 only for a legendary creature.
#[test]
fn toralfs_hammer_is_thrown_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &TORALF_GOD_OF_FURY_TORALFS_HAMMER,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let hammer = s
        .find_on_battlefield(P0, &TORALF_GOD_OF_FURY_TORALFS_HAMMER)
        .unwrap();
    let equip = ability_index(&s, hammer, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(2), "not legendary: no bonus");
    let throw = ability_index(&s, bears, "Unattach Toralf's Hammer");
    let s = activate(
        &s,
        P0,
        bears,
        throw,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.object(hammer).unwrap().attached_to, None);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.find_in_hand(P0, &TORALF_GOD_OF_FURY_TORALFS_HAMMER)
            .is_some()
    );
}

/// Ruling: "Toralf's Hammer is the source of the damage." Destroyed in
/// response, it still deals the damage as it last existed (rules 113.7a,
/// 608.2h), and isn't returned from the graveyard.
#[test]
fn toralfs_hammer_destroyed_in_response_still_deals_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHATTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = Scenario::new()
        .hand(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER])
        .add_to(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &TORALF_GOD_OF_FURY_TORALFS_HAMMER,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let hammer = s
        .find_on_battlefield(P0, &TORALF_GOD_OF_FURY_TORALFS_HAMMER)
        .unwrap();
    let equip = ability_index(&s, hammer, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 2)
        .add_to(&s);
    let throw = ability_index(&s, bears, "Unattach Toralf's Hammer");
    let s = activate(
        &s,
        P0,
        bears,
        throw,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHATTER,
        vec![Target::Object(hammer)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P0, &TORALF_GOD_OF_FURY_TORALFS_HAMMER)
            .is_some()
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        17,
        "the Hammer dealt it as it last existed"
    );
    assert!(
        s.find_in_graveyard(P0, &TORALF_GOD_OF_FURY_TORALFS_HAMMER)
            .is_some(),
        "not returned"
    );
}

/// Arni Brokenbrow: after attacking, boast to make its base power 1 plus
/// the greatest power among your other creatures until end of turn.
#[test]
fn arni_brokenbrow_boasts_its_base_power() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNI_BROKENBROW, CRAW_WURM, MOUNTAIN])
        .library(P0, &[MOUNTAIN; 3])
        .library(P1, &[MOUNTAIN; 3])
        .build();
    let arni = s.find_on_battlefield(P0, &ARNI_BROKENBROW).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, arni, "Boast");
    assert!(
        activate(&s, P0, arni, i, vec![], Payment::tap(&[mountain])).is_err(),
        "only after attacking"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[arni], P1);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = resolve_top(&activate(&s, P0, arni, i, vec![], Payment::tap(&[mountain])).unwrap());
    let s = option(&s, P0, 1);
    assert_eq!(s.power(arni), Some(7), "1 plus Craw Wurm's 6");
    assert_eq!(s.toughness(arni), Some(3));
}

/// Open the Omenpaths: two mana of one color and two of another, only for
/// creature or enchantment spells; or creatures you control get +1/+0.
#[test]
fn open_the_omenpaths_adds_two_and_two() {
    let s = Scenario::new()
        .hand(P0, &[OPEN_THE_OMENPATHS, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OPEN_THE_OMENPATHS,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let pick = |s: &GameState, m: ManaType| {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a mana choice: {:?}", s.pending)
        };
        option(s, P0, options.iter().position(|o| *o == m).unwrap())
    };
    let s = pick(&s, ManaType::Green);
    let s = pick(&s, ManaType::Red);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "not for an instant"
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());

    let s = Scenario::new()
        .hand(P0, &[OPEN_THE_OMENPATHS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OPEN_THE_OMENPATHS,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.power(bears), Some(3));
}

/// Tibalt's Trickery: counters the spell; its controller mills 1–3 at
/// random, then exiles until a nonland card with a different name than the
/// countered spell, which they may cast free; the rest go to the bottom.
#[test]
fn tibalts_trickery_digs_for_a_different_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(
            P1,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                ISLAND,
                LIGHTNING_BOLT,
                SHOCK,
                FOREST,
            ],
        )
        .hand(P0, &[TIBALTS_TRICKERY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &TIBALTS_TRICKERY,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // P1 is offered Shock.
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::CastIfAble { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the cast offer: {:?}", s.pending);
    };
    assert_eq!(*player, P1);
    let shock = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Shock")
        .expect("Shock exiled");
    let _ = shock;
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P0).life, 20, "the Bolt was countered");
    assert!(s.exile.is_empty(), "the exiled cards went to the bottom");
    let library: Vec<String> = s
        .player(P1)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert!(
        library.ends_with(&["Shock".to_string()])
            || library.iter().rev().take(3).any(|n| n == "Shock")
    );
    assert_eq!(library.first().map(String::as_str), Some("Forest"));
}

/// Reckless Crew: X tokens (Vehicles plus Equipment you control), and for
/// each of them you may attach an Equipment; one Equipment goes on one
/// token only.
#[test]
fn reckless_crew_equips_its_dwarves() {
    let s = Scenario::new()
        .hand(P0, &[RECKLESS_CREW])
        .battlefield(P0, &[CULTIVATORS_CARAVAN, SHORT_SWORD])
        .mana(P0, ManaType::Red, 4)
        .build();
    let sword = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    let s = resolve_top(&cast(&s, P0, &RECKLESS_CREW, vec![], Payment::from_pool()));
    let dwarves: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(dwarves.len(), 2, "a Vehicle and an Equipment");
    // The first Dwarf gets the Short Sword; none is left for the second.
    let s = choose(&s, P0, vec![sword]);
    let s = advance_until(&s, |s| {
        s.pending.is_none() || !matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![]),
        _ => s,
    };
    assert_eq!(s.object(sword).unwrap().attached_to, Some(dwarves[0]));
}

/// Dragonkin Berserker, Birgi and Frenzied Raider: the boast costs {1} less
/// per Dragon, may be activated twice during your turn with Birgi, and each
/// activation grows the Raider.
#[test]
fn dragonkin_berserker_boasts_twice_with_birgi() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                DRAGONKIN_BERSERKER,
                BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY,
                FRENZIED_RAIDER,
            ],
        )
        .mana(P0, ManaType::Red, 9)
        .build();
    let berserker = s.find_on_battlefield(P0, &DRAGONKIN_BERSERKER).unwrap();
    let raider = s.find_on_battlefield(P0, &FRENZIED_RAIDER).unwrap();
    let s = attack(&s, P0, &[berserker], P1);
    let i = ability_index(&s, berserker, "Boast");
    // {4}{R}: five mana, then a Dragon.
    let s = advance_until(
        &activate(&s, P0, berserker, i, vec![], Payment::from_pool()).unwrap(),
        |s| s.stack.is_empty(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    // With a Dragon, {3}{R}; and a second boast this turn (Birgi).
    let s = advance_until(
        &activate(&s, P0, berserker, i, vec![], Payment::from_pool()).expect("twice with Birgi"),
        |s| s.stack.is_empty(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let dragons = s.permanents().filter(|o| o.card.is_token).count();
    assert_eq!(dragons, 2);
    assert_eq!(
        s.object(raider)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Harnfel, Horn of Bounty: discard a card to exile the top two cards,
/// playable this turn.
#[test]
fn harnfel_exiles_two_to_play() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY,
                LIGHTNING_BOLT,
            ],
        )
        .library(P0, &[MOUNTAIN, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let horn = s
        .find_on_battlefield(P0, &BIRGI_GOD_OF_STORYTELLING_HARNFEL_HORN_OF_BOUNTY)
        .unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            horn,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bolt)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    let mountain = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Mountain")
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Tundra Fumarole: 4 damage; {C} for each {S} spent, kept this turn.
#[test]
fn tundra_fumarole_adds_colorless_for_snow() {
    let s = Scenario::new()
        .hand(P0, &[TUNDRA_FUMAROLE])
        .battlefield(
            P0,
            &[SNOW_COVERED_MOUNTAIN, SNOW_COVERED_MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNDRA_FUMAROLE,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    assert!(s.object(bears).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

// ---------------------------------------------------------------------------

/// Arni Brokenbrow: the boast is optional, and with no other creature its
/// base power becomes 1.
#[test]
fn arni_brokenbrow_may_decline_and_uses_one_with_no_other_creature() {
    let build = |others: &[OracleId]| {
        let mut cards = vec![ARNI_BROKENBROW, MOUNTAIN];
        cards.extend_from_slice(others);
        let s = declare_step().battlefield(P0, &cards).build();
        let arni = s.find_on_battlefield(P0, &ARNI_BROKENBROW).unwrap();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let i = ability_index(&s, arni, "Boast");
        let s = attack_from_step(&s, &[arni]);
        let s = resolve_top(&activate(&s, P0, arni, i, vec![], Payment::tap(&[mountain])).unwrap());
        (s, arni)
    };
    let (s, arni) = build(&[CRAW_WURM]);
    let s = option(&s, P0, 0);
    assert_eq!(s.power(arni), Some(3), "declined");
    let (s, arni) = build(&[]);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(arni), Some(1), "1 plus nothing");
}

/// Dual Strike: only a spell with mana value 4 or less is copied, and only an
/// instant or sorcery.
#[test]
fn dual_strike_ignores_big_spells_and_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DUAL_STRIKE, BLAZE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 8)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_settle(&s, &DUAL_STRIKE, vec![]);
    // A creature spell: not an instant or sorcery, the delayed trigger waits.
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none());
    // A mana value 5 sorcery isn't copied either.
    // Fireball with X = 4: mana value 5 on the stack.
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no copy trigger");
}

/// Quakebringer in the graveyard: an opponent's Giant doesn't count.
#[test]
fn quakebringer_in_the_graveyard_ignores_an_opponents_giant() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .graveyard(P0, &[QUAKEBRINGER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        (s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.stack.is_empty())
            || !s.stack.is_empty()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Frenzied Raider: an opponent's boast doesn't trigger it.
#[test]
fn frenzied_raider_ignores_an_opponents_boast() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRENZIED_RAIDER])
        .battlefield(P1, &[FEARLESS_PUP])
        .mana(P1, ManaType::Red, 3)
        .build();
    let raider = s.find_on_battlefield(P0, &FRENZIED_RAIDER).unwrap();
    let pup = s.find_on_battlefield(P1, &FEARLESS_PUP).unwrap();
    let i = ability_index(&s, pup, "Boast");
    let s = settle(&attack(&s, P1, &[pup], P0));
    let s = activate(&s, P1, pup, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "the boast only: no trigger");
    let s = settle(&s);
    assert_eq!(s.power(pup), Some(3));
    assert_eq!(s.object(raider).unwrap().counters.len(), 0);
}

// ---------------------------------------------------------------------------

/// Toralf: combat damage and damage to your own creatures don't trigger it;
/// the excess can't go back to the damaged permanent.
#[test]
fn toralf_ignores_combat_and_own_creatures_and_excludes_the_damaged_permanent() {
    // Combat damage to an opposing creature.
    let s = declare_step()
        .battlefield(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack_from_step(&s, &[giant]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.pending.is_none() && s.stack.is_empty(), "combat damage");
    assert_eq!(s.player(P1).life, 20);

    // Noncombat damage to your own creature.
    let s = Scenario::new()
        .battlefield(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "your own creature"
    );

    // An indestructible opposing creature takes excess damage: it can't be
    // the target.
    let tough = CardDefinition::creature(
        OracleId::new("test-tough"),
        "Test Tough",
        "{0}",
        &["Construct"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .battlefield(P0, &[TORALF_GOD_OF_FURY_TORALFS_HAMMER])
        .permanent(P1, tough)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tough = s.find_on_battlefield_named(P1, "Test Tough").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(tough)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(tough)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "other than that permanent"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18, "2 excess damage");
}

/// Tundra Fumarole: the {C} lasts past the end of the step.
#[test]
fn tundra_fumarole_mana_lasts_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[TUNDRA_FUMAROLE])
        .battlefield(
            P0,
            &[SNOW_COVERED_MOUNTAIN, SNOW_COVERED_MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNDRA_FUMAROLE,
        vec![Target::Object(bears)],
        Payment::tap(&lands),
    ));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Tuskeri Firewalker: the exiled card can be played this turn.
#[test]
fn tuskeri_firewalker_exiled_land_can_be_played() {
    let s = declare_step()
        .battlefield(P0, &[TUSKERI_FIREWALKER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = s.find_on_battlefield(P0, &TUSKERI_FIREWALKER).unwrap();
    let i = ability_index(&s, walker, "Boast");
    let s = attack_from_step(&s, &[walker]);
    let s = settle(&activate(&s, P0, walker, i, vec![], Payment::from_pool()).unwrap());
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Tibalt's Trickery: its controller may cast the exiled card for free.
#[test]
fn tibalts_trickery_lets_the_controller_cast_the_found_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(
            P1,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                ISLAND,
                LIGHTNING_BOLT,
                SHOCK,
                FOREST,
            ],
        )
        .hand(P0, &[TIBALTS_TRICKERY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &TIBALTS_TRICKERY,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let shock = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Shock")
        .expect("Shock exiled");
    let s = cast_from(
        &s,
        P1,
        shock,
        vec![Target::Player(P0)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 18, "the Bolt was countered; Shock hit");
}

/// Fire Giant's Fury: the exiled cards can be played through the end of your
/// next turn, and no longer.
#[test]
fn fire_giants_fury_cards_are_playable_until_the_end_of_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[FIRE_GIANTS_FURY])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIRE_GIANTS_FURY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(&advance_until(&s, |s| {
        !s.stack.is_empty() || s.pending.is_some()
    }));
    let forest = exiled(&s, &FOREST);
    let island = exiled(&s, &ISLAND);
    let swamp = exiled(&s, &SWAMP);
    // This turn.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Next turn (P0's turn 3) still.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    // The turn after, no more.
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, swamp).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Surtland Flinger: the sacrifice is optional, and it can't sacrifice itself.
#[test]
fn surtland_flinger_may_decline_and_cannot_sacrifice_itself() {
    let s = declare_step()
        .battlefield(P0, &[SURTLAND_FLINGER, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let flinger = s.find_on_battlefield(P0, &SURTLAND_FLINGER).unwrap();
    let s = attack(&s, P0, &[flinger], P1);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if !s.stack.is_empty() {
        resolve_top(&s)
    } else {
        s
    };
    let s = choose(&s, P0, vec![]);
    let s = settle(&s);
    assert!(s.pending.is_none(), "no 'when you do' trigger");
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SURTLAND_FLINGER).is_some());

    // Alone: nothing to sacrifice but itself.
    let s = declare_step()
        .battlefield(P0, &[SURTLAND_FLINGER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let flinger = s.find_on_battlefield(P0, &SURTLAND_FLINGER).unwrap();
    let s = attack(&s, P0, &[flinger], P1);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &SURTLAND_FLINGER).is_some());
}

/// Rules 120.3 / 614.9: the creature dealt the damage is the one that gets
/// +5/+0, when that isn't the target.
#[test]
fn provoke_the_trolls_pumps_what_the_damage_was_dealt_to() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[PROVOKE_THE_TROLLS])
        .battlefield(P1, &[SHAMAN_EN_KOR, HILL_GIANT])
        .counters(P1, &SHAMAN_EN_KOR, CounterKind::PlusOnePlusOne, 3)
        .build();
    let shaman = bf(&s, P1, &SHAMAN_EN_KOR);
    let at = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = cast(&s, P0, &PROVOKE_THE_TROLLS, vec![at], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spell = s.stack[0].source_object();
    let i = ability_index(&s, shaman, "source of your choice");
    let s = activate(&s, P1, shaman, i, vec![at], Payment::from_pool()).unwrap();
    let s = choose(&resolve_top(&s), P1, vec![spell]);
    let s = resolve_stack(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(shaman), s.power(giant)), (Some(9), Some(3)));
}
