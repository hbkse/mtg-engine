//! Behaviour tests for the black Coldsnap (CSP) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::state::ContinuousEffectKind;
use mtg_engine::*;

/// Zombie Musher: "Snow landwalk": it can't be blocked while the defending
/// player controls a snow land — a basic snow land counts (rule 702.14c);
/// a plain Forest doesn't.
#[test]
fn zombie_musher_has_snow_landwalk() {
    for (land, blockable) in [(SNOW_COVERED_FOREST, false), (FOREST, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ZOMBIE_MUSHER])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let musher = s.find_on_battlefield(P0, &ZOMBIE_MUSHER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[musher], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, musher)]).is_ok(),
            blockable
        );
    }
}

/// Zombie Musher: "{S}: Regenerate this creature" — paid with mana from a
/// snow source (rule 107.4h); a non-snow source can't pay it.
#[test]
fn zombie_musher_regenerates_for_snow_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_MUSHER, SNOW_COVERED_FOREST])
        .build();
    let musher = s.find_on_battlefield(P0, &ZOMBIE_MUSHER).unwrap();
    let land = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    let s = resolve_top(&activate(&s, P0, musher, 1, vec![], Payment::tap(&[land])).unwrap());
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&musher)
                && matches!(e.kind, ContinuousEffectKind::RegenerationShield))
    );
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_MUSHER, FOREST])
        .build();
    let musher = s.find_on_battlefield(P0, &ZOMBIE_MUSHER).unwrap();
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(activate(&s, P0, musher, 1, vec![], Payment::tap(&[land])).is_err());
}

/// Garza's Assassin: recover by paying half your life, rounded up; it
/// doesn't trigger on its own death.
#[test]
fn garzas_assassin_recovers_for_half_life() {
    let s = Scenario::new()
        .graveyard(P0, &[GARZAS_ASSASSIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, 15)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    assert!(s.find_in_hand(P0, &GARZAS_ASSASSIN).is_some());
    assert_eq!(s.player(P0).life, 7);
}

/// Garza's Assassin: its own sacrifice doesn't trigger its recover.
#[test]
fn garzas_assassin_own_death_does_not_recover() {
    let s = Scenario::new()
        .battlefield(P0, &[GARZAS_ASSASSIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let a = s.find_on_battlefield(P0, &GARZAS_ASSASSIN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = activate(
        &s,
        P0,
        a,
        0,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Phobian Phantasm: "Cumulative upkeep {B}": {B}{B} for two age counters,
/// one {B} isn't enough (no partial payments).
#[test]
fn phobian_phantasm_cumulative_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOBIAN_PHANTASM])
        .counters(P0, &PHOBIAN_PHANTASM, CounterKind::age(), 1)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &PHOBIAN_PHANTASM).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s));
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.has_keyword(id, Keyword::Fear));
}

/// Phyrexian Etchings: "At the beginning of your end step, draw a card
/// for each age counter on this enchantment. When this enchantment is put
/// into a graveyard from the battlefield, you lose 2 life for each age
/// counter on it."
#[test]
fn phyrexian_etchings_draws_then_costs_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_ETCHINGS])
        .counters(P0, &PHYREXIAN_ETCHINGS, CounterKind::age(), 2)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Turn 3's upkeep: not paid with three counters, 6 life.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 14);
}

/// Herald of Leshrac: "Cumulative upkeep—Gain control of a land you don't
/// control."; "This creature gets +1/+1 for each land you control but
/// don't own."; "When this creature leaves the battlefield, each player
/// gains control of each land they own that you control." Rulings: a
/// different land for each age counter; with more age counters than
/// lands you don't control it can't be paid.
#[test]
fn herald_of_leshrac_borrows_lands_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_LESHRAC])
        .battlefield(P1, &[FOREST, ISLAND])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_LESHRAC).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.object(forest).unwrap().controller, P0);
    assert_eq!(s.power(herald), Some(3));
    // Turn 5: two counters, only the Island left to take: can't pay.
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(herald).is_none(), "can't be paid: sacrificed");
    assert_eq!(s.object(island).unwrap().controller, P1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(forest).unwrap().controller,
        P1,
        "the Forest goes home"
    );
}

/// Balduvian Fallen: "Cumulative upkeep {1}. Whenever this creature's
/// cumulative upkeep is paid, it gets +1/+0 until end of turn for each {B}
/// or {R} spent this way": with three age counters, paid with {B}, {R}
/// and {G}, it gets +2/+0.
#[test]
fn balduvian_fallen_gets_power_for_black_and_red_mana_spent() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_FALLEN])
        .counters(P0, &BALDUVIAN_FALLEN, CounterKind::age(), 2)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &BALDUVIAN_FALLEN).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.stack.len(), 1, "the paid trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(id), Some(5));
    assert_eq!(s.toughness(id), Some(5));
}

/// Chill to the Bone: "Destroy target nonsnow creature."
#[test]
fn chill_to_the_bone_destroys_only_nonsnow_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, CHILLING_SHADE])
        .hand(P0, &[CHILL_TO_THE_BONE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let shade = s.find_on_battlefield(P1, &CHILLING_SHADE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CHILL_TO_THE_BONE,
            vec![Target::Object(shade)],
            Payment::from_pool()
        )
        .is_err(),
        "a snow creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHILL_TO_THE_BONE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Chilling Shade: "Flying. {S}: This creature gets +1/+1 until end of turn."
#[test]
fn chilling_shade_pumps_for_snow_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILLING_SHADE, SNOW_COVERED_SWAMP, SWAMP])
        .build();
    let shade = s.find_on_battlefield(P0, &CHILLING_SHADE).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_SWAMP).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let i = ability_index(&s, shade, "+1/+1");
    assert!(
        activate(&s, P0, shade, i, vec![], Payment::tap(&[swamp])).is_err(),
        "a nonsnow Swamp can't pay {{S}}"
    );
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::tap(&[snow])).unwrap());
    assert_eq!((s.power(shade), s.toughness(shade)), (Some(2), Some(2)));
    assert!(s.has_keyword(shade, Keyword::Flying));
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack: a discard takes the first cards of the hand, a
/// sacrifice the first candidates, a "may" is accepted.
fn resolve(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { count, .. },
                ..
            }) => {
                let hand: Vec<ObjectId> =
                    s.player(player).hand.iter().take(count).copied().collect();
                choose(&s, player, hand)
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Disciple of Tevesh Szat: "{T}: Target creature gets -1/-1" and
/// "{4}{B}{B}, {T}, Sacrifice this creature: Target creature gets -6/-6".
#[test]
fn disciple_of_tevesh_szat_shrinks_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCIPLE_OF_TEVESH_SZAT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let disciple = bf(&s, P0, &DISCIPLE_OF_TEVESH_SZAT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, disciple, "-1/-1");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            disciple,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((a.power(bears), a.toughness(bears)), (Some(1), Some(1)));
    let j = ability_index(&s, disciple, "-6/-6");
    let b = resolve_top(
        &activate(
            &s,
            P0,
            disciple,
            j,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(b.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(b.find_in_graveyard(P0, &DISCIPLE_OF_TEVESH_SZAT).is_some());
}

/// Feast of Flesh: X is 1 plus the cards named Feast of Flesh in all
/// graveyards: damage to a creature and that much life.
#[test]
fn feast_of_flesh_counts_copies_in_all_graveyards() {
    for (mine, theirs, x) in [(0usize, 0usize, 1i32), (1, 2, 4)] {
        let s = Scenario::new()
            .battlefield(P1, &[VOID_MAW])
            .hand(P0, &[FEAST_OF_FLESH])
            .graveyard(P0, &vec![FEAST_OF_FLESH; mine])
            .graveyard(P1, &vec![FEAST_OF_FLESH; theirs])
            .mana(P0, ManaType::Black, 1)
            .build();
        let angel = bf(&s, P1, &VOID_MAW);
        let s = resolve_top(&cast(
            &s,
            P0,
            &FEAST_OF_FLESH,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(s.object(angel).unwrap().damage, x);
        assert_eq!(s.player(P0).life, 20 + x);
    }
}

/// Gristle Grinner: "Whenever a creature dies, this creature gets +2/+2 until
/// end of turn." Any creature, yours or not.
#[test]
fn gristle_grinner_grows_whenever_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRISTLE_GRINNER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let grinner = bf(&s, P0, &GRISTLE_GRINNER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    assert_eq!((s.power(grinner), s.toughness(grinner)), (Some(5), Some(5)));
}

/// Gutless Ghoul: "{1}, Sacrifice a creature: You gain 2 life."
#[test]
fn gutless_ghoul_sacrifices_a_creature_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GUTLESS_GHOUL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ghoul = bf(&s, P0, &GUTLESS_GHOUL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, ghoul, 0, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Haakon, Stromgald Scourge: castable from your graveyard but not from
/// anywhere else (not from hand); with Haakon on the battlefield, Knights too;
/// "When Haakon dies, you lose 2 life."
#[test]
fn haakon_casts_from_the_graveyard_only() {
    let s = Scenario::new()
        .hand(P0, &[HAAKON_STROMGALD_SCOURGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &HAAKON_STROMGALD_SCOURGE,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "not from hand"
    );
    let s = Scenario::new()
        .graveyard(P0, &[HAAKON_STROMGALD_SCOURGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let haakon = s.find_in_graveyard(P0, &HAAKON_STROMGALD_SCOURGE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, haakon, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &HAAKON_STROMGALD_SCOURGE)
            .is_some()
    );
}

#[test]
fn haakon_lets_you_cast_knights_from_the_graveyard_and_costs_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HAAKON_STROMGALD_SCOURGE])
        .graveyard(P0, &[STROMGALD_CRUSADER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let crusader = s.find_in_graveyard(P0, &STROMGALD_CRUSADER).unwrap();
    let cast_it = resolve_top(&cast_from(&s, P0, crusader, vec![], Payment::from_pool()).unwrap());
    assert!(
        cast_it
            .find_on_battlefield(P0, &STROMGALD_CRUSADER)
            .is_some()
    );
    // Without Haakon on the battlefield it can't be cast from there.
    let without = Scenario::new()
        .graveyard(P0, &[STROMGALD_CRUSADER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = without.find_in_graveyard(P0, &STROMGALD_CRUSADER).unwrap();
    assert!(cast_from(&without, P0, c, vec![], Payment::from_pool()).is_err());
    // Dying costs 2 life.
    let haakon = bf(&s, P0, &HAAKON_STROMGALD_SCOURGE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(haakon)],
        Payment::from_pool(),
    ));
    let s = resolve(&s);
    assert!(s.find_in_graveyard(P0, &HAAKON_STROMGALD_SCOURGE).is_some());
    assert_eq!(s.player(P0).life, 18);
}

/// Martyr of Bones: "{1}, Reveal X black cards from your hand, Sacrifice this
/// creature: Exile up to X target cards from a single graveyard."
#[test]
fn martyr_of_bones_exiles_cards_from_one_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYR_OF_BONES])
        .hand(P0, &[CHILL_TO_THE_BONE, FEAST_OF_FLESH, HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let martyr = bf(&s, P0, &MARTYR_OF_BONES);
    let chill = s.find_in_hand(P0, &CHILL_TO_THE_BONE).unwrap();
    let feast = s.find_in_hand(P0, &FEAST_OF_FLESH).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap();
    let reveal = Payment {
        additional: vec![AdditionalCost::Reveal(chill), AdditionalCost::Reveal(feast)],
        ..Payment::from_pool()
    };
    assert!(
        activate_x(
            &s,
            P0,
            martyr,
            0,
            vec![Target::Object(bears), Target::Object(elves)],
            reveal.clone(),
            2
        )
        .is_err(),
        "two different graveyards"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            martyr,
            0,
            vec![Target::Object(bears), Target::Object(giant)],
            reveal,
            2,
        )
        .unwrap(),
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

/// Rime Transfusion: "Enchanted creature gets +2/+1 and has '{S}: This
/// creature can't be blocked this turn except by snow creatures.'"
#[test]
fn rime_transfusion_pumps_and_grants_snow_evasion() {
    let s = Scenario::new()
        .active_player(P0)
        .battlefield(P0, &[GRIZZLY_BEARS, SNOW_COVERED_SWAMP])
        .attached(P0, &RIME_TRANSFUSION, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, CHILLING_SHADE])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let snow = bf(&s, P0, &SNOW_COVERED_SWAMP);
    let giant = bf(&s, P1, &HILL_GIANT);
    let shade = bf(&s, P1, &CHILLING_SHADE);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    let i = ability_index(&s, bears, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::tap(&[snow])).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P1, &[(giant, bears)]).is_err(),
        "nonsnow can't block"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(shade, bears)]).is_ok(),
        "a snow creature can"
    );
}

/// Rimebound Dead: "{S}: Regenerate this creature."
#[test]
fn rimebound_dead_regenerates_for_snow_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[RIMEBOUND_DEAD, SNOW_COVERED_SWAMP])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let dead = bf(&s, P0, &RIMEBOUND_DEAD);
    let snow = bf(&s, P0, &SNOW_COVERED_SWAMP);
    let i = ability_index(&s, dead, "Regenerate");
    let s = resolve_top(&activate(&s, P0, dead, i, vec![], Payment::tap(&[snow])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(dead)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &RIMEBOUND_DEAD).is_some());
}

/// Soul Spike: "You may exile two black cards from your hand rather than pay
/// this spell's mana cost. Soul Spike deals 4 damage to any target and you
/// gain 4 life."
#[test]
fn soul_spike_by_exiling_two_black_cards() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_SPIKE, CHILL_TO_THE_BONE, FEAST_OF_FLESH, SHOCK])
        .build();
    let spike = s.find_in_hand(P0, &SOUL_SPIKE).unwrap();
    let chill = s.find_in_hand(P0, &CHILL_TO_THE_BONE).unwrap();
    let feast = s.find_in_hand(P0, &FEAST_OF_FLESH).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let pay = |cards: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::default()
    };
    assert!(
        cast_from(
            &s,
            P0,
            spike,
            vec![Target::Player(P1)],
            pay(vec![chill, shock])
        )
        .is_err(),
        "Shock isn't black"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spike,
            vec![Target::Player(P1)],
            pay(vec![chill, feast]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

/// Stromgald Crusader: protection from white, flying and firebreathing.
#[test]
fn stromgald_crusader_has_protection_flying_and_pump() {
    let s = Scenario::new()
        .battlefield(P1, &[STROMGALD_CRUSADER])
        .hand(P0, &[SWIFT_MANEUVER])
        .mana(P0, ManaType::White, 2)
        .build();
    let theirs = bf(&s, P1, &STROMGALD_CRUSADER);
    assert!(
        try_cast(
            &s,
            P0,
            &SWIFT_MANEUVER,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from white"
    );
    let s = Scenario::new()
        .battlefield(P0, &[STROMGALD_CRUSADER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let crusader = bf(&s, P0, &STROMGALD_CRUSADER);
    let fly = ability_index(&s, crusader, "flying");
    let pump = ability_index(&s, crusader, "+1/+0");
    let s = resolve_top(&activate(&s, P0, crusader, fly, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, crusader, pump, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(crusader, Keyword::Flying));
    assert_eq!(s.power(crusader), Some(3));
}

/// Surging Dementia: "Target player discards a card."
#[test]
fn surging_dementia_makes_a_player_discard() {
    let s = Scenario::new()
        .hand(P0, &[SURGING_DEMENTIA])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SURGING_DEMENTIA,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    let s = resolve(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Tresserhorn Skyknight: all damage dealt to it by creatures with first
/// strike is prevented; damage from others isn't.
#[test]
fn tresserhorn_skyknight_ignores_first_strikers() {
    for (attacker, skyknight_dies) in [(KJELDORAN_GARGOYLE, false), (SERRA_ANGEL, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[TRESSERHORN_SKYKNIGHT])
            .battlefield(P1, std::slice::from_ref(&attacker))
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let knight = bf(&s, P0, &TRESSERHORN_SKYKNIGHT);
        let atk = bf(&s, P1, &attacker);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[atk], P0);
        let s = to_declare_blockers(&s);
        let s = act(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: knight,
                    attacker: atk,
                }],
            )
            .build(),
        );
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(
            s.find_in_graveyard(P0, &TRESSERHORN_SKYKNIGHT).is_some(),
            skyknight_dies
        );
    }
}

/// Void Maw: "If another creature would die, exile it instead. Put a card
/// exiled with this creature into its owner's graveyard: This creature gets
/// +2/+2 until end of turn."
#[test]
fn void_maw_exiles_dying_creatures_and_pumps_by_returning_them() {
    let s = Scenario::new()
        .battlefield(P0, &[VOID_MAW, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let maw = bf(&s, P0, &VOID_MAW);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let exiled = exiled_owned_by(&s, P0);
    assert_eq!(exiled.len(), 1, "exiled instead of dying");
    let i = ability_index(&s, maw, "exiled with this creature");
    let payment = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(exiled[0])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, maw, i, vec![], payment).unwrap());
    assert_eq!((s.power(maw), s.toughness(maw)), (Some(6), Some(7)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Adarkar Valkyrie's delayed ability returns whichever cards of a melded
/// creature are still in the graveyard (731.3c).
#[test]
fn adarkar_valkyrie_returns_the_card_left_of_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(
        Scenario::new()
            .battlefield(P0, &[ADARKAR_VALKYRIE])
            .hand(P0, &[MURDER, CREMATE])
            .unknown_library(P0, 3),
    );
    let on = vec![Target::Object(melded)];
    let s =
        resolve_top(&use_ability(&s, P0, &ADARKAR_VALKYRIE, "dies this turn", on.clone()).unwrap());
    let s = play(&s, P0, &MURDER, on);
    let garrison = s.find_in_graveyard(P0, &HANWEIR_GARRISON).unwrap();
    let s = play(&s, P0, &CREMATE, vec![Target::Object(garrison)]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &HANWEIR_BATTLEMENTS).is_some());
    assert!(s.find_on_battlefield(P0, &HANWEIR_GARRISON).is_none());
}
