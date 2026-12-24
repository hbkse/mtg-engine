//! Behaviour tests for the blue Nemesis (NEM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn with(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// The alternative cost of Daze or Ensnare: the Islands returned.
fn returning(islands: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: islands.iter().map(|i| AdditionalCost::Return(*i)).collect(),
        ..Payment::from_pool()
    }
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

#[test]
fn accumulated_knowledge_counts_every_graveyard() {
    let go = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[ACCUMULATED_KNOWLEDGE])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .unknown_library(P0, 6)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = cast(&s, P0, &ACCUMULATED_KNOWLEDGE, vec![], Payment::from_pool());
        resolve_top(&s).player(P0).hand.len()
    };
    // The spell itself is still on the stack as it counts.
    assert_eq!(go(&[], &[]), 1);
    assert_eq!(go(&[ACCUMULATED_KNOWLEDGE], &[ACCUMULATED_KNOWLEDGE]), 3);
}

#[test]
fn aether_barrier_makes_any_creature_caster_pay_or_sacrifice() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[AETHER_BARRIER])
            .battlefield(caster, &[ORNITHOPTER])
            .hand(caster, &[GRIZZLY_BEARS])
            .mana(caster, ManaType::Green, 3)
            .build();
        let s = cast(&s, caster, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let paid = pay(&s, caster, Some(Payment::from_pool()));
        assert!(paid.find_on_battlefield(caster, &ORNITHOPTER).is_some());
        assert_eq!(paid.stack.len(), 1);

        let thopter = on_bf(&s, caster, &ORNITHOPTER);
        let mut unpaid = pay(&s, caster, None);
        if unpaid.pending.is_some() {
            unpaid = choose(&unpaid, caster, vec![thopter]);
        }
        assert!(unpaid.find_on_battlefield(caster, &ORNITHOPTER).is_none());
        // The creature spell still resolves.
        let unpaid = resolve_top(&unpaid);
        assert!(unpaid.find_on_battlefield(caster, &GRIZZLY_BEARS).is_some());
    }
}

/// "That player" is the one who cast the spell, whoever controls it as the
/// trigger resolves (Perplexing Chimera exchanged control of it).
#[test]
fn aether_barrier_asks_the_caster_after_an_exchange_of_control() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AETHER_BARRIER, PERPLEXING_CHIMERA])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_on_battlefield(P1, &PERPLEXING_CHIMERA).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.expected_actor(), Some(P1));
    let s = pay(&s, P1, Some(Payment::from_pool()));
    assert!(s.pending.is_none(), "P1 paid");
}

#[test]
fn aether_barrier_ignores_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHER_BARRIER])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn air_bladder_gives_flying_and_limits_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .attached(P0, &AIR_BLADDER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let ground = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    assert!(try_declare_blocks(&ground, P0, &[(bears, giant)]).is_err());
    let air = to_declare_blockers(&attack(&s, P1, &[angel], P0));
    assert!(try_declare_blocks(&air, P0, &[(bears, angel)]).is_ok());
}

/// P1 casts Grizzly Bears and P0 answers with Daze.
fn daze_position() -> (GameState, Target) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ISLAND, MOUNTAIN])
        .hand(P0, &[DAZE])
        .mana(P0, ManaType::Blue, 2)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    (act(&s, GameAction::pass(P1)), spell)
}

#[test]
fn daze_returns_an_island_instead_of_mana() {
    let (s, spell) = daze_position();
    let mountain = on_bf(&s, P0, &MOUNTAIN);
    assert!(try_cast(&s, P0, &DAZE, vec![spell], returning(&[mountain])).is_err());
    let island = on_bf(&s, P0, &ISLAND);
    let s = cast(&s, P0, &DAZE, vec![spell], returning(&[island]));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&s);
    let countered = pay(&s, P1, None);
    assert!(countered.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.stack.len(), 1);
}

#[test]
fn daze_may_be_cast_for_its_mana_cost() {
    let (s, spell) = daze_position();
    let s = cast(&s, P0, &DAZE, vec![spell], Payment::from_pool());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn dominate_takes_a_creature_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DOMINATE])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = Target::Object(on_bf(&s, P1, &GRIZZLY_BEARS));
    let card = s.find_in_hand(P0, &DOMINATE).unwrap();
    let go = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![bears])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(1).is_err());
    let s = resolve_top(&go(2).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // No duration.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn ensnare_returns_two_islands_and_taps_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ENSNARE])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(try_cast(&s, P0, &ENSNARE, vec![], returning(&islands[..1])).is_err());
    let twice = [islands[0], islands[0]];
    assert!(try_cast(&s, P0, &ENSNARE, vec![], returning(&twice)).is_err());
    let s = resolve_top(&cast(&s, P0, &ENSNARE, vec![], returning(&islands)));
    assert_eq!(s.player(P0).hand.len(), 2);
    for (p, c) in [(P0, GRIZZLY_BEARS), (P1, HILL_GIANT)] {
        assert!(s.object(on_bf(&s, p, &c)).unwrap().tapped);
    }
}

#[test]
fn cloudskate_flies_and_enters_with_three_fade_counters() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDSKATE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLOUDSKATE, vec![], Payment::from_pool()));
    let id = on_bf(&s, P0, &CLOUDSKATE);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::fade()), 3);
}

/// Jolting Merfolk: a fade counter taps a creature, even a tapped one.
#[test]
fn jolting_merfolk_taps_creatures_while_it_has_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLTING_MERFOLK])
        .counters(P0, &JOLTING_MERFOLK, CounterKind::fade(), 2)
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .build();
    let merfolk = on_bf(&s, P0, &JOLTING_MERFOLK);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let forest = on_bf(&s, P1, &FOREST);
    let i = ability_index(&s, merfolk, "Tap target creature");
    let tap = |s: &GameState, t: ObjectId| {
        activate(
            s,
            P0,
            merfolk,
            i,
            vec![Target::Object(t)],
            Payment::default(),
        )
    };
    assert!(tap(&s, forest).is_err());
    let s = resolve_top(&tap(&s, giant).unwrap());
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&tap(&s, giant).unwrap());
    assert!(tap(&s, giant).is_err(), "no counter left");
    assert!(s.find_on_battlefield(P0, &JOLTING_MERFOLK).is_some());
}

/// Parallax Tide: the lands it exiled return when it leaves.
#[test]
fn parallax_tide_returns_the_lands_it_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[PARALLAX_TIDE, ISLAND])
        .counters(P0, &PARALLAX_TIDE, CounterKind::fade(), 2)
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tide = on_bf(&s, P0, &PARALLAX_TIDE);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, tide, "Exile target land");
    let exile = |s: &GameState, t: ObjectId| {
        activate(s, P0, tide, i, vec![Target::Object(t)], Payment::default())
    };
    assert!(exile(&s, bears).is_err());
    let s = resolve_top(&exile(&s, on_bf(&s, P0, &ISLAND)).unwrap());
    let s = resolve_top(&exile(&s, on_bf(&s, P1, &FOREST)).unwrap());
    assert_eq!(s.exile.len(), 2);
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(tide)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.exile.is_empty());
}

#[test]
fn infiltrate_stops_blocks_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[INFILTRATE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFILTRATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

#[test]
fn oraxid_has_protection_from_red() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORAXID])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let crab = on_bf(&s, P0, &ORAXID);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let blocking = to_declare_blockers(&attack(&s, P0, &[crab], P1));
    assert!(try_declare_blocks(&blocking, P1, &[(giant, crab)]).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[ORAXID])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let crab = Target::Object(on_bf(&s, P0, &ORAXID));
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![crab], Payment::from_pool()).is_err());
}

/// Pale Moon: every player's nonbasic lands make colorless, in the same
/// amount (ruling); basic lands are unaffected, and only this turn.
#[test]
fn pale_moon_makes_nonbasic_lands_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[GRUUL_TURF, FOREST])
        .battlefield(P1, &[GRUUL_TURF])
        .hand(P0, &[PALE_MOON])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &PALE_MOON, vec![], Payment::from_pool()));
    let mine = on_bf(&s, P0, &GRUUL_TURF);
    let theirs = on_bf(&s, P1, &GRUUL_TURF);
    let forest = on_bf(&s, P0, &FOREST);
    assert_eq!(s.could_produce(forest), vec![ManaType::Green]);
    for (p, turf) in [(P0, mine), (P1, theirs)] {
        assert_eq!(s.could_produce(turf), vec![ManaType::Colorless]);
        let i = s
            .abilities_of(turf)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .unwrap();
        let s = if p == P1 {
            act(&s, GameAction::pass(P0))
        } else {
            s.clone()
        };
        let s = activate(&s, p, turf, i, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(p).mana_pool.get(ManaType::Colorless), 2);
        assert_eq!(s.player(p).mana_pool.total(), 2);
    }
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.could_produce(mine).contains(&ManaType::Red));
}

#[test]
fn rising_waters_lets_each_player_untap_one_land() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[RISING_WATERS])
        .battlefield_tapped(P0, &[SWAMP])
        .battlefield_tapped(P1, &[ISLAND, MOUNTAIN, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    // The creature untapped normally; the lands didn't.
    assert!(!s.object(on_bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    let island = on_bf(&s, P1, &ISLAND);
    let mountain = on_bf(&s, P1, &MOUNTAIN);
    assert!(s.object(island).unwrap().tapped);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![mountain]);
    assert!(!s.object(mountain).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped);
    // Only the player whose upkeep it is.
    assert!(s.object(on_bf(&s, P0, &SWAMP)).unwrap().tapped);
    // On its controller's upkeep, too.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(!s.object(on_bf(&s, P0, &SWAMP)).unwrap().tapped);
}

/// An untapped land can't be untapped (rules 608.2d, 701.26b): it isn't a
/// choice while the player controls a tapped one.
#[test]
fn rising_waters_untaps_a_tapped_land() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[RISING_WATERS])
        .battlefield_tapped(P1, &[ISLAND])
        .battlefield(P1, &[FOREST])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "one tapped land: no choice");
    assert!(!s.object(on_bf(&s, P1, &ISLAND)).unwrap().tapped);
}

#[test]
fn rootwater_thief_flies_and_takes_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWATER_THIEF, ISLAND, ISLAND, ISLAND])
        .library(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT])
        .build();
    let thief = on_bf(&s, P0, &ROOTWATER_THIEF);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let fly = ability_index(&s, thief, "gains flying");
    let flying =
        resolve_top(&activate(&s, P0, thief, fly, vec![], Payment::tap(&islands[..1])).unwrap());
    assert!(flying.has_keyword(thief, Keyword::Flying));

    let s = hit_unblocked(&to_declare_attackers(&s), thief);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).library.len(), 3);
    let s = pay(&s, P0, Some(Payment::tap(&islands[..2])));
    let angel = find_in_library(&s, P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn seahunter_fetches_a_merfolk_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAHUNTER])
        .library(P0, &[GRIZZLY_BEARS, MERFOLK_OF_THE_PEARL_TRIDENT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let hunter = on_bf(&s, P0, &SEAHUNTER);
    let index = ability_index(&s, hunter, "Merfolk");
    let s = activate(&s, P0, hunter, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let fish = find_in_library(&s, P0, &MERFOLK_OF_THE_PEARL_TRIDENT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Ruling: a card with a stated quality need not be found.
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 2);
    let s = choose(&s, P0, vec![fish]);
    assert!(
        s.find_on_battlefield(P0, &MERFOLK_OF_THE_PEARL_TRIDENT)
            .is_some()
    );
}

#[test]
fn seal_of_removal_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_REMOVAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let seal = on_bf(&s, P0, &SEAL_OF_REMOVAL);
    let bears = Target::Object(on_bf(&s, P1, &GRIZZLY_BEARS));
    let index = ability_index(&s, seal, "Sacrifice");
    let s = activate(&s, P0, seal, index, vec![bears], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &SEAL_OF_REMOVAL).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn sliptide_serpent_returns_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIPTIDE_SERPENT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let serpent = on_bf(&s, P0, &SLIPTIDE_SERPENT);
    let index = ability_index(&s, serpent, "Return this creature");
    let s = activate(&s, P0, serpent, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SLIPTIDE_SERPENT).is_some());
}

/// The counterspell Spellshapers: `spellshaper` answers `spell`.
fn spellshaper_counters(spellshaper: OracleId, spell: OracleId, allowed: bool) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, std::slice::from_ref(&spellshaper))
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .hand(P1, std::slice::from_ref(&spell))
        .mana(P1, ManaType::Green, 3)
        .build();
    let s = cast(&s, P1, &spell, vec![], Payment::from_pool());
    let target = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P1));
    let mage = on_bf(&s, P0, &spellshaper);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let index = ability_index(&s, mage, "Counter target");
    // The discard is part of the cost.
    assert!(activate(&s, P0, mage, index, vec![target], Payment::from_pool()).is_err());
    let paid = with(vec![AdditionalCost::Discard(island)]);
    let result = activate(&s, P0, mage, index, vec![target], paid);
    if !allowed {
        assert!(result.is_err());
        return;
    }
    let s = result.unwrap();
    assert!(s.object(mage).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &spell).is_some());
    assert!(s.stack.is_empty());
}

#[test]
fn stronghold_biologist_counters_only_creature_spells() {
    spellshaper_counters(STRONGHOLD_BIOLOGIST, GRIZZLY_BEARS, true);
    spellshaper_counters(STRONGHOLD_BIOLOGIST, SOL_RING, false);
}

#[test]
fn stronghold_machinist_counters_only_noncreature_spells() {
    spellshaper_counters(STRONGHOLD_MACHINIST, SOL_RING, true);
    spellshaper_counters(STRONGHOLD_MACHINIST, GRIZZLY_BEARS, false);
}

#[test]
fn stronghold_zeppelin_blocks_only_flyers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRONGHOLD_ZEPPELIN])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let zeppelin = on_bf(&s, P0, &STRONGHOLD_ZEPPELIN);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let ground = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    assert!(try_declare_blocks(&ground, P0, &[(zeppelin, giant)]).is_err());
    let air = to_declare_blockers(&attack(&s, P1, &[angel], P0));
    assert!(try_declare_blocks(&air, P0, &[(zeppelin, angel)]).is_ok());
}

#[test]
fn submerge_is_free_against_a_forest_with_an_island() {
    let free = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let position = |mine: OracleId, theirs: OracleId| {
        Scenario::new()
            .battlefield(P0, &[mine])
            .battlefield(P1, &[theirs, GRIZZLY_BEARS])
            .hand(P0, &[SUBMERGE])
            .unknown_library(P1, 3)
            .build()
    };
    for (mine, theirs) in [(ISLAND, MOUNTAIN), (MOUNTAIN, FOREST)] {
        let s = position(mine, theirs);
        let bears = Target::Object(on_bf(&s, P1, &GRIZZLY_BEARS));
        assert!(try_cast(&s, P0, &SUBMERGE, vec![bears], free()).is_err());
    }
    let s = position(ISLAND, FOREST);
    let bears = Target::Object(on_bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&cast(&s, P0, &SUBMERGE, vec![bears], free()));
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
    assert_eq!(s.player(P1).library.len(), 4);
}

#[test]
fn trickster_mage_may_tap_or_untap() {
    let s = Scenario::new()
        .battlefield(P0, &[TRICKSTER_MAGE])
        .battlefield(P1, &[ISLAND, AETHER_BARRIER])
        .hand(P0, &[SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mage = on_bf(&s, P0, &TRICKSTER_MAGE);
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let index = ability_index(&s, mage, "tap or untap");
    let go = |target| {
        activate(
            &s,
            P0,
            mage,
            index,
            vec![Target::Object(target)],
            with(vec![AdditionalCost::Discard(swamp)]),
        )
    };
    assert!(go(on_bf(&s, P1, &AETHER_BARRIER)).is_err());
    let island = on_bf(&s, P1, &ISLAND);
    let s = resolve_top(&go(island).unwrap());
    let declined = option(&s, P0, 0);
    assert!(!declined.object(island).unwrap().tapped);
    let tapped = option(&option(&s, P0, 1), P0, 0);
    assert!(tapped.object(island).unwrap().tapped);
    let mut set = s.clone();
    set.object_mut(island).unwrap().tapped = true;
    let untapped = option(&option(&set, P0, 1), P0, 1);
    assert!(!untapped.object(island).unwrap().tapped);
}

#[test]
fn wandering_eye_reveals_every_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERING_EYE])
        .hand(P0, &[ISLAND])
        .hand(P1, &[SWAMP])
        .build();
    let mine = s.find_in_hand(P0, &ISLAND).unwrap();
    let theirs = s.find_in_hand(P1, &SWAMP).unwrap();
    assert!(s.visible_to(mine, P1));
    assert!(s.visible_to(theirs, P0));
}
