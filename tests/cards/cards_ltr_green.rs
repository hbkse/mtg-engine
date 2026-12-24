//! Behaviour tests for The Lord of the Rings: Tales of Middle-earth (LTR)
//! green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A free sorcery with this effect.
fn free_spell(name: &'static str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

/// "Scry N" for {0}.
fn scry_spell(n: i32) -> CardDefinition {
    free_spell("test-scry", Effect::scry(n))
}

/// P0 casts the free scry spell in their hand, keeping every card on top;
/// what triggered is on the stack.
fn scry(s: &GameState) -> GameState {
    keep_all(&play(s, P0, &OracleId::new("test-scry"), vec![]))
}

fn pay_pool() -> Payment {
    Payment::from_pool()
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn foods(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.objects_matching(
        &ObjectFilter::permanent().subtype("Food").you_control(),
        player,
        None,
    )
}

fn bearers(s: &GameState) -> Vec<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().ring_bearer(true), P0, None)
}

fn sacrifices(permanents: &[ObjectId]) -> Payment {
    Payment {
        additional: permanents
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// "Whenever this creature attacks, it gets +X/+X", X the number of legendary
/// creatures you control: not the opponent's, nor nonlegendary ones.
#[test]
fn bag_end_porter_counts_your_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BAG_END_PORTER,
                MERIADOC_BRANDYBUCK,
                PEREGRIN_TOOK,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[CELEBORN_THE_WISE])
        .step(Step::DeclareAttackers)
        .build();
    let porter = bf(&s, P0, &BAG_END_PORTER);
    let s = attack(&s, P0, &[porter], P1);
    assert_eq!(pt(&s, porter), (4, 4));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, porter), (6, 6));
}

/// +1/+1, hexproof, and the Ring tempts you; with its only target gone it
/// doesn't resolve and the Ring doesn't tempt you.
#[test]
fn bombadils_song_protects_a_creature_and_tempts() {
    let s = Scenario::new()
        .hand(P0, &[BOMBADILS_SONG])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(try_cast(&s, P0, &BOMBADILS_SONG, obj(lions), pay_pool()).is_err());
    let song = cast(&s, P0, &BOMBADILS_SONG, obj(bears), pay_pool());
    let s = resolve_top(&song);
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(bearers(&s), vec![bears]);
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &SHOCK, obj(bears), pay_pool()).is_err());

    let s = act(&song, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &SHOCK, obj(bears), pay_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).ring_tempted, 0);
}

/// A Food as it enters and another as it leaves.
#[test]
fn brandywine_farmer_makes_a_food_entering_and_leaving() {
    let s = Scenario::new()
        .hand(P0, &[BRANDYWINE_FARMER, UNSUMMON])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &BRANDYWINE_FARMER, vec![], pay_pool()));
    assert_eq!(foods(&s, P0).len(), 1);
    let farmer = bf(&s, P0, &BRANDYWINE_FARMER);
    let s = resolve_stack(&cast(&s, P0, &UNSUMMON, obj(farmer), pay_pool()));
    assert_eq!(foods(&s, P0).len(), 2);
}

/// Attacking with two Elves scries 1 once, and Celeborn gets +1/+1 for the
/// card looked at; without an Elf attacking, nothing.
#[test]
fn celeborn_the_wise_scries_when_elves_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[CELEBORN_THE_WISE, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .step(Step::DeclareAttackers)
        .build();
    let celeborn = bf(&s, P0, &CELEBORN_THE_WISE);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[celeborn, elves], P1);
    assert_eq!(s.stack.len(), 1, "once");
    let s = resolve_stack(&keep_all(&resolve_top(&s)));
    assert_eq!(pt(&s, celeborn), (4, 4));
}

/// The cards actually looked at: scry 3 with two cards in the library is
/// +2/+2.
#[test]
fn celeborn_the_wise_counts_the_cards_looked_at() {
    for (cards, size) in [(5, 6), (2, 5)] {
        let s = Scenario::new()
            .battlefield(P0, &[CELEBORN_THE_WISE])
            .card_in_hand(P0, scry_spell(3))
            .library(P0, &vec![FOREST; cards])
            .build();
        let s = resolve_stack(&scry(&s));
        assert_eq!(pt(&s, bf(&s, P0, &CELEBORN_THE_WISE)), (size, size));
    }
}

/// A +1/+1 counter for the turn's first scry only.
#[test]
fn chance_met_elves_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANCE_MET_ELVES])
        .card_in_hand(P0, scry_spell(1))
        .card_in_hand(P0, scry_spell(1))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let elves = bf(&s, P0, &CHANCE_MET_ELVES);
    let s = resolve_stack(&scry(&s));
    assert_eq!(plus_ones(&s, elves), 1);
    let s = scry(&s);
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(plus_ones(&s, elves), 1);
}

/// The coloured mana casts only legendary spells, which can't be countered;
/// a legendary spell cast with other mana can be.
#[test]
fn delighted_halfling_makes_a_legendary_spell_uncounterable() {
    let s = Scenario::new()
        .battlefield(P0, &[DELIGHTED_HALFLING, FOREST, FOREST])
        .hand(P0, &[MERIADOC_BRANDYBUCK, GRIZZLY_BEARS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let halfling = bf(&s, P0, &DELIGHTED_HALFLING);
    let forests: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != halfling)
        .collect();
    let with_halfling = |ability, choice| Payment {
        mana_sources: vec![
            ManaSource::new(halfling, ability, choice),
            ManaSource::new(forests[0], 0, None),
        ],
        ..Payment::default()
    };
    let colored = || with_halfling(1, Some(ManaType::Green));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], colored()).is_err());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], with_halfling(0, None)).is_ok());
    for (payment, resolves) in [
        (colored(), true),
        (with_halfling(0, None), false),
        (Payment::tap(&forests), false),
    ] {
        let s = cast(&s, P0, &MERIADOC_BRANDYBUCK, vec![], payment);
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_stack(&cast(&s, P1, &COUNTERSPELL, obj(spell), pay_pool()));
        assert_eq!(
            s.find_on_battlefield(P0, &MERIADOC_BRANDYBUCK).is_some(),
            resolves
        );
    }
}

/// "If you don't control a Ring-bearer" is checked as a land enters and
/// again as the ability resolves: two lands at once trigger twice, and the
/// second finds a Ring-bearer.
#[test]
fn dunedain_rangers_tempts_only_without_a_ring_bearer() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNEDAIN_RANGERS])
        .hand(P0, &[FOREST, FOREST])
        .card_in_hand(
            P0,
            free_spell(
                "test-two-lands",
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::card_in_hand().with_type(CardType::Land),
                )),
            ),
        )
        .build();
    let rangers = bf(&s, P0, &DUNEDAIN_RANGERS);
    let one = resolve_stack(&play_land(&s, P0, &FOREST));
    assert_eq!(one.player(P0).ring_tempted, 1);
    assert_eq!(bearers(&one), vec![rangers]);
    let again = play(&one, P0, &OracleId::new("test-two-lands"), vec![]);
    assert!(again.stack.is_empty(), "a Ring-bearer already");
    let two = play(&s, P0, &OracleId::new("test-two-lands"), vec![]);
    assert_eq!(two.stack.len(), 2);
    assert_eq!(resolve_stack(&two).player(P0).ring_tempted, 1);
}

/// Creature spells from the top of the library, not other cards; and
/// creatures you control tap for any colour (not a summoning-sick one).
#[test]
fn elven_chorus_casts_creatures_from_the_top_with_creature_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVEN_CHORUS, HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[SAVANNAH_LIONS, SHOCK, FOREST])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let from = |creature, color| Payment {
        mana_sources: vec![ManaSource::new(creature, 0, Some(color))],
        ..Payment::default()
    };
    let lions = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, lions, vec![], from(giant, ManaType::White)).unwrap());
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let shock = s.player(P0).library[0];
    let at_p1 = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, at_p1, from(bears, ManaType::Red)).is_err());
    assert!(
        activate_for_mana(&s, P0, lions, 0, Payment::default(), ManaType::Blue).is_err(),
        "summoning sick"
    );
    let s = activate_for_mana(&s, P0, bears, 0, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

/// Scry 3, then a creature card revealed from the top draws a card; a
/// noncreature card, or not revealing, doesn't.
#[test]
fn elven_farsight_draws_for_a_revealed_creature() {
    for (bottomed, reveal, drawn) in [(1, true, 1), (1, false, 0), (0, true, 0)] {
        let s = Scenario::new()
            .hand(P0, &[ELVEN_FARSIGHT])
            .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, SWAMP])
            .mana(P0, ManaType::Green, 1)
            .build();
        let forest = s.player(P0).library[0];
        let s = play(&s, P0, &ELVEN_FARSIGHT, vec![]);
        let s = choose(&s, P0, vec![forest; bottomed]);
        let s = option(&s, P0, usize::from(reveal));
        assert!(s.pending.is_none());
        assert_eq!(hand_size(&s, P0), drawn);
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), drawn == 1);
    }
}

/// As it enters, the Ring tempts you, and you may choose either creature.
#[test]
fn enraged_huorn_tempts_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ENRAGED_HUORN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &ENRAGED_HUORN, vec![], pay_pool()));
    let huorn = bf(&s, P0, &ENRAGED_HUORN);
    assert!(s.has_keyword(huorn, Keyword::Trample));
    assert_eq!(bearers(&choose(&s, P0, vec![huorn])), vec![huorn]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(bearers(&choose(&s, P0, vec![bears])), vec![bears]);
}

/// As it dies, the Ring tempts you.
#[test]
fn mirrormere_guardian_tempts_as_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[MIRRORMERE_GUARDIAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let guardian = bf(&s, P0, &MIRRORMERE_GUARDIAN);
    let s = resolve_stack(&cast(&s, P0, &MURDER, obj(guardian), pay_pool()));
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(bearers(&s), vec![bf(&s, P0, &GRIZZLY_BEARS)]);
}

/// Sacrifices a land as it resolves, then up to two basic lands, or up to
/// three with a creature of power 4 or greater; they enter tapped.
#[test]
fn entish_restoration_finds_a_third_land_with_a_big_creature() {
    for (creature, most) in [(HILL_GIANT, 2), (CRAW_WURM, 3)] {
        let s = Scenario::new()
            .hand(P0, &[ENTISH_RESTORATION])
            .battlefield(P0, &[MOUNTAIN, creature])
            .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
            .mana(P0, ManaType::Green, 3)
            .build();
        let cast_it = cast(&s, P0, &ENTISH_RESTORATION, vec![], pay_pool());
        assert!(cast_it.find_on_battlefield(P0, &MOUNTAIN).is_some());
        let s = resolve_top(&cast_it);
        assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
        let library = s.player(P0).library.to_vec();
        let pick = |n: usize| {
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: library[..n].to_vec(),
                },
                &ApplyFlags::NONE,
            )
        };
        assert!(pick(most + 1).is_err());
        assert!(pick(1).is_ok(), "up to");
        let s = pick(most).unwrap();
        let lands = s.objects_matching(
            &ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            P0,
            None,
        );
        assert_eq!(lands.len(), most);
        assert!(lands.iter().all(|id| s.object(*id).unwrap().tapped));
    }
}

/// The counter only if its power is 4 or greater; +1/+1 and the fight either
/// way.
#[test]
fn ents_fury_adds_a_counter_to_a_big_creature_then_fights() {
    for (creature, power, damage) in [(HILL_GIANT, 3, 4), (AIR_ELEMENTAL, 4, 6)] {
        let s = Scenario::new()
            .hand(P0, &[ENTS_FURY])
            .battlefield(P0, std::slice::from_ref(&creature))
            .battlefield(P1, &[EBONY_TREEFOLK])
            .counters(P1, &EBONY_TREEFOLK, CounterKind::PlusOnePlusOne, 5)
            .mana(P0, ManaType::Green, 2)
            .build();
        let mine = bf(&s, P0, &creature);
        let theirs = bf(&s, P1, &EBONY_TREEFOLK);
        assert_eq!(s.power(mine), Some(power));
        let both = vec![Target::Object(mine), Target::Object(theirs)];
        let same = vec![Target::Object(mine), Target::Object(mine)];
        assert!(try_cast(&s, P0, &ENTS_FURY, same, pay_pool()).is_err());
        let s = play(&s, P0, &ENTS_FURY, both);
        assert_eq!(s.object(theirs).unwrap().damage, damage);
        assert!(s.find_in_graveyard(P0, &creature).is_some(), "8 damage");
    }
}

/// If the opponent's creature is gone, yours still gets its counter and
/// +1/+1, and nothing fights.
#[test]
fn ents_fury_still_grows_with_nothing_to_fight() {
    let s = Scenario::new()
        .hand(P0, &[ENTS_FURY])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let air = bf(&s, P0, &AIR_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let both = vec![Target::Object(air), Target::Object(bears)];
    let s = cast(&s, P0, &ENTS_FURY, both, pay_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &UNSUMMON, obj(bears), pay_pool()));
    assert_eq!(plus_ones(&s, air), 1);
    assert_eq!(pt(&s, air), (6, 6));
    assert_eq!(s.object(air).unwrap().damage, 0);
}

/// Chapter I scries 2.
#[test]
fn fall_of_gil_galad_scries_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FALL_OF_GIL_GALAD])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &FALL_OF_GIL_GALAD, vec![], pay_pool()));
    assert!(
        matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    keep_all(&s);
}

/// Chapter II puts two +1/+1 counters; chapter III's creature fights another
/// one, or none, and its death this turn draws two cards.
#[test]
fn fall_of_gil_galad_grows_then_fights_and_draws() {
    let to_chapter = |lore: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[FALL_OF_GIL_GALAD, GRIZZLY_BEARS])
            .counters(P0, &FALL_OF_GIL_GALAD, CounterKind::lore(), lore - 2)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SHOCK])
            .unknown_library(P0, 6)
            .turn(3)
            .step(Step::Draw)
            .build();
        advance_until(&s, |s| s.pending.is_some())
    };
    let s = to_chapter(2);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert_eq!(plus_ones(&s, bears), 2);

    let s = to_chapter(3);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let cards = hand_size(&s, P0);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears), Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one OTHER target creature"
    );
    let fight = vec![Target::Object(bears), Target::Object(giant)];
    let fought = resolve_stack(&choose_targets(&s, P0, fight));
    assert!(fought.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(fought.object(giant).unwrap().damage, 2);
    assert_eq!(hand_size(&fought, P0), cards + 2);

    let alone = resolve_stack(&choose_targets(&s, P0, obj(bears)));
    assert!(alone.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(hand_size(&alone, P0), cards);
}

/// Treefolk attack without tapping and add {G}{G} for each, which stays
/// through the turn's steps and phases while Fangorn is there.
#[test]
fn fangorn_tree_shepherd_makes_mana_that_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[FANGORN_TREE_SHEPHERD, EBONY_TREEFOLK, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let fangorn = bf(&s, P0, &FANGORN_TREE_SHEPHERD);
    let ebony = bf(&s, P0, &EBONY_TREEFOLK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let green = |s: &GameState| s.player(P0).mana_pool.get(ManaType::Green);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[fangorn, ebony, bears], P1);
    assert!(!s.object(fangorn).unwrap().tapped);
    assert!(!s.object(ebony).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(green(&s), 4, "twice the two Treefolk");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(green(&s), 4);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(green(&s), 4);
}

/// Cast on the opponent's turn, it attaches itself and untaps the creature,
/// which gets +1/+2 and reach.
#[test]
fn galadhrim_bow_ambushes_and_untaps() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GALADHRIM_BOW])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &GALADHRIM_BOW, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert_eq!(pt(&s, bears), (3, 4));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(!s.object(bears).unwrap().tapped);
    let bow = bf(&s, P0, &GALADHRIM_BOW);
    assert_eq!(s.object(bow).unwrap().attached_to, Some(bears));
}

/// If the creature is gone, the Equipment stays, unattached.
#[test]
fn galadhrim_bow_stays_unattached_without_its_target() {
    let s = Scenario::new()
        .hand(P0, &[GALADHRIM_BOW])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &GALADHRIM_BOW, vec![]);
    let s = choose_targets(&s, P0, obj(bears));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &UNSUMMON, obj(bears), pay_pool()));
    let bow = bf(&s, P0, &GALADHRIM_BOW);
    assert_eq!(s.object(bow).unwrap().attached_to, None);
}

/// How many cards the pending scry shows.
fn scrying(s: &GameState) -> usize {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => looked.len(),
        other => panic!("expected a scry, got {other:?}"),
    }
}

/// Galadhrim Guide scries 2 as it enters.
#[test]
fn galadhrim_guide_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[GALADHRIM_GUIDE])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &GALADHRIM_GUIDE, vec![], pay_pool()));
    assert_eq!(scrying(&s), 2);
}

/// Gift of Strands has flash, scries 2 as it enters and gives +3/+3.
#[test]
fn gift_of_strands_pumps_at_instant_speed_and_scries() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GIFT_OF_STRANDS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &GIFT_OF_STRANDS, obj(bears));
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(scrying(&resolve_top(&s)), 2);
}

/// Lothlórien Lookout scries 1 as it attacks.
#[test]
fn lothlorien_lookout_scries_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[LOTHLORIEN_LOOKOUT])
        .library(P0, &[FOREST, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let lookout = bf(&s, P0, &LOTHLORIEN_LOOKOUT);
    assert_eq!(scrying(&resolve_top(&attack(&s, P0, &[lookout], P1))), 1);
}

/// A Food as it enters; forestcycling finds a card with the Forest type,
/// basic or not.
#[test]
fn generous_ent_makes_a_food_or_finds_a_forest() {
    let s = Scenario::new()
        .hand(P0, &[GENEROUS_ENT])
        .library(P0, &[ISLAND, BAYOU, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let entered = resolve_stack(&cast(&s, P0, &GENEROUS_ENT, vec![], pay_pool()));
    assert_eq!(foods(&entered, P0).len(), 1);
    assert!(entered.has_keyword(bf(&entered, P0, &GENEROUS_ENT), Keyword::Reach));

    let ent = s.find_in_hand(P0, &GENEROUS_ENT).unwrap();
    let i = s
        .abilities_of(ent)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let island = s.player(P0).library[0];
    let bayou = s.player(P0).library[1];
    let s = resolve_top(&activate(&s, P0, ent, i, vec![], pay_pool()).unwrap());
    let island = GameAction::ChooseObjects {
        player: P0,
        objects: vec![island],
    };
    assert!(apply(&s, island, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![bayou]);
    assert!(s.find_in_hand(P0, &BAYOU).is_some());
    assert!(s.find_in_graveyard(P0, &GENEROUS_ENT).is_some());
}

/// Glorfindel attacks after scrying with these modes chosen; P1 is about to
/// declare blockers with two untapped creatures.
fn glorfindel_attacks(modes: &[usize]) -> (GameState, ObjectId, [ObjectId; 2]) {
    let mut sc = Scenario::new()
        .battlefield(P0, &[GLORFINDEL_DAUNTLESS_RESCUER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND]);
    for _ in modes {
        sc = sc.card_in_hand(P0, scry_spell(1));
    }
    let mut s = sc.build();
    let glorfindel = bf(&s, P0, &GLORFINDEL_DAUNTLESS_RESCUER);
    for mode in modes {
        s = resolve_stack(&option(&scry(&s), P0, *mode));
    }
    let n = 1 + modes.len() as i32;
    assert_eq!(pt(&s, glorfindel), (2 + n, 1 + n));
    let s = attack(&to_declare_attackers(&s), P0, &[glorfindel], P1);
    let blockers = [bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS)];
    (to_declare_blockers(&s), glorfindel, blockers)
}

/// The first mode: one creature must block, and more may; the second: at
/// most one may. Both can hold in one turn.
#[test]
fn glorfindel_dauntless_rescuer_forces_or_limits_blocks() {
    for (modes, none, one, two) in [
        (vec![0], false, true, true),
        (vec![1], true, true, false),
        (vec![0, 1], false, true, false),
    ] {
        let (s, glorfindel, [giant, bears]) = glorfindel_attacks(&modes);
        let blocks = |b: &[ObjectId]| {
            let pairs: Vec<_> = b.iter().map(|b| (*b, glorfindel)).collect();
            try_declare_blocks(&s, P1, &pairs).is_ok()
        };
        assert_eq!(blocks(&[]), none, "{modes:?}");
        assert_eq!(blocks(&[bears]), one, "{modes:?}");
        assert_eq!(blocks(&[giant, bears]), two, "{modes:?}");
    }
}

/// Can't be countered; draws the greatest toughness you control, then puts
/// any number of creature cards (those drawn too) onto the battlefield.
#[test]
fn last_march_of_the_ents_draws_then_fills_the_board() {
    let s = Scenario::new()
        .hand(P0, &[LAST_MARCH_OF_THE_ENTS, HILL_GIANT, SHOCK])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P0, &[GRIZZLY_BEARS, WALL_OF_STONE])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[CRAW_WURM, FOREST, SWAMP, ISLAND, PLAINS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 8)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &LAST_MARCH_OF_THE_ENTS, vec![], pay_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, obj(spell), pay_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(hand_size(&s, P0), 2 + 8, "Wall of Stone's toughness");
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![wurm, giant]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(hand_size(&s, P0), 8);
}

/// With no creatures you draw nothing, and may put none of your creature
/// cards.
#[test]
fn last_march_of_the_ents_draws_nothing_without_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LAST_MARCH_OF_THE_ENTS, HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = play(&s, P0, &LAST_MARCH_OF_THE_ENTS, vec![]);
    assert_eq!(hand_size(&s, P0), 1);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// A spell of yours that targets Legolas gives a counter, before the spell
/// resolves; one that targets your other creature does nothing.
#[test]
fn legolas_master_archer_grows_when_targeted() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[LEGOLAS_MASTER_ARCHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let legolas = bf(&s, P0, &LEGOLAS_MASTER_ARCHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let other = cast(&s, P0, &GIANT_GROWTH, obj(bears), pay_pool());
    assert_eq!(other.stack.len(), 1);
    let s = resolve_top(&cast(&s, P0, &GIANT_GROWTH, obj(legolas), pay_pool()));
    assert_eq!(pt(&s, legolas), (2, 5));
    assert_eq!(s.stack.len(), 1, "Giant Growth still to resolve");
}

/// A spell of yours that targets an opponent's creature has Legolas deal
/// damage equal to its power to up to one target creature, once; a spell
/// that targets both has both abilities trigger.
#[test]
fn legolas_master_archer_shoots_when_you_target_their_creature() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, STEW_THE_CONEYS])
        .battlefield(P0, &[LEGOLAS_MASTER_ARCHER])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let legolas = bf(&s, P0, &LEGOLAS_MASTER_ARCHER);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let shot = cast(&s, P0, &SHOCK, obj(giant), pay_pool());
    let hit = resolve_top(&choose_targets(&shot, P0, obj(lions)));
    assert!(hit.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(hit.stack.len(), 1);
    let none = resolve_stack(&choose_targets(&shot, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());

    let both = vec![Target::Object(legolas), Target::Object(giant)];
    let s = cast(&s, P0, &STEW_THE_CONEYS, both, pay_pool());
    let s = choose_targets(&s, P0, obj(giant));
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    assert_eq!(plus_ones(&s, legolas), 1);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// If Legolas has left, it still deals damage equal to the power it had
/// (608.2h).
#[test]
fn legolas_master_archer_shoots_with_its_last_power() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[LEGOLAS_MASTER_ARCHER])
        .counters(P0, &LEGOLAS_MASTER_ARCHER, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let legolas = bf(&s, P0, &LEGOLAS_MASTER_ARCHER);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = cast(&s, P0, &SHOCK, obj(bf(&s, P1, &HILL_GIANT)), pay_pool());
    let s = choose_targets(&s, P0, obj(wurm));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &UNSUMMON, obj(legolas), pay_pool()));
    assert!(s.find_in_hand(P0, &LEGOLAS_MASTER_ARCHER).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}

/// A basic land card to hand and a Food, even when nothing is found.
#[test]
fn many_partings_finds_a_basic_land_and_makes_a_food() {
    for found in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MANY_PARTINGS])
            .library(P0, &[BAYOU, ISLAND, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .build();
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        let s = play(&s, P0, &MANY_PARTINGS, vec![]);
        let s = choose(&s, P0, if found { vec![island] } else { vec![] });
        assert_eq!(s.find_in_hand(P0, &ISLAND).is_some(), found);
        assert_eq!(foods(&s, P0).len(), 1);
    }
}

/// One Food however many Halflings attack a player; none for attacking a
/// planeswalker, or for other creatures.
#[test]
fn meriadoc_brandybuck_makes_one_food_for_attacking_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIADOC_BRANDYBUCK, PEREGRIN_TOOK, GRIZZLY_BEARS])
        .battlefield(P1, &[JACE_BELEREN])
        .step(Step::DeclareAttackers)
        .build();
    let merry = bf(&s, P0, &MERIADOC_BRANDYBUCK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pippin = bf(&s, P0, &PEREGRIN_TOOK);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let two = attack(&s, P0, &[merry, pippin, bears], P1);
    assert_eq!(two.stack.len(), 1);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let at = |attacker, target| AttackDeclaration { attacker, target };
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![
                at(merry, AttackTarget::Planeswalker(jace)),
                at(bears, AttackTarget::Player(P1)),
            ],
        )
        .build(),
    );
    assert!(s.stack.is_empty(), "a planeswalker isn't a player");

    let s = Scenario::new()
        .battlefield(P0, &[MERIADOC_BRANDYBUCK])
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &MERIADOC_BRANDYBUCK)], P1));
    assert_eq!(foods(&s, P0).len(), 1);
}

/// Your legendary creature gains deathtouch; a nonlegendary creature isn't a
/// legal target.
#[test]
fn mirkwood_spider_gives_a_legend_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_SPIDER, PEREGRIN_TOOK, CELEBORN_THE_WISE])
        .step(Step::DeclareAttackers)
        .build();
    let spider = bf(&s, P0, &MIRKWOOD_SPIDER);
    let pippin = bf(&s, P0, &PEREGRIN_TOOK);
    let s = attack(&s, P0, &[spider], P1);
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: obj(spider),
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, obj(pippin)));
    assert!(s.has_keyword(pippin, Keyword::Deathtouch));

    let s = Scenario::new()
        .battlefield(P0, &[MIRKWOOD_SPIDER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &MIRKWOOD_SPIDER)], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Any Food for a counter and vigilance, at sorcery speed only.
#[test]
fn mushroom_watchdogs_eats_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[MUSHROOM_WATCHDOGS, TOUGH_COOKIE, SOL_RING])
        .build();
    let dogs = bf(&s, P0, &MUSHROOM_WATCHDOGS);
    let cookie = bf(&s, P0, &TOUGH_COOKIE);
    let ring = bf(&s, P0, &SOL_RING);
    let i = ability_index(&s, dogs, "Sacrifice a Food");
    let eat = |s: &GameState, food| activate(s, P0, dogs, i, vec![], sacrificing(food));
    assert!(eat(&s, ring).is_err(), "not a Food");
    let s2 = resolve_top(&eat(&s, cookie).unwrap());
    assert_eq!(pt(&s2, dogs), (3, 3));
    assert!(s2.has_keyword(dogs, Keyword::Vigilance));
    let upkeep = Scenario::new()
        .battlefield(P0, &[MUSHROOM_WATCHDOGS, TOUGH_COOKIE])
        .step(Step::Upkeep)
        .build();
    let dogs = bf(&upkeep, P0, &MUSHROOM_WATCHDOGS);
    let cookie = bf(&upkeep, P0, &TOUGH_COOKIE);
    assert!(activate(&upkeep, P0, dogs, i, vec![], sacrificing(cookie)).is_err());
}

/// A Food more each time you create tokens, once for the event, tapped if
/// they are; not for the opponent's tokens. Three Foods draw a card.
#[test]
fn peregrin_took_adds_a_food_and_eats_three() {
    let soldiers = |name, player| {
        free_spell(
            name,
            Effect::CreateTokens {
                player,
                token: Box::new(CardDefinition::creature_token(
                    "Soldier",
                    &[],
                    &["Soldier"],
                    1,
                    1,
                )),
                count: Amount::Fixed(2),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[PEREGRIN_TOOK, TOUGH_COOKIE])
        .card_in_hand(P0, soldiers("test-mine", PlayerRef::Controller))
        .card_in_hand(P0, soldiers("test-theirs", PlayerRef::EachOpponent))
        .hand(P0, &[MANY_PARTINGS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let theirs = play(&s, P0, &OracleId::new("test-theirs"), vec![]);
    assert_eq!(foods(&theirs, P0).len(), 1, "only Tough Cookie");
    assert!(foods(&theirs, P1).is_empty());
    let s = play(&s, P0, &OracleId::new("test-mine"), vec![]);
    assert_eq!(count_named(&s, "Soldier Token"), 2);
    assert_eq!(count_named(&s, "Food Token"), 1);
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    assert!(s.object(food).unwrap().tapped, "tapped as they are");

    let pippin = bf(&s, P0, &PEREGRIN_TOOK);
    let i = ability_index(&s, pippin, "Sacrifice three Foods");
    let two = foods(&s, P0);
    assert_eq!(two.len(), 2);
    assert!(activate(&s, P0, pippin, i, vec![], sacrifices(&two)).is_err());
    // A Food created comes with another.
    let s = choose(&play(&s, P0, &MANY_PARTINGS, vec![]), P0, vec![]);
    let four = foods(&s, P0);
    assert_eq!(four.len(), 4);
    let before = hand_size(&s, P0);
    let s = activate(&s, P0, pippin, i, vec![], sacrifices(&four[..3])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), before + 1);
    assert_eq!(foods(&s, P0).len(), 1);
}

fn count_named(s: &GameState, name: &str) -> usize {
    s.permanents().filter(|o| o.card.name == name).count()
}

/// +4/+4 for a Food sacrificed as it resolves, +2/+2 without one; with an
/// illegal target there's no Food to sacrifice.
#[test]
fn pippins_bravery_is_braver_with_a_food() {
    let s = Scenario::new()
        .hand(P0, &[PIPPINS_BRAVERY])
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS, TOUGH_COOKIE])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cookie = bf(&s, P0, &TOUGH_COOKIE);
    let bravery = cast(&s, P0, &PIPPINS_BRAVERY, obj(bears), pay_pool());
    let asked = resolve_top(&bravery);
    let eaten = choose(&asked, P0, vec![cookie]);
    assert_eq!(pt(&eaten, bears), (6, 6));
    assert!(eaten.find_on_battlefield(P0, &TOUGH_COOKIE).is_none());
    let kept = choose(&asked, P0, vec![]);
    assert_eq!(pt(&kept, bears), (4, 4));
    assert!(kept.find_on_battlefield(P0, &TOUGH_COOKIE).is_some());

    let s = act(&bravery, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &UNSUMMON, obj(bears), pay_pool()));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &TOUGH_COOKIE).is_some());
}

/// Itself or another Treefolk of yours entering pumps up to two creatures;
/// another creature entering doesn't.
#[test]
fn quickbeam_upstart_ent_pumps_two_for_each_treefolk() {
    let s = Scenario::new()
        .hand(P0, &[QUICKBEAM_UPSTART_ENT, EBONY_TREEFOLK, SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 9)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &QUICKBEAM_UPSTART_ENT, vec![]);
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, giant), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(giant, Keyword::Trample));
    let s = play(&s, P0, &EBONY_TREEFOLK, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert_eq!(pt(&s, bears), (6, 6));
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Looks at as many cards as the creature's mana value; only a creature card
/// sharing no creature type with your creatures may go to hand, the rest to
/// the bottom.
#[test]
fn radagast_the_brown_finds_a_new_kind_of_creature() {
    let s = Scenario::new()
        .hand(P0, &[RADAGAST_THE_BROWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(
            P0,
            &[
                FOREST,
                RUNECLAW_BEAR,
                FUGITIVE_WIZARD,
                HILL_GIANT,
                CRAW_WURM,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let library = s.player(P0).library.to_vec();
    let s = resolve_top(&play(&s, P0, &RADAGAST_THE_BROWN, vec![]));
    let pick = |i: usize| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![library[i]],
            },
            &ApplyFlags::NONE,
        )
    };
    for (i, why) in [
        (0, "a land"),
        (1, "a Bear"),
        (2, "a Wizard, like Radagast"),
        (4, "the fifth card"),
    ] {
        assert!(pick(i).is_err(), "{why}");
    }
    let found = pick(3).unwrap();
    assert!(found.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(
        found.player(P0).library[0],
        library[4],
        "the rest went under"
    );
    let none = choose(&s, P0, vec![]);
    assert_eq!(hand_size(&none, P0), 0);
    assert_eq!(none.player(P0).library[0], library[4]);
}

/// A token doesn't trigger it, but a token copy of Radagast triggers its own
/// ability (and dies to the legend rule with it on the stack).
#[test]
fn radagast_the_brown_ignores_other_tokens() {
    for (target, triggers) in [(GRIZZLY_BEARS, false), (RADAGAST_THE_BROWN, true)] {
        let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Copier", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        );
        let s = Scenario::new()
            .card_in_hand(P0, copy)
            .battlefield(P0, &[RADAGAST_THE_BROWN, GRIZZLY_BEARS])
            .library(P0, &[HILL_GIANT, FOREST, FOREST, FOREST, FOREST])
            .build();
        let target = bf(&s, P0, &target);
        let s = play(&s, P0, &OracleId::new("test-copy"), obj(target));
        let s = match &s.pending {
            Some(Decision::LegendRule { .. }) => choose(&s, P0, vec![target]),
            _ => s,
        };
        assert_eq!(s.stack.len(), usize::from(triggers));
    }
}

/// The card returned and a Food; with its target gone, neither.
#[test]
fn revive_the_shire_returns_a_permanent_card_and_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[REVIVE_THE_SHIRE])
        .graveyard(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(try_cast(&s, P0, &REVIVE_THE_SHIRE, obj(shock), pay_pool()).is_err());
    let s = play(&s, P0, &REVIVE_THE_SHIRE, obj(forest));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(foods(&s, P0).len(), 1);

    let s = Scenario::new()
        .hand(P0, &[REVIVE_THE_SHIRE])
        .graveyard(P0, &[FOREST])
        .card_in_hand(
            P1,
            CardDefinition::instant(OracleId::new("test-exile"), "Exiler", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = cast(&s, P0, &REVIVE_THE_SHIRE, obj(forest), pay_pool());
    let s = act(&s, GameAction::pass(P0));
    let exiler = OracleId::new("test-exile");
    let s = resolve_stack(&cast(&s, P1, &exiler, obj(forest), pay_pool()));
    assert!(foods(&s, P0).is_empty());
}

/// With too few lands in the library, every one enters and the other cards
/// stay in the library.
#[test]
fn the_ring_goes_south_can_run_out_of_lands() {
    let s = Scenario::new()
        .hand(P0, &[THE_RING_GOES_SOUTH])
        .battlefield(P0, &[MERIADOC_BRANDYBUCK, PEREGRIN_TOOK])
        .library(P0, &[SHOCK, FOREST, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let merry = bf(&s, P0, &MERIADOC_BRANDYBUCK);
    let s = choose(&play(&s, P0, &THE_RING_GOES_SOUTH, vec![]), P0, vec![merry]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// X counts the Ring-bearer, legendary by the time the cards are revealed;
/// the lands enter tapped and the rest go to the bottom.
#[test]
fn the_ring_goes_south_finds_a_land_for_each_legend() {
    for (creatures, lands) in [
        (vec![], 0),
        (vec![GRIZZLY_BEARS], 1),
        (vec![GRIZZLY_BEARS, PEREGRIN_TOOK], 2),
    ] {
        let s = Scenario::new()
            .hand(P0, &[THE_RING_GOES_SOUTH])
            .battlefield(P0, &creatures)
            .library(P0, &[SHOCK, FOREST, HILL_GIANT, BAYOU, ISLAND])
            .mana(P0, ManaType::Green, 4)
            .build();
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        let mut s = play(&s, P0, &THE_RING_GOES_SOUTH, vec![]);
        if s.pending.is_some() {
            let bears = bf(&s, P0, &GRIZZLY_BEARS);
            s = choose(&s, P0, vec![bears]);
        }
        assert_eq!(s.player(P0).ring_tempted, 1);
        let found = s.objects_matching(
            &ObjectFilter::permanent().with_type(CardType::Land),
            P0,
            None,
        );
        assert_eq!(found.len(), lands);
        assert!(found.iter().all(|id| s.object(*id).unwrap().tapped));
        assert_eq!(s.player(P0).library.len(), 5 - lands);
        if lands == 2 {
            assert_eq!(s.player(P0).library[0], island);
        }
    }
}

/// As it enters the Ring tempts you; at your end step a permanent you
/// controlled having left the battlefield this turn (before it entered, too)
/// puts one counter on your creature. Nothing left: no trigger.
#[test]
fn shortcut_to_mushrooms_grows_a_creature_after_a_loss() {
    for (lost, theirs) in [(2, false), (0, false), (0, true)] {
        let s = Scenario::new()
            .hand(P0, &[SHORTCUT_TO_MUSHROOMS, UNSUMMON, UNSUMMON])
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let mut gone = vec![bf(&s, P0, &SAVANNAH_LIONS), bf(&s, P0, &HILL_GIANT)];
        gone.truncate(lost);
        if theirs {
            gone = vec![bf(&s, P1, &AIR_ELEMENTAL)];
        }
        let mut s = s;
        for id in gone {
            s = play(&s, P0, &UNSUMMON, obj(id));
        }
        s = resolve_stack(&cast(&s, P0, &SHORTCUT_TO_MUSHROOMS, vec![], pay_pool()));
        if s.pending.is_some() {
            s = choose(&s, P0, vec![bears]);
        }
        assert_eq!(s.player(P0).ring_tempted, 1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. })) || s.turn.step == Step::End
        });
        if lost == 0 {
            assert!(s.stack.is_empty() && s.pending.is_none());
            continue;
        }
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, obj(bears))
        } else {
            s
        };
        let s = resolve_stack(&s);
        assert_eq!(plus_ones(&s, bears), 1);
    }
}

/// An artifact, an enchantment or a creature with flying, and scry 1.
#[test]
fn shower_of_arrows_destroys_a_flyer_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[SHOWER_OF_ARROWS])
        .battlefield(P1, &[AIR_ELEMENTAL, SOL_RING, PACIFISM, HILL_GIANT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &SHOWER_OF_ARROWS, obj(giant), pay_pool()).is_err());
    for card in [AIR_ELEMENTAL, SOL_RING] {
        let s = play(&s, P0, &SHOWER_OF_ARROWS, obj(bf(&s, P1, &card)));
        assert_eq!(scrying(&s), 1);
        assert!(s.find_in_graveyard(P1, &card).is_some());
    }
}

/// Your creature deals its power to theirs, taking nothing back, and you get
/// a Food.
#[test]
fn stew_the_coneys_bites_and_makes_a_food() {
    let s = Scenario::new()
        .hand(P0, &[STEW_THE_CONEYS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let wrong = vec![Target::Object(wurm), Target::Object(giant)];
    assert!(try_cast(&s, P0, &STEW_THE_CONEYS, wrong, pay_pool()).is_err());
    let right = vec![Target::Object(giant), Target::Object(wurm)];
    let s = play(&s, P0, &STEW_THE_CONEYS, right);
    assert_eq!(s.object(wurm).unwrap().damage, 3);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert_eq!(foods(&s, P0).len(), 1);
}

/// Any colour of mana; or another creature gets +3/+3 and trample, not
/// itself.
#[test]
fn wose_pathfinder_makes_mana_or_pumps_another() {
    let s = Scenario::new()
        .battlefield(P0, &[WOSE_PATHFINDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let wose = bf(&s, P0, &WOSE_PATHFINDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let blue = activate_for_mana(&s, P0, wose, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    let i = ability_index(&s, wose, "Another target creature");
    assert!(activate(&s, P0, wose, i, obj(wose), pay_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, wose, i, obj(bears), pay_pool()).unwrap());
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.object(wose).unwrap().tapped);
}

/// A test spell putting a lore counter on target permanent.
fn lore_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-lore"), "Test Lore", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::Named("lore".to_string()),
            count: Amount::Fixed(1),
        },
    )
}

/// Each chapter notes a type not noted yet, and grows the next creature
/// spell of the type it noted: chapters in the same turn keep their own.
#[test]
fn long_list_of_the_ents_grows_the_next_of_each_type() {
    let s = Scenario::new()
        .hand(P0, &[LONG_LIST_OF_THE_ENTS])
        .hand(
            P0,
            &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES, ELVISH_MYSTIC],
        )
        .card_in_hand(P0, lore_spell())
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = resolve_top(&play(&s, P0, &LONG_LIST_OF_THE_ENTS, vec![]));
    let s = name(&s, P0, "Bear");
    let saga = bf(&s, P0, &LONG_LIST_OF_THE_ENTS);
    let lore = s.find_in_hand_named(P0, "Test Lore").unwrap();
    let s = resolve_top(&cast_from(&s, P0, lore, obj(saga), Payment::default()).unwrap());
    let s = resolve_top(&s);
    let bear_again = GameAction::ChooseName {
        player: P0,
        name: "Bear".to_string(),
    };
    assert!(apply(&s, bear_again, &ApplyFlags::NONE).is_err());
    let mut s = name(&s, P0, "Elf");
    let mut grown = vec![];
    for card in [&LLANOWAR_ELVES, &GRIZZLY_BEARS, &BEAR_CUB, &ELVISH_MYSTIC] {
        s = resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()));
        grown.push(plus_ones(&s, bf(&s, P0, card)));
    }
    assert_eq!(grown, [1, 1, 0, 0]);
}

/// The type noted waits for a spell only this turn.
#[test]
fn long_list_of_the_ents_lasts_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[LONG_LIST_OF_THE_ENTS])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &LONG_LIST_OF_THE_ENTS, vec![]));
    let s = name(&s, P0, "Bear");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let s = name(&s, P0, "Elf");
    let forests: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s =
        resolve_stack(&try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&forests)).unwrap());
    assert_eq!(plus_ones(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
}
