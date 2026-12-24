//! The List (PLST): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

// ----- Blossoming Bogbeast -----------------------------------------------------------------

#[test]
fn blossoming_bogbeast_grows_the_team_by_life_gained() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOSSOMING_BOGBEAST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ANGELS_MERCY, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let beast = bf(&s, P0, &BLOSSOMING_BOGBEAST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let alone = resolve_top(&attack(&to_declare_attackers(&s), P0, &[beast], P1));
    assert_eq!(alone.player(P0).life, 22);
    assert_eq!(pt(&alone, bears), (4, 4));
    // Life gained earlier counts, life lost doesn't.
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[beast], P1));
    assert_eq!(pt(&s, beast), (12, 12));
    assert_eq!(pt(&s, bears), (11, 11));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

// ----- Pest Infestation --------------------------------------------------------------------

fn infestation(targets: impl Fn(&GameState) -> Vec<Target>, x: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[PEST_INFESTATION])
        .hand(P1, &[DISENCHANT])
        .battlefield(P1, &[SOL_RING, SPELLBOOK, HILL_GIANT])
        .mana(P0, ManaType::Green, 2 * x + 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let targets = targets(&s);
    cast_x(&s, P0, &PEST_INFESTATION, targets, x, Payment::from_pool())
}

/// Twice X Pests, however many were destroyed.
#[test]
fn pest_infestation_destroys_up_to_x() {
    let ring = |s: &GameState| obj(bf(s, P1, &SOL_RING));
    let book = |s: &GameState| obj(bf(s, P1, &SPELLBOOK));
    let both = resolve_top(&infestation(|s| vec![ring(s), book(s)], 2));
    assert_eq!(count_named(&both, P0, "Pest Token"), 4);
    assert!(both.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(both.find_on_battlefield(P1, &SPELLBOOK).is_none());
    let none = resolve_top(&infestation(|_| vec![], 2));
    assert_eq!(count_named(&none, P0, "Pest Token"), 4);
    assert!(none.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// With every target gone it doesn't resolve at all.
#[test]
fn pest_infestation_with_no_legal_target_left() {
    let s = infestation(|s| vec![obj(bf(s, P1, &SOL_RING))], 2);
    let s = act(&s, GameAction::pass(P0));
    let ring = obj(bf(&s, P1, &SOL_RING));
    let s = cast(&s, P1, &DISENCHANT, vec![ring], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(count_named(&s, P0, "Pest Token"), 0);
}

#[test]
#[should_panic]
fn pest_infestation_cant_target_a_creature() {
    infestation(|s| vec![obj(bf(s, P1, &HILL_GIANT))], 1);
}

// ----- Healing Technique -------------------------------------------------------------------

/// Healing Technique: the card's mana value in life (0 for a land), and it's
/// exiled; demonstrated, the opponent returns a card of their own.
#[test]
fn healing_technique_returns_and_gains() {
    let s = pool_for(Scenario::new(), P0, "{3}{G}")
        .hand(P0, &[HEALING_TECHNIQUE])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = obj(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let forest = obj(s.find_in_graveyard(P0, &FOREST).unwrap());
    let bears = obj(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap());
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &HEALING_TECHNIQUE, vec![bears], pool()).is_err());
    let s = play(&s, P0, &HEALING_TECHNIQUE, vec![giant]);
    let alone = resolve_stack(&option(&s, P0, 0));
    assert_eq!((alone.player(P0).life, alone.player(P1).life), (24, 20));
    assert!(alone.find_in_hand(P0, &HILL_GIANT).is_some());
    exiled(&alone, &HEALING_TECHNIQUE);
    let s = choose_targets(&option(&s, P0, 1), P0, vec![forest]);
    let s = resolve_stack(&choose_targets(&s, P1, vec![bears]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 22));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.exile.len(), 1, "the copies are gone");
}

/// No commander: Anara itself has no indestructible on your turn.
#[test]
fn anara_protects_only_commanders() {
    let s = Scenario::new()
        .battlefield(P0, &[ANARA_WOLVID_FAMILIAR])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let anara = bf(&s, P0, &ANARA_WOLVID_FAMILIAR);
    let s = play(&s, P0, &MURDER, vec![Target::Object(anara)]);
    assert!(s.find_in_graveyard(P0, &ANARA_WOLVID_FAMILIAR).is_some());
}

/// The animated land is a creature as combat begins, so it gets the bonus
/// too; all of it ends with the turn.
#[test]
fn kamahl_animates_a_land_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMAHL_HEART_OF_KROSA, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let kamahl = bf(&s, P0, &KAMAHL_HEART_OF_KROSA);
    let forest = bf(&s, P0, &FOREST);
    let land = vec![Target::Object(forest)];
    let s = resolve_top(&use_ability(&s, P0, &KAMAHL_HEART_OF_KROSA, "{1}{G}", land).unwrap());
    assert_eq!(pt(&s, forest), (1, 1));
    for k in [Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste] {
        assert!(s.has_keyword(forest, k));
    }
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((pt(&s, kamahl), pt(&s, forest)), ((8, 8), (4, 4)));
    assert!(s.has_keyword(forest, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!((pt(&s, kamahl), s.power(forest)), ((5, 5), None));
}

/// A creature that had a +1/+1 counter puts one on each creature that has
/// one; Slurrk's own death counts.
#[test]
fn slurrk_spreads_counters() {
    let plus = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let s = Scenario::new()
        .hand(P0, &[SLURRK_ALL_INGESTING, MURDER, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ELVISH_WARRIOR])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = play(&s, P0, &SLURRK_ALL_INGESTING, vec![]);
    let slurrk = bf(&s, P0, &SLURRK_ALL_INGESTING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let warrior = bf(&s, P0, &ELVISH_WARRIOR);
    assert_eq!(pt(&s, slurrk), (5, 5));
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let murder = |target| {
        resolve_stack(&cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };

    let t = murder(giant);
    assert_eq!((plus(&t, slurrk), plus(&t, bears)), (6, 2));
    assert_eq!(plus(&t, warrior), 0);
    let t = murder(slurrk);
    assert_eq!((plus(&t, bears), plus(&t, giant)), (2, 2));
    let t = murder(warrior);
    assert_eq!((plus(&t, slurrk), plus(&t, bears)), (5, 1));
}

/// A card for each of Gilanra's mana spent on a spell of mana value 6 or
/// more, before it resolves; none for a cheaper one.
#[test]
fn gilanra_draws_for_a_big_spell() {
    for (spell, mana, cards) in [(COLOSSAL_DREADMAW, 5, 1), (GRIZZLY_BEARS, 1, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[GILANRA_CALLER_OF_WIREWOOD])
            .hand(P0, std::slice::from_ref(&spell))
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, mana)
            .build();
        let gilanra = bf(&s, P0, &GILANRA_CALLER_OF_WIREWOOD);
        let i = ability_index(&s, gilanra, "Add {G}");
        let s = activate(&s, P0, gilanra, i, vec![], Payment::default()).unwrap();
        assert!(s.stack.is_empty(), "a mana ability");
        let s = cast(&s, P0, &spell, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1 + cards);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), cards);
    }
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Shroofus Sproutsire -------------------------------------------------------

/// "Whenever a Saproling you control deals combat damage to a player, create
/// that many 1/1 green Saproling creature tokens.": Shroofus is one, and its
/// tokens too; each triggers on its own.
#[test]
fn shroofus_sproutsire_spreads() {
    let s = Scenario::new()
        .battlefield(P0, &[SHROOFUS_SPROUTSIRE, GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::SAPROLING).unwrap())
        .counters(P0, &SHROOFUS_SPROUTSIRE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let shroofus = bf(&s, P0, &SHROOFUS_SPROUTSIRE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sprout = tokens_named(&s, P0, "Saproling Token")[0];
    let s = at_declare_attackers(&s);
    let s = attack(&s, P0, &[shroofus, bears, sprout], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "not the Bear's");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(tokens_named(&s, P0, "Saproling Token").len(), 1 + 3 + 1);
}

/// P0's next upkeep, with `court`'s trigger waiting (for its targets, if it
/// has any).
fn to_upkeep(s: Scenario) -> GameState {
    let s = s
        .turn(2)
        .active_player(P1)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Court of Garenbrig: "distribute two +1/+1 counters among up to two target
/// creatures. Then if you're the monarch, double the number of +1/+1 counters
/// on each creature you control."
#[test]
fn court_of_garenbrig_distributes_then_doubles() {
    let after = |monarch: PlayerId, pick: fn([ObjectId; 3]) -> Vec<ObjectId>| {
        let s = to_upkeep(
            Scenario::new()
                .monarch(monarch)
                .battlefield(
                    P0,
                    &[
                        COURT_OF_GARENBRIG,
                        GRIZZLY_BEARS,
                        SERRA_ANGEL,
                        BENALISH_HERO,
                    ],
                )
                .counters(P0, &BENALISH_HERO, CounterKind::PlusOnePlusOne, 3)
                .battlefield(P1, &[SAVANNAH_LIONS]),
        );
        let ids = [
            bf(&s, P0, &GRIZZLY_BEARS),
            bf(&s, P0, &SERRA_ANGEL),
            bf(&s, P1, &SAVANNAH_LIONS),
        ];
        let targets = pick(ids).into_iter().map(Target::Object).collect();
        let s = resolve_top(&choose_targets(&s, P0, targets));
        let on = |id| {
            let object = s.object(id).unwrap();
            object.counter(&CounterKind::PlusOnePlusOne)
        };
        let hero = on(bf(&s, P0, &BENALISH_HERO));
        (ids.map(on), hero)
    };
    // Not the monarch: the two counters, one each or both on one.
    assert_eq!(after(P1, |[a, b, _]| vec![a, b]), ([1, 1, 0], 3));
    assert_eq!(after(P1, |[a, _, _]| vec![a, a]), ([2, 0, 0], 3));
    // The monarch: doubled on every creature they control, targeted or not,
    // and not on another player's.
    assert_eq!(after(P0, |[a, _, c]| vec![a, c]), ([2, 0, 1], 6));
    // "Up to two": with none, the doubling still happens.
    assert_eq!(after(P0, |_| vec![]), ([0, 0, 0], 6));
}
