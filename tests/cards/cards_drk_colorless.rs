//! Behaviour tests for the colorless The Dark (DRK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Reflecting Mirror: X is twice the spell's mana value, and the new target
/// is a player.
#[test]
fn reflecting_mirror_costs_twice_the_spell() {
    let start = |mana| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .battlefield(P0, &[REFLECTING_MIRROR, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let me = vec![Target::Player(P0)];
        let s = cast(&s, P1, &LIGHTNING_BOLT, me, Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let mirror = s.find_on_battlefield(P0, &REFLECTING_MIRROR).unwrap();
        let bolt = vec![Target::Object(s.stack[0].source_object())];
        activate(&s, P0, mirror, 0, bolt, Payment::from_pool())
    };
    assert!(start(1).is_err());
    let s = start(2).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

#[test]
fn wand_of_ith_offers_life_for_the_card() {
    for (card, cost) in [(CRAW_WURM, 6), (FOREST, 1)] {
        let s = Scenario::new()
            .battlefield(P0, &[WAND_OF_ITH])
            .hand(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = use_ability(&s, P0, &WAND_OF_ITH, "at random", vec![Target::Player(P1)]).unwrap();
        let s = resolve_top(&s);
        let paid = pay(&s, P1, Some(Payment::default()));
        assert_eq!(paid.player(P1).life, 20 - cost);
        assert!(paid.find_in_hand(P1, &card).is_some());
        let lost = pay(&s, P1, None);
        assert_eq!(lost.player(P1).life, 20);
        assert!(lost.find_in_graveyard(P1, &card).is_some());
    }
}

#[test]
fn runesword_exiles_what_the_creature_kills() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNESWORD, HILL_GIANT, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let sword = bf(&s, P0, &RUNESWORD);
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let i = ability_index(&s, sword, "+2/+0");
    let s = activate(
        &s,
        P0,
        sword,
        i,
        vec![Target::Object(giant)],
        Payment::tap(&swamps),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(giant), Some(5));
    let s = block(&to_declare_blockers(&s), P1, bears, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.object(sword).is_some());
}

#[test]
fn runesword_breaks_as_the_creature_leaves() {
    let s = Scenario::new()
        .hand(P1, &[MURDER])
        .battlefield(P0, &[RUNESWORD, HILL_GIANT, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .build();
    let lands = |p| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(&SWAMP))
            .map(|o| o.id)
            .collect()
    };
    let (giant, sword) = (bf(&s, P0, &HILL_GIANT), bf(&s, P0, &RUNESWORD));
    let target = vec![Target::Object(giant)];
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let i = ability_index(&s, sword, "+2/+0");
    let s = activate(&s, P0, sword, i, target.clone(), Payment::tap(&lands(P0))).unwrap();
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &MURDER, target, Payment::tap(&lands(P1))));
    assert!(s.find_on_battlefield(P0, &RUNESWORD).is_none());
}

#[test]
fn dark_sphere_halves_the_next_damage() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_AXE])
        .battlefield(P1, &[DARK_SPHERE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let axe = spell_at(&s, 0);
    let s = resolve_top(&use_ability(&s, P1, &DARK_SPHERE, "prevent half", vec![]).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![axe])
    } else {
        s
    };
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}
