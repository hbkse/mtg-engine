//! Behaviour tests for the multicolor Time Spiral "Timeshifted" (TSB) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn coalition(missing_creature: bool) -> GameState {
    let mut creatures = vec![SQUIRE, FLYING_MEN, DAUTHI_SLAYER, HILL_GIANT, GRIZZLY_BEARS];
    if missing_creature {
        creatures.pop();
    }
    let s = Scenario::new()
        .hand(P0, &[COALITION_VICTORY])
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
        .battlefield(P0, &creatures)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    settle(&cast(
        &s,
        P0,
        &COALITION_VICTORY,
        vec![],
        Payment::from_pool(),
    ))
}

/// Coalition Victory: you win if you control a land of each basic land type
/// and a creature of each color.
#[test]
fn coalition_victory_wins_only_with_every_type_and_color() {
    let won = coalition(false);
    assert!(!won.player(P1).in_game(), "P1 lost");
    let not_yet = coalition(true);
    assert!(not_yet.player(P1).in_game());
    assert!(not_yet.player(P0).in_game());
}

/// Fiery Justice: 5 damage divided among any number of targets; target
/// opponent gains 5 life (and may also be dealt damage).
#[test]
fn fiery_justice_divides_damage_and_gains_the_opponent_life() {
    let s = Scenario::new()
        .hand(P0, &[FIERY_JUSTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &FIERY_JUSTICE,
        vec![
            Target::Player(P1),
            Target::Player(P1),
            Target::Player(P1),
            Target::Player(P1),
            Target::Object(bears),
            Target::Object(bears),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20 - 3 + 5);
    assert!(s.object(bears).is_none(), "2 damage kills the Bears");
}

/// Jasmine Boreal is a 4/5; Lightning Angel has flying, vigilance and haste.
#[test]
fn jasmine_boreal_and_lightning_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[JASMINE_BOREAL, LIGHTNING_ANGEL])
        .build();
    let jasmine = bf(&s, P0, &JASMINE_BOREAL);
    let angel = bf(&s, P0, &LIGHTNING_ANGEL);
    assert_eq!((s.power(jasmine), s.toughness(jasmine)), (Some(4), Some(5)));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Haste] {
        assert!(s.has_keyword(angel, k));
    }
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(4)));
}

/// Merieke Ri Berit: gain control of target creature for as long as you
/// control Merieke; when Merieke leaves the battlefield, destroy that
/// creature (it can't be regenerated).
#[test]
fn merieke_steals_a_creature_and_destroys_it_when_she_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIEKE_RI_BERIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let merieke = bf(&s, P0, &MERIEKE_RI_BERIT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, merieke, "Gain control of target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            merieke,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "stolen"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(merieke)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MERIEKE_RI_BERIT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "destroyed"
    );
}

/// Merieke Ri Berit: doesn't untap during your untap step.
#[test]
fn merieke_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIEKE_RI_BERIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let merieke = bf(&s, P0, &MERIEKE_RI_BERIT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, merieke, "Gain control of target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            merieke,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let merieke = bf(&s, P0, &MERIEKE_RI_BERIT);
    assert!(s.object(merieke).unwrap().tapped);
}

/// Mystic Enforcer: protection from black; threshold: +3/+3 and flying.
#[test]
fn mystic_enforcer_gets_threshold_bonuses() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_ENFORCER])
        .graveyard(P0, &[FOREST; 6])
        .build();
    let e = bf(&s, P0, &MYSTIC_ENFORCER);
    assert_eq!((s.power(e), s.toughness(e)), (Some(3), Some(3)));
    assert!(!s.has_keyword(e, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_ENFORCER])
        .graveyard(P0, &[FOREST; 7])
        .build();
    let e = bf(&s, P0, &MYSTIC_ENFORCER);
    assert_eq!((s.power(e), s.toughness(e)), (Some(6), Some(6)));
    assert!(s.has_keyword(e, Keyword::Flying));
}

/// Mystic Snake: flash; when it enters, counter target spell.
#[test]
fn mystic_snake_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[MYSTIC_SNAKE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &MYSTIC_SNAKE, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "Shock was countered");
    assert!(s.find_on_battlefield(P0, &MYSTIC_SNAKE).is_some());
}

fn bolas_upkeep(pay_it: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS, ISLAND, SWAMP, MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    if pay_it {
        let lands: Vec<ObjectId> = ["Island", "Swamp", "Mountain"]
            .iter()
            .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
            .collect();
        pay(&s, P0, Some(Payment::tap(&lands)))
    } else {
        pay(&s, P0, None)
    }
}

/// Nicol Bolas: at your upkeep, sacrifice him unless you pay {U}{B}{R}.
#[test]
fn nicol_bolas_needs_ubr_each_upkeep() {
    assert!(
        bolas_upkeep(true)
            .find_on_battlefield(P0, &NICOL_BOLAS)
            .is_some()
    );
    assert!(
        bolas_upkeep(false)
            .find_on_battlefield(P0, &NICOL_BOLAS)
            .is_none()
    );
}

/// Nicol Bolas: flying; whenever he deals damage to an opponent, that player
/// discards their hand.
#[test]
fn nicol_bolas_empties_the_opponents_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bolas = bf(&s, P0, &NICOL_BOLAS);
    assert!(s.has_keyword(bolas, Keyword::Flying));
    let s = hit_unblocked(&s, bolas);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 13);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Shadowmage Infiltrator: fear; whenever it deals combat damage to a player,
/// you may draw a card.
#[test]
fn shadowmage_infiltrator_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWMAGE_INFILTRATOR])
        .library(P0, &[FOREST; 3])
        .build();
    let sh = bf(&s, P0, &SHADOWMAGE_INFILTRATOR);
    assert!(s.has_keyword(sh, Keyword::Fear));
    let s = hit_unblocked(&s, sh);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sol'kanar the Swamp King: swampwalk; whenever a player casts a black
/// spell, you gain 1 life (not for itself, not for other colors).
#[test]
fn solkanar_gains_life_for_black_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_SWAMP_KING])
        .hand(P1, &[DAUTHI_SLAYER, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let sol = bf(&s, P0, &SOLKANAR_THE_SWAMP_KING);
    assert!(s.has_keyword(sol, Keyword::Swampwalk));
    let s = settle(&cast(&s, P1, &DAUTHI_SLAYER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21, "a red spell doesn't count");
}

/// Spined Sliver: whenever a Sliver becomes blocked, it gets +1/+1 for each
/// creature blocking it.
#[test]
fn spined_sliver_grows_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPINED_SLIVER])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let sliver = bf(&s, P0, &SPINED_SLIVER);
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[sliver], P1));
    let s = try_declare_blocks(&s, P1, &[(bears[0], sliver), (bears[1], sliver)]).unwrap();
    let s = settle(&s);
    assert_eq!((s.power(sliver), s.toughness(sliver)), (Some(4), Some(4)));
}

/// Stormbind: "{2}, Discard a card at random: 2 damage to any target."
#[test]
fn stormbind_discards_at_random_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMBIND])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stormbind = bf(&s, P0, &STORMBIND);
    let i = ability_index(&s, stormbind, "Discard a card at random");
    let s = settle(
        &activate(
            &s,
            P0,
            stormbind,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        activate(
            &s,
            P0,
            stormbind,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "no card left to discard"
    );
}

/// Teferi's Moat: creatures of the chosen color without flying can't attack
/// you; other colors and flyers can.
#[test]
fn teferis_moat_stops_the_chosen_colors_ground_attackers() {
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_MOAT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, PARDIC_DRAGON])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let dragon = bf(&s, P1, &PARDIC_DRAGON);
    let s = settle(&cast(&s, P0, &TEFERIS_MOAT, vec![], Payment::from_pool()));
    // Red is the fourth color (WUBRG).
    let s = settle(&option(&s, P0, 3));
    let s = advance_until(
        &s,
        |s| matches!(&s.pending, Some(Decision::DeclareAttackers { player, .. }) if *player == P1),
    );
    assert!(
        try_declare_attack(&s, P1, &[giant], P0).is_err(),
        "red, no flying"
    );
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok(), "green");
    assert!(
        try_declare_attack(&s, P1, &[dragon], P0).is_ok(),
        "red with flying"
    );
}

/// Vhati il-Dal: "{T}: Until end of turn, target creature has base power 1
/// or base toughness 1" (chosen as it resolves).
#[test]
fn vhati_il_dal_sets_base_power_or_toughness() {
    let run = |choice: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[VHATI_IL_DAL])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let vhati = bf(&s, P0, &VHATI_IL_DAL);
        let giant = bf(&s, P1, &HILL_GIANT);
        let i = ability_index(&s, vhati, "base power 1 or base toughness 1");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                vhati,
                i,
                vec![Target::Object(giant)],
                Payment::default(),
            )
            .unwrap(),
        );
        let s = option(&s, P0, choice);
        (s.power(giant), s.toughness(giant))
    };
    assert_eq!(run(0), (Some(1), Some(3)));
    assert_eq!(run(1), (Some(3), Some(1)));
}

/// Void: choose a number; destroy all artifacts and creatures with that mana
/// value, then the target player discards all nonland cards with it.
#[test]
fn void_destroys_and_discards_by_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[VOID])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .hand(P1, &[HILL_GIANT, SHOCK, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Number { .. },
        ..
    }) = &s.pending
    else {
        panic!("choose a number: {:?}", s.pending)
    };
    let s = option(&s, P0, 4);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "MV 4 creature"
    );
    assert!(
        s.find_on_battlefield(P1, &SOL_RING).is_some(),
        "MV 1 artifact stays"
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "MV 2 stays"
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SHOCK).is_some(), "MV 1 stays");
    assert!(
        s.find_in_hand(P1, &FOREST).is_some(),
        "lands aren't discarded"
    );
    assert_eq!(s.player(P1).graveyard.len(), 2, "Hill Giant twice");
}

/// Assault // Battery: Assault {R}: 2 damage to any target; Battery
/// {3}{G}: a 3/3 Elephant.
#[test]
fn assault_and_battery_halves() {
    let s = Scenario::new()
        .hand(P0, &[ASSAULT_BATTERY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast_first_half(
        &s,
        P0,
        &ASSAULT_BATTERY,
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = Scenario::new()
        .hand(P0, &[ASSAULT_BATTERY])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &ASSAULT_BATTERY).unwrap();
    let s = settle(&try_cast_half(&s, P0, card, SplitHalf::Right, vec![], 0).unwrap());
    let elephant = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Elephant Token")
        })
        .expect("an Elephant");
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(3), Some(3))
    );
}

/// Merieke Ri Berit (ruling): if she becomes untapped, the stolen creature is
/// destroyed (she stays on the battlefield, so control hadn't changed before
/// the destroy ability resolves).
#[test]
fn merieke_destroys_the_creature_when_she_becomes_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIEKE_RI_BERIT, SCRYB_RANGER, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let merieke = bf(&s, P0, &MERIEKE_RI_BERIT);
    let ranger = bf(&s, P0, &SCRYB_RANGER);
    let forest = bf(&s, P0, &FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, merieke, "Gain control of target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            merieke,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let j = ability_index(&s, ranger, "Untap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            ranger,
            j,
            vec![Target::Object(merieke)],
            Payment {
                additional: vec![AdditionalCost::Return(forest)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &MERIEKE_RI_BERIT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "destroyed"
    );
}
