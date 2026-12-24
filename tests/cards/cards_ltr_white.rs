//! Behaviour tests for the white The Lord of the Rings: Tales of
//! Middle-earth (LTR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The Food token's definition, for a Scenario.
fn food() -> CardDefinition {
    cards::tokens::all()
        .into_iter()
        .find(|t| t.oracle_id == Some(cards::token_ids::FOOD))
        .unwrap()
}

/// A {0} sorcery "`name`" that does `effect`.
fn free_spell(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(targets, effect)
}

/// "The Ring tempts you." {0}
fn tempt() -> CardDefinition {
    free_spell("Test Tempt", vec![], Effect::ring_tempts_you())
}

/// "Destroy target permanent." {0}
fn smite() -> CardDefinition {
    free_spell(
        "Test Smite",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A vanilla creature of these types.
fn vanilla(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", types, power, toughness)
}

/// P0 casts the card with this name from hand, paying from the pool.
fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    cast_from(s, P0, card, targets, Payment::from_pool()).unwrap()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many Food tokens the player controls.
fn foods(s: &GameState, player: PlayerId) -> usize {
    named(s, player, "Food Token").len()
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// P0's Ring-bearer.
fn bearer(s: &GameState) -> Option<ObjectId> {
    s.objects_matching(&ObjectFilter::your_ring_bearer(), P0, None)
        .first()
        .copied()
}

fn tempted(s: &GameState) -> u32 {
    s.player(P0).ring_tempted
}

fn asks_for_targets(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

fn hope() -> CounterKind {
    CounterKind::Named("hope".into())
}

/// Banish from Edoras: {4}{W}, {2} less if it targets a tapped creature.
#[test]
fn banish_from_edoras_is_cheaper_on_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[BANISH_FROM_EDORAS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &BANISH_FROM_EDORAS, vec![obj(bears)], pool()).is_err());
    let s = play(&s, P0, &BANISH_FROM_EDORAS, vec![obj(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// The Battle of Bywater: every creature with power 3 or greater dies, then
/// a Food for each creature you still control.
#[test]
fn the_battle_of_bywater_makes_a_food_for_each_survivor() {
    let s = Scenario::new()
        .hand(P0, &[THE_BATTLE_OF_BYWATER])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &THE_BATTLE_OF_BYWATER, vec![]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GIANT_SPIDER).is_some());
    assert_eq!((foods(&s, P0), foods(&s, P1)), (2, 0));
}

/// Bill the Pony enters with two Foods; one sacrificed makes a creature you
/// control deal combat damage equal to its toughness, its power unchanged.
#[test]
fn bill_the_pony_makes_a_creature_hit_with_its_toughness() {
    let s = Scenario::new()
        .hand(P0, &[BILL_THE_PONY])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &BILL_THE_PONY, vec![]));
    assert_eq!(foods(&s, P0), 2);
    let (bill, spider) = (bf(&s, P0, &BILL_THE_PONY), bf(&s, P0, &GIANT_SPIDER));
    let i = ability_index(&s, bill, "Sacrifice a Food");
    let food = named(&s, P0, "Food Token")[0];
    let theirs = obj(bf(&s, P1, &GRIZZLY_BEARS));
    let used = |t| activate(&s, P0, bill, i, vec![t], sacrificing(food));
    assert!(used(theirs).is_err(), "a creature you control");
    let without = activate(&s, P0, bill, i, vec![obj(spider)], sacrificing(bill));
    assert!(without.is_err(), "Bill is no Food");
    let s = resolve_top(&used(obj(spider)).unwrap());
    assert_eq!(foods(&s, P0), 1);
    assert_eq!(pt(&s, spider), (2, 4));
    let s = hit_unblocked(&s, spider);
    assert_eq!(s.player(P1).life, 16);
}

/// Bill the Pony: until end of turn only.
#[test]
fn bill_the_ponys_effect_ends_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BILL_THE_PONY])
        .permanent(P0, food())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bill = bf(&s, P0, &BILL_THE_PONY);
    let food = named(&s, P0, "Food Token")[0];
    let i = ability_index(&s, bill, "Sacrifice a Food");
    let s = resolve_top(&activate(&s, P0, bill, i, vec![obj(bill)], sacrificing(food)).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(hit_unblocked(&s, bill).player(P1).life, 19);
}

/// Boromir, Warden of the Tower counters an opponent's spell no mana was
/// spent on, and no other.
#[test]
fn boromir_warden_of_the_tower_counters_free_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOROMIR_WARDEN_OF_THE_TOWER])
        .hand(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let paid = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(paid.stack.len(), 1, "mana was spent");
    let freely = cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(freely.stack.len(), 2);
    let s = resolve_stack(&freely);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());

    // Your own free spells are fine.
    let s = Scenario::new()
        .battlefield(P0, &[BOROMIR_WARDEN_OF_THE_TOWER])
        .hand(P0, &[ORNITHOPTER])
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Boromir sacrificed: your creatures are indestructible, theirs aren't, and
/// the Ring tempts you.
#[test]
fn boromir_warden_of_the_tower_protects_and_the_ring_tempts() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROMIR_WARDEN_OF_THE_TOWER, GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let s = use_ability(
        &s,
        P0,
        &BOROMIR_WARDEN_OF_THE_TOWER,
        "Sacrifice Boromir",
        vec![],
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &BOROMIR_WARDEN_OF_THE_TOWER)
            .is_some()
    );
    let s = choose(&resolve_top(&s), P0, vec![lions]);
    assert_eq!((tempted(&s), bearer(&s)), (1, Some(lions)));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Indestructible));
}

/// Dawn of a New Age: a hope counter for each creature you control; each end
/// step one becomes a card, and with the last it's sacrificed for 4 life.
#[test]
fn dawn_of_a_new_age_draws_until_hope_runs_out() {
    let s = Scenario::new()
        .hand(P0, &[DAWN_OF_A_NEW_AGE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &DAWN_OF_A_NEW_AGE, vec![]);
    let dawn = bf(&s, P0, &DAWN_OF_A_NEW_AGE);
    let left = |s: &GameState| s.object(dawn).unwrap().counters.get(&hope()).copied();
    assert_eq!(left(&s), Some(2));
    let trigger = |s: &GameState| advance_until(s, |s| s.stack.len() == 1);
    let s = trigger(&s);
    let one = resolve_top(&s);
    assert_eq!(left(&one), Some(1));
    assert_eq!(one.player(P0).hand.len(), 1);
    assert_eq!(one.player(P0).life, 20);
    let s = trigger(&one);
    assert_eq!((s.turn.active_player, s.turn.step), (P0, Step::End));
    let cards = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), cards + 1);
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &DAWN_OF_A_NEW_AGE).is_some());
}

/// Dawn of a New Age with no creatures: no counter to remove, no card; it
/// still has none on it, so it's sacrificed for 4 life.
#[test]
fn dawn_of_a_new_age_without_creatures_only_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[DAWN_OF_A_NEW_AGE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 2)
        .build();
    let s = play(&s, P0, &DAWN_OF_A_NEW_AGE, vec![]);
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &DAWN_OF_A_NEW_AGE).is_some());
}

/// Dawn of a New Age destroyed with its trigger on the stack: no counter is
/// removed, and it last had one, so there's neither a card nor life.
#[test]
fn dawn_of_a_new_age_destroyed_in_response_does_nothing() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[DAWN_OF_A_NEW_AGE, PLAINS, PLAINS])
        .counters(P0, &DAWN_OF_A_NEW_AGE, hope(), 1)
        .hand(P0, &[DISENCHANT])
        .unknown_library(P0, 2)
        .build();
    let dawn = bf(&s, P0, &DAWN_OF_A_NEW_AGE);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = cast(&s, P0, &DISENCHANT, vec![obj(dawn)], Payment::tap(&plains));
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &DAWN_OF_A_NEW_AGE).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).life, 20);
}

/// Dúnedain Blade: +2/+1; "Equip Human {1}" for a Human only, "Equip {3}"
/// for anyone.
#[test]
fn dunedain_blade_equips_humans_cheaply() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNEDAIN_BLADE, PROTECTOR_OF_GONDOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let blade = bf(&s, P0, &DUNEDAIN_BLADE);
    let (human, bears) = (bf(&s, P0, &PROTECTOR_OF_GONDOR), bf(&s, P0, &GRIZZLY_BEARS));
    let abilities = s.ability_list(blade);
    let quality = abilities
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    let plain = abilities
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let equip = |i, who| activate(&s, P0, blade, i, vec![obj(who)], Payment::from_pool());
    assert!(equip(quality, bears).is_err());
    let on_human = resolve_top(&equip(quality, human).unwrap());
    assert_eq!(pt(&on_human, human), (5, 4));
    assert_eq!(on_human.player(P0).mana_pool.total(), 2);
    let on_bears = resolve_top(&equip(plain, bears).unwrap());
    assert_eq!(pt(&on_bears, bears), (4, 3));
    assert_eq!(on_bears.player(P0).mana_pool.total(), 0);
}

/// Eagles of the North: the creatures you control as it resolves get +1/+0
/// and first strike; later arrivals don't.
#[test]
fn eagles_of_the_north_strike_first() {
    let s = Scenario::new()
        .hand(P0, &[EAGLES_OF_THE_NORTH, SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&play(&s, P0, &EAGLES_OF_THE_NORTH, vec![]));
    let (eagles, bears) = (bf(&s, P0, &EAGLES_OF_THE_NORTH), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!((pt(&s, eagles), pt(&s, bears)), ((4, 3), (3, 2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(pt(&s, lions), (2, 1));
    assert!(!s.has_keyword(lions, Keyword::FirstStrike));
}

/// Eagles of the North: "Plainscycling {1}" finds a Plains, not a Forest.
#[test]
fn eagles_of_the_north_plainscycles() {
    let s = Scenario::new()
        .hand(P0, &[EAGLES_OF_THE_NORTH])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let eagles = s.find_in_hand(P0, &EAGLES_OF_THE_NORTH).unwrap();
    let i = ability_index(&s, eagles, "cycling");
    let s = resolve_top(&activate(&s, P0, eagles, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &EAGLES_OF_THE_NORTH).is_some());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let taking = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, taking(forest), &ApplyFlags::NONE).is_err());
    let s = act(&s, taking(plains));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Eastfarthing Farmer: the Food is made first, then the target is chosen
/// (603.12) and gets +1/+1 for each Food.
#[test]
fn eastfarthing_farmer_feeds_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[EASTFARTHING_FARMER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, food())
        .permanent(P1, food())
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &EASTFARTHING_FARMER, vec![]);
    assert!(!asks_for_targets(&s), "not as it triggers");
    let s = resolve_top(&s);
    assert_eq!(foods(&s, P0), 2);
    assert!(asks_for_targets(&s));
    let giant = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &HILL_GIANT))],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 4));
}

/// East-Mark Cavalier destroys a Goblin or Orc it damages, and nothing else.
#[test]
fn east_mark_cavalier_destroys_goblins_and_orcs() {
    for (kind, dies) in [("Orc", true), ("Goblin", true), ("Elf", false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EAST_MARK_CAVALIER])
            .permanent(P1, vanilla("Test Wall", &[kind], 0, 5))
            .build();
        let cavalier = bf(&s, P0, &EAST_MARK_CAVALIER);
        let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[cavalier], P1));
        assert!(!s.object(cavalier).unwrap().tapped, "vigilance");
        let s = block(&s, P1, wall, cavalier);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::EndOfCombat && s.stack.is_empty()
        });
        assert_eq!(
            s.find_on_battlefield_named(P1, "Test Wall").is_none(),
            dies,
            "{kind}"
        );
    }
}

/// Éowyn, Lady of Rohan: first strike or vigilance, her controller's choice,
/// for the target; both, with no choice, if it's equipped.
#[test]
fn eowyn_lady_of_rohan_gives_one_or_both() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[EOWYN_LADY_OF_ROHAN])
            .battlefield(P1, &[GRIZZLY_BEARS])
    };
    let resolve = |s: &GameState| {
        let s = advance_until(s, asks_for_targets);
        assert_eq!(s.turn.step, Step::BeginningOfCombat);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        (
            resolve_top(&choose_targets(&s, P0, vec![obj(bears)])),
            bears,
        )
    };
    let has = |s: &GameState, id| {
        (
            s.has_keyword(id, Keyword::FirstStrike),
            s.has_keyword(id, Keyword::Vigilance),
        )
    };
    let (s, bears) = resolve(&base().build());
    assert!(s.pending.is_some());
    assert_eq!(has(&option(&s, P0, 0), bears), (true, false));
    assert_eq!(has(&option(&s, P0, 1), bears), (false, true));
    let equipped = base().attached(P0, &LEONIN_SCIMITAR, P1, &GRIZZLY_BEARS);
    let (s, bears) = resolve(&equipped.build());
    assert!(s.pending.is_none());
    assert_eq!(has(&s, bears), (true, true));
}

/// Éowyn, Lady of Rohan: your equip abilities cost {1} less, the qualified
/// ones too, never below {0}; an opponent's don't.
#[test]
fn eowyn_lady_of_rohan_makes_equipping_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[EOWYN_LADY_OF_ROHAN, DUNEDAIN_BLADE])
        .battlefield(P0, &[LEONIN_SCIMITAR])
        .build();
    let (eowyn, blade) = (
        bf(&s, P0, &EOWYN_LADY_OF_ROHAN),
        bf(&s, P0, &DUNEDAIN_BLADE),
    );
    let equip = |s: &GameState, p, what, quality| {
        let i = s
            .ability_list(what)
            .iter()
            .position(|a| match a {
                Ability::EquipQuality { .. } => quality,
                Ability::Equip(_) => !quality,
                _ => false,
            })
            .unwrap();
        activate(s, p, what, i, vec![obj(eowyn)], Payment::from_pool())
    };
    // "Equip Human {1}" and the Scimitar's "Equip {1}" are free, "Equip {3}"
    // isn't.
    assert!(equip(&s, P0, blade, true).is_ok());
    assert!(equip(&s, P0, bf(&s, P0, &LEONIN_SCIMITAR), false).is_ok());
    assert!(equip(&s, P0, blade, false).is_err());
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    assert!(equip(&s, P0, blade, false).is_ok());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EOWYN_LADY_OF_ROHAN])
        .battlefield(P1, &[LEONIN_SCIMITAR, GRIZZLY_BEARS])
        .build();
    let (scimitar, bears) = (bf(&s, P1, &LEONIN_SCIMITAR), bf(&s, P1, &GRIZZLY_BEARS));
    let i = ability_index(&s, scimitar, "Equip");
    let pool = Payment::from_pool();
    assert!(activate(&s, P1, scimitar, i, vec![obj(bears)], pool).is_err());
}

/// Errand-Rider of Gondor: draw a card, then a card from hand goes to the
/// bottom of the library, unless you control a legendary creature.
#[test]
fn errand_rider_of_gondor_puts_a_card_back_without_a_legend() {
    let base = || {
        Scenario::new()
            .hand(P0, &[ERRAND_RIDER_OF_GONDOR, SHOCK])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
            .mana(P0, ManaType::White, 3)
    };
    let enter = |s: Scenario| resolve_top(&play(&s.build(), P0, &ERRAND_RIDER_OF_GONDOR, vec![]));
    let s = enter(base());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drawn first");
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.oracle_id, Some(SHOCK));
    let s = enter(base().battlefield(P0, &[ISAMARU_HOUND_OF_KONDA]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Escape from Orthanc: +1/+3, flying, and untapped.
#[test]
fn escape_from_orthanc_untaps_and_lifts_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ESCAPE_FROM_ORTHANC])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ESCAPE_FROM_ORTHANC, vec![obj(bears)]);
    assert_eq!(pt(&s, bears), (3, 5));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Esquire of the King: {4}{W}, or {2}{W} if you control a legendary
/// creature, for +1/+1 on your creatures.
#[test]
fn esquire_of_the_king_is_cheaper_with_a_legend() {
    let base = |mana| {
        Scenario::new()
            .battlefield(P0, &[ESQUIRE_OF_THE_KING, GRIZZLY_BEARS])
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
            .mana(P0, ManaType::White, mana)
    };
    let used = |s: &GameState| {
        use_ability(s, P0, &ESQUIRE_OF_THE_KING, "+1/+1", vec![]).map(|s| resolve_top(&s))
    };
    assert!(used(&base(4).build()).is_err());
    let s = used(&base(5).build()).unwrap();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &ESQUIRE_OF_THE_KING)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ISAMARU_HOUND_OF_KONDA)), (2, 2));
    let legend = |mana| {
        base(mana)
            .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
            .build()
    };
    assert!(used(&legend(2)).is_err());
    assert!(used(&legend(3)).is_ok());
}

/// Faramir, Field Commander: a card at your end step if a creature died under
/// your control this turn, even before he came; not for an opponent's.
#[test]
fn faramir_field_commander_draws_after_a_death() {
    for (whose, cards) in [(P0, 1), (P1, 0)] {
        let s = Scenario::new()
            .card_in_hand(P0, smite())
            .hand(P0, &[FARAMIR_FIELD_COMMANDER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 4)
            .unknown_library(P0, 3)
            .build();
        let bears = bf(&s, whose, &GRIZZLY_BEARS);
        let s = resolve_top(&cast_named(&s, "Test Smite", vec![obj(bears)]));
        let s = play(&s, P0, &FARAMIR_FIELD_COMMANDER, vec![]);
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(s.stack.len(), cards);
        assert_eq!(resolve_stack(&s).player(P0).hand.len(), cards);
    }
}

/// Faramir, Field Commander: a Soldier if the Ring-bearer you chose isn't
/// Faramir, even one who already was; none for Faramir himself.
#[test]
fn faramir_field_commander_makes_a_soldier_for_another_ring_bearer() {
    let s = Scenario::new()
        .card_in_hand(P0, tempt())
        .card_in_hand(P0, tempt())
        .battlefield(P0, &[FARAMIR_FIELD_COMMANDER, GRIZZLY_BEARS])
        .build();
    let (faramir, bears) = (
        bf(&s, P0, &FARAMIR_FIELD_COMMANDER),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let tempted_with = |s: &GameState, who| {
        choose(
            &resolve_top(&cast_named(s, "Test Tempt", vec![])),
            P0,
            vec![who],
        )
    };
    let soldiers = |s: &GameState| named(s, P0, "Human Soldier Token").len();
    let himself = tempted_with(&s, faramir);
    assert!(himself.stack.is_empty());
    let once = resolve_stack(&tempted_with(&s, bears));
    assert_eq!(soldiers(&once), 1);
    let again = resolve_stack(&tempted_with(&once, bears));
    assert_eq!(soldiers(&again), 2);
}

/// Flowering of the White Tree: your legendary creatures get +2/+1 and ward
/// {1}, your others +1/+1; an opponent's nothing.
#[test]
fn flowering_of_the_white_tree_strengthens_legends_most() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLOWERING_OF_THE_WHITE_TREE, ISAMARU_HOUND_OF_KONDA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let (isamaru, bears) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert_eq!((pt(&s, isamaru), pt(&s, bears)), ((4, 3), (3, 3)));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    let shock = |t| cast(&s, P1, &SHOCK, vec![obj(t)], Payment::from_pool());
    assert_eq!(shock(bears).stack.len(), 1, "no ward");
    let warded = resolve_top(&shock(isamaru));
    let countered = pay(&warded, P1, None);
    assert!(countered.stack.is_empty());
    assert_eq!(pt(&countered, isamaru), (4, 3));
}

/// Fog on the Barrow-Downs: the creature is a Spirit and nothing else, and
/// can neither attack nor block.
#[test]
fn fog_on_the_barrow_downs_makes_a_harmless_spirit() {
    let s = Scenario::new()
        .hand(P0, &[FOG_ON_THE_BARROW_DOWNS])
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let (lions, bears) = (bf(&s, P0, &SAVANNAH_LIONS), bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &FOG_ON_THE_BARROW_DOWNS, vec![obj(bears)]);
    assert_eq!(s.characteristics(bears).unwrap().subtypes, vec!["Spirit"]);
    assert_eq!(pt(&s, bears), (2, 2));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[lions], P1).is_ok());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &FOG_ON_THE_BARROW_DOWNS, P1, &GRIZZLY_BEARS)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = to_declare_blockers(&attack(&s, P0, &[lions], P1));
    let blocks = |who: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, who), lions)]);
    assert!(blocks(&GRIZZLY_BEARS).is_err());
    assert!(blocks(&HILL_GIANT).is_ok());
}

/// Forge Anew returns an Equipment card as it enters.
#[test]
fn forge_anew_returns_an_equipment() {
    let s = Scenario::new()
        .hand(P0, &[FORGE_ANEW])
        .graveyard(P0, &[LEONIN_SCIMITAR, ORNITHOPTER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &FORGE_ANEW, vec![]);
    let target = |c: &OracleId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(s.find_in_graveyard(P0, c).unwrap())],
    };
    assert!(apply(&s, target(&ORNITHOPTER), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, target(&LEONIN_SCIMITAR)));
    assert!(s.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_some());
}

/// Forge Anew: on your turn you equip at instant speed, the first time each
/// turn for {0}; on an opponent's turn neither.
#[test]
fn forge_anew_equips_freely_and_at_any_time_on_your_turn() {
    let freely = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let base = || Scenario::new().battlefield(P0, &[FORGE_ANEW, GRIZZLY_BEARS, DUNEDAIN_BLADE]);
    let equip = |s: &GameState, payment| {
        let (blade, bears) = (bf(s, P0, &DUNEDAIN_BLADE), bf(s, P0, &GRIZZLY_BEARS));
        let i = s
            .ability_list(blade)
            .iter()
            .position(|a| matches!(a, Ability::Equip(_)))
            .unwrap();
        activate(s, P0, blade, i, vec![obj(bears)], payment)
    };
    let s = base().step(Step::DeclareAttackers).build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    assert!(equip(&s, Payment::default()).is_err(), "{{3}} isn't paid");
    let s = resolve_top(&equip(&s, freely()).unwrap());
    assert_eq!(pt(&s, bears), (4, 3));
    // The second time this turn costs {3}, still at instant speed.
    assert!(equip(&s, freely()).is_err());
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    assert!(equip(&s, Payment::from_pool()).is_ok());

    let s = base()
        .active_player(P1)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(equip(&s, Payment::from_pool()).is_err());
    assert!(equip(&s, freely()).is_err());
}

/// Frodo, Sauron's Bane: a Citizen becomes a 2/3 lifelink Scout, a Scout a
/// Rogue that keeps them, for good; at the wrong time each does nothing.
#[test]
fn frodo_saurons_bane_grows_from_citizen_to_scout_to_rogue() {
    let s = Scenario::new()
        .battlefield(P0, &[FRODO_SAURONS_BANE])
        .mana(P0, ManaType::Black, 12)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let frodo = bf(&s, P0, &FRODO_SAURONS_BANE);
    let scout = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &FRODO_SAURONS_BANE, "a Citizen,", vec![]).unwrap())
    };
    let rogue = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &FRODO_SAURONS_BANE, "is a Scout,", vec![]).unwrap())
    };
    let types = |s: &GameState| s.characteristics(frodo).unwrap().subtypes.clone();
    let s = rogue(&s);
    assert_eq!(types(&s), ["Halfling", "Citizen"]);
    let s = scout(&s);
    assert_eq!(types(&s), ["Halfling", "Scout"]);
    assert_eq!(pt(&s, frodo), (2, 3));
    assert!(s.has_keyword(frodo, Keyword::Lifelink));
    let s = rogue(&scout(&s));
    assert_eq!(types(&s), ["Halfling", "Rogue"]);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(types(&s), ["Halfling", "Rogue"]);
    assert_eq!(pt(&s, frodo), (2, 3));
    assert!(s.has_keyword(frodo, Keyword::Lifelink));
}

/// Frodo, Sauron's Bane, a Rogue, deals combat damage to a player: the Ring
/// tempts you, or if it already has four times, that player loses the game.
#[test]
fn frodo_saurons_bane_ends_the_game_once_tempted_four_times() {
    for times in [3, 4] {
        let mut s = Scenario::new()
            .battlefield(P0, &[FRODO_SAURONS_BANE])
            .mana(P0, ManaType::Black, 5)
            .unknown_library(P0, 5);
        for _ in 0..times {
            s = s.card_in_hand(P0, tempt());
        }
        let mut s = s.build();
        for _ in 0..times {
            s = resolve_top(&cast_named(&s, "Test Tempt", vec![]));
        }
        assert_eq!(tempted(&s), times);
        let frodo = bf(&s, P0, &FRODO_SAURONS_BANE);
        for i in ["a Citizen,", "is a Scout,"] {
            s = resolve_top(&use_ability(&s, P0, &FRODO_SAURONS_BANE, i, vec![]).unwrap());
        }
        let s = attack(&to_declare_attackers(&s), P0, &[frodo], P1);
        let s = resolve_stack(&s);
        let s = if s.pending.is_some() {
            // The Ring's second ability: draw, then discard.
            let card = s.player(P0).hand[0];
            choose(&s, P0, vec![card])
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        let s = resolve_stack(&s);
        if times == 4 {
            assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
        } else {
            assert!(!s.is_finished());
            assert_eq!(tempted(&s), 4);
        }
    }
}

/// Gandalf the White: legendary spells and artifact spells at instant speed,
/// others not.
#[test]
fn gandalf_the_white_casts_legends_and_artifacts_at_any_time() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GANDALF_THE_WHITE])
        .hand(P0, &[ORNITHOPTER, ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let casts = |c: &OracleId| try_cast(&s, P0, c, vec![], Payment::from_pool()).is_ok();
    assert!(casts(&ORNITHOPTER));
    assert!(casts(&ISAMARU_HOUND_OF_KONDA));
    assert!(!casts(&SAVANNAH_LIONS));
}

/// Gandalf the White: a legendary permanent or an artifact entering, whoever
/// controls it, makes your permanents' abilities trigger twice; Gandalf
/// entering too; another permanent doesn't.
#[test]
fn gandalf_the_white_doubles_enters_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[GANDALF_THE_WHITE, SOUL_WARDEN])
        .battlefield(P1, &[SOUL_WARDEN])
        .hand(P0, &[ORNITHOPTER, ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    for (card, gained) in [
        (&ORNITHOPTER, 2),
        (&ISAMARU_HOUND_OF_KONDA, 2),
        (&SAVANNAH_LIONS, 1),
    ] {
        let s = resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).life, 20 + gained);
        assert_eq!(s.player(P1).life, 21, "their Warden isn't yours");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_WARDEN])
        .hand(P0, &[GANDALF_THE_WHITE])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &GANDALF_THE_WHITE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
}

/// Gandalf the White: so does one leaving, judged as it was on the
/// battlefield: a creature that's legendary as your Ring-bearer.
#[test]
fn gandalf_the_white_doubles_leaves_triggers() {
    for is_bearer in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[GANDALF_THE_WHITE, TOOK_REAPER])
            .card_in_hand(P0, tempt())
            .card_in_hand(P0, smite())
            .build();
        let (gandalf, reaper) = (bf(&s, P0, &GANDALF_THE_WHITE), bf(&s, P0, &TOOK_REAPER));
        let s = resolve_top(&cast_named(&s, "Test Tempt", vec![]));
        let s = choose(&s, P0, vec![if is_bearer { reaper } else { gandalf }]);
        let s = resolve_stack(&cast_named(&s, "Test Smite", vec![obj(reaper)]));
        assert_eq!(tempted(&s), if is_bearer { 3 } else { 2 });
    }
}

/// Hobbit's Sting: your creatures plus your Foods, a Food creature counted
/// twice.
#[test]
fn hobbits_sting_counts_creatures_and_foods() {
    let s = Scenario::new()
        .hand(P0, &[HOBBITS_STING])
        .battlefield(P0, &[GRIZZLY_BEARS, TOUGH_COOKIE])
        .permanent(P0, food())
        .permanent(P1, food())
        .permanent(P1, vanilla("Test Wall", &["Wall"], 0, 9))
        .mana(P0, ManaType::White, 2)
        .build();
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = play(&s, P0, &HOBBITS_STING, vec![obj(wall)]);
    assert_eq!(s.object(wall).unwrap().damage, 4);
}

/// Landroval, Horizon Witness: two creatures attacking the player give an
/// attacker without flying flying; Landroval needn't be one of them.
#[test]
fn landroval_horizon_witness_lifts_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LANDROVAL_HORIZON_WITNESS, GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .build();
    let (landroval, bears, lions) = (
        bf(&s, P0, &LANDROVAL_HORIZON_WITNESS),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &SAVANNAH_LIONS),
    );
    assert!(attack(&s, P0, &[bears], P1).pending.is_none(), "only one");
    let s = attack(&s, P0, &[bears, lions], P1);
    let target = |id| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(id)],
    };
    assert!(apply(&s, target(landroval), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, target(lions)));
    assert!(s.has_keyword(lions, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Landroval: a creature attacking a planeswalker doesn't count.
#[test]
fn landroval_horizon_witness_ignores_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LANDROVAL_HORIZON_WITNESS, GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .permanent(P1, test_jace())
        .build();
    let jace = s.permanents_controlled_by(P1)[0];
    let attacks = |at: AttackTarget| {
        let attackers = vec![
            AttackDeclaration {
                attacker: bf(&s, P0, &GRIZZLY_BEARS),
                target: AttackTarget::Player(P1),
            },
            AttackDeclaration {
                attacker: bf(&s, P0, &SAVANNAH_LIONS),
                target: at,
            },
        ];
        act(&s, GameAction::declare_attackers(P0, attackers).build())
    };
    assert!(!asks_for_targets(&attacks(AttackTarget::Planeswalker(
        jace
    ))));
    assert!(asks_for_targets(&attacks(AttackTarget::Player(P1))));
}

/// Lost to Legend: a nonland historic permanent goes fourth from the top, or
/// to the bottom of a library with fewer than three cards.
#[test]
fn lost_to_legend_puts_a_historic_permanent_fourth_from_the_top() {
    for (cards, at) in [(5, 3), (3, 3), (2, 2)] {
        let s = Scenario::new()
            .hand(P0, &[LOST_TO_LEGEND])
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA, KARAKAS, GRIZZLY_BEARS])
            .unknown_library(P1, cards)
            .mana(P0, ManaType::White, 2)
            .build();
        let at_card = |c: &OracleId| {
            try_cast(
                &s,
                P0,
                &LOST_TO_LEGEND,
                vec![obj(bf(&s, P1, c))],
                Payment::from_pool(),
            )
        };
        assert!(at_card(&KARAKAS).is_err(), "a land");
        assert!(at_card(&GRIZZLY_BEARS).is_err(), "not historic");
        let s = resolve_top(&at_card(&ISAMARU_HOUND_OF_KONDA).unwrap());
        let library = &s.player(P1).library;
        assert_eq!(library.len(), cards + 1);
        let found = find_in_library(&s, P1, &ISAMARU_HOUND_OF_KONDA).unwrap();
        assert_eq!(library.iter().position(|id| *id == found), Some(at));
    }
}

/// Nimble Hobbit attacks: a Food sacrificed or {2}{W} paid, then a target is
/// chosen and tapped; neither, and nothing happens.
#[test]
fn nimble_hobbit_taps_a_creature_for_a_food_or_mana() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NIMBLE_HOBBIT, PLAINS, PLAINS, PLAINS])
        .permanent(P0, food())
        .permanent(P0, food())
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (hobbit, giant) = (bf(&s, P0, &NIMBLE_HOBBIT), bf(&s, P1, &HILL_GIANT));
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = attack(&s, P0, &[hobbit], P1);
    assert!(!asks_for_targets(&s));
    let s = resolve_top(&s);
    let ate = option(&s, P0, 0);
    let food = named(&ate, P0, "Food Token")[0];
    let ate = choose(&ate, P0, vec![food]);
    assert_eq!(foods(&ate, P0), 1);
    let paid = pay(&option(&s, P0, 1), P0, Some(Payment::tap(&lands)));
    assert_eq!(foods(&paid, P0), 2);
    for s in [ate, paid] {
        assert!(asks_for_targets(&s));
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
        assert!(s.object(giant).unwrap().tapped);
    }
    let neither = option(&s, P0, 2);
    assert!(neither.pending.is_none() && neither.stack.is_empty());
}

/// Now for Wrath, Now for Ruin!: a +1/+1 counter and vigilance for each of
/// your creatures, and the Ring tempts you.
#[test]
fn now_for_wrath_now_for_ruin_readies_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[NOW_FOR_WRATH_NOW_FOR_RUIN])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let s = play(&s, P0, &NOW_FOR_WRATH_NOW_FOR_RUIN, vec![]);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!((tempted(&s), bearer(&s)), (1, Some(bears)));
    assert_eq!((pt(&s, bears), pt(&s, lions)), ((3, 3), (3, 2)));
    for id in [bears, lions] {
        assert!(s.has_keyword(id, Keyword::Vigilance));
    }
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, giant), (3, 3));
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
}

/// Protector of Gondor brings a 1/1 Human Soldier.
#[test]
fn protector_of_gondor_brings_a_soldier() {
    let s = Scenario::new()
        .hand(P0, &[PROTECTOR_OF_GONDOR])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &PROTECTOR_OF_GONDOR, vec![]));
    let soldiers = named(&s, P0, "Human Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
}

/// Reprieve: the spell goes back to its owner's hand, even one that can't be
/// countered, and you draw a card.
#[test]
fn reprieve_returns_a_spell_and_draws() {
    let sure = CardDefinition::sorcery(OracleId::new("test-sure"), "Test Sure", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .card_in_hand(P0, sure)
        .hand(P0, &[REPRIEVE])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_named(&s, "Test Sure", vec![]);
    let spell = s.stack[0].source_object();
    let s = play(&s, P0, &REPRIEVE, vec![obj(spell)]);
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand_named(P0, "Test Sure").is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rosie Cotton of South Lane: her Food puts a counter on another creature
/// you control, not on her.
#[test]
fn rosie_cotton_of_south_lane_shares_her_food() {
    let s = Scenario::new()
        .hand(P0, &[ROSIE_COTTON_OF_SOUTH_LANE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &ROSIE_COTTON_OF_SOUTH_LANE, vec![]));
    assert_eq!(foods(&s, P0), 1);
    let target = |c: &OracleId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, c))],
    };
    let rosie = target(&ROSIE_COTTON_OF_SOUTH_LANE);
    assert!(apply(&s, rosie, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, target(&GRIZZLY_BEARS)));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
}

/// Rosie Cotton triggers once for each token created, a creature token may
/// be the target, and an opponent's tokens don't count.
#[test]
fn rosie_cotton_of_south_lane_triggers_for_each_token() {
    let s = Scenario::new()
        .hand(P0, &[BILL_THE_PONY, PROTECTOR_OF_GONDOR])
        .battlefield(P0, &[ROSIE_COTTON_OF_SOUTH_LANE])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = resolve_top(&play(&s, P0, &BILL_THE_PONY, vec![]));
    let bill = bf(&s, P0, &BILL_THE_PONY);
    let s = choose_targets(&s, P0, vec![obj(bill)]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(bill)]));
    assert_eq!(pt(&s, bill), (3, 6));
    let s = resolve_top(&play(&s, P0, &PROTECTOR_OF_GONDOR, vec![]));
    let soldier = named(&s, P0, "Human Soldier Token")[0];
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(soldier)]));
    assert_eq!(pt(&s, soldier), (2, 2));

    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[PROTECTOR_OF_GONDOR])
        .battlefield(P0, &[ROSIE_COTTON_OF_SOUTH_LANE, GRIZZLY_BEARS])
        .mana(P1, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P1, &PROTECTOR_OF_GONDOR, vec![]));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Samwise the Stouthearted returns a permanent card that went to your
/// graveyard from the battlefield this turn, not one from before; then the
/// Ring tempts you.
#[test]
fn samwise_the_stouthearted_saves_what_was_lost_this_turn() {
    let s = Scenario::new()
        .card_in_hand(P0, smite())
        .hand(P0, &[SAMWISE_THE_STOUTHEARTED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard_this_turn(P0, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_named(&s, "Test Smite", vec![obj(bears)]));
    let s = play(&s, P0, &SAMWISE_THE_STOUTHEARTED, vec![]);
    let target = |c: &OracleId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(s.find_in_graveyard(P0, c).unwrap())],
    };
    assert!(apply(&s, target(&SAVANNAH_LIONS), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, target(&HILL_GIANT), &ApplyFlags::NONE).is_err());
    let saved = resolve_top(&act(&s, target(&GRIZZLY_BEARS)));
    assert!(saved.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(tempted(&saved), 1);
    // "Up to one": with none the Ring still tempts you.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(tempted(&none), 1);
    assert_eq!(
        bearer(&none),
        Some(bf(&none, P0, &SAMWISE_THE_STOUTHEARTED))
    );
}

/// Second Breakfast: up to two creatures get +2/+1, and a Food; with no
/// target there's still a Food, with one that became illegal there's none.
#[test]
fn second_breakfast_feeds_up_to_two() {
    let s = Scenario::new()
        .hand(P0, &[SECOND_BREAKFAST, UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let both = play(&s, P0, &SECOND_BREAKFAST, vec![obj(bears), obj(lions)]);
    assert_eq!((pt(&both, bears), pt(&both, lions)), ((4, 3), (4, 2)));
    assert_eq!(foods(&both, P0), 1);
    let none = play(&s, P0, &SECOND_BREAKFAST, vec![]);
    assert_eq!(foods(&none, P0), 1);
    let one = cast(
        &s,
        P0,
        &SECOND_BREAKFAST,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let gone = resolve_stack(&cast(
        &one,
        P0,
        &UNSUMMON,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(foods(&gone, P0), 0);
}

/// Shire Shirriff: a token sacrificed, then an opponent's creature chosen and
/// exiled until the Shirriff leaves; declined, nothing.
#[test]
fn shire_shirriff_arrests_a_creature_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[SHIRE_SHIRRIFF])
        .card_in_hand(P0, smite())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, food())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &SHIRE_SHIRRIFF, vec![]);
    assert!(!asks_for_targets(&s));
    let s = resolve_top(&s);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert_eq!(foods(&declined, P0), 1);
    let food = named(&s, P0, "Food Token")[0];
    let bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P0, &GRIZZLY_BEARS)],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err(), "no token");
    let s = choose(&s, P0, vec![food]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let shirriff = bf(&s, P0, &SHIRE_SHIRRIFF);
    let s = resolve_top(&cast_named(&s, "Test Smite", vec![obj(shirriff)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Shire Shirriff gone before its abilities resolve: the token may still be
/// sacrificed, but the creature isn't exiled.
#[test]
fn shire_shirriff_gone_first_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SHIRE_SHIRRIFF, UNSUMMON])
        .permanent(P0, food())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = play(&s, P0, &SHIRE_SHIRRIFF, vec![]);
    let shirriff = bf(&s, P0, &SHIRE_SHIRRIFF);
    let s = play(&s, P0, &UNSUMMON, vec![obj(shirriff)]);
    let s = resolve_top(&s);
    let food = named(&s, P0, "Food Token")[0];
    let s = choose(&s, P0, vec![food]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(foods(&s, P0), 0);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Slip On the Ring: a creature you own, even one an opponent controls,
/// comes back as a new object under your control, and the Ring tempts you.
#[test]
fn slip_on_the_ring_brings_your_creature_back() {
    let s = Scenario::new()
        .hand(P0, &[SLIP_ON_THE_RING, HARMLESS_OFFERING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    let slip = |id| {
        try_cast(
            &s,
            P0,
            &SLIP_ON_THE_RING,
            vec![obj(id)],
            Payment::from_pool(),
        )
    };
    assert!(slip(bf(&s, P1, &HILL_GIANT)).is_err(), "you own");
    let s = resolve_top(&slip(bears).unwrap());
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears);
    assert_eq!((tempted(&s), bearer(&s)), (1, Some(back)));
}

/// Slip On the Ring on a token: it's gone for good, and the Ring still
/// tempts you.
#[test]
fn slip_on_the_ring_loses_a_token() {
    let mut token = vanilla("Test Token", &["Elf"], 1, 1);
    token.is_token = true;
    let s = Scenario::new()
        .hand(P0, &[SLIP_ON_THE_RING])
        .permanent(P0, token)
        .mana(P0, ManaType::White, 2)
        .build();
    let elf = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    let s = play(&s, P0, &SLIP_ON_THE_RING, vec![obj(elf)]);
    assert!(s.find_on_battlefield_named(P0, "Test Token").is_none());
    assert_eq!((tempted(&s), bearer(&s)), (1, None));
}

/// Soldier of the Grey Host, flashed in on an opponent's turn, gives a
/// creature +2/+0.
#[test]
fn soldier_of_the_grey_host_flashes_in_to_help() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SOLDIER_OF_THE_GREY_HOST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SOLDIER_OF_THE_GREY_HOST, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 2));
    let soldier = bf(&s, P0, &SOLDIER_OF_THE_GREY_HOST);
    assert!(s.has_keyword(soldier, Keyword::Flying));
}

/// Stalwarts of Osgiliath: the Ring tempts you as they enter, and your second
/// card drawn each turn, not the first or third, gives them a counter.
#[test]
fn stalwarts_of_osgiliath_grow_on_the_second_draw() {
    let draw = || free_spell("Test Draw", vec![], Effect::draw(1));
    let s = Scenario::new()
        .hand(P0, &[STALWARTS_OF_OSGILIATH])
        .card_in_hand(P0, draw())
        .card_in_hand(P0, draw())
        .card_in_hand(P0, draw())
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 5)
        .build();
    let mut s = resolve_top(&play(&s, P0, &STALWARTS_OF_OSGILIATH, vec![]));
    let stalwarts = bf(&s, P0, &STALWARTS_OF_OSGILIATH);
    assert_eq!((tempted(&s), bearer(&s)), (1, Some(stalwarts)));
    for size in [(4, 3), (5, 4), (5, 4)] {
        s = resolve_stack(&cast_named(&s, "Test Draw", vec![]));
        assert_eq!(pt(&s, stalwarts), size);
    }
}

/// Tale of Tinúviel I: indestructible for as long as you control the Saga.
#[test]
fn tale_of_tinuviel_protects_while_it_lasts() {
    let s = Scenario::new()
        .hand(P0, &[TALE_OF_TINUVIEL])
        .card_in_hand(P0, smite())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &TALE_OF_TINUVIEL, vec![]);
    let giant = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &HILL_GIANT))],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let later = advance_until(&s, |s| s.turn.number == 2);
    assert!(later.has_keyword(bears, Keyword::Indestructible));
    let saga = bf(&s, P0, &TALE_OF_TINUVIEL);
    let s = resolve_top(&cast_named(&s, "Test Smite", vec![obj(saga)]));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
}

/// Tale of Tinúviel II returns a creature card; III gives up to two of your
/// creatures lifelink until end of turn.
#[test]
fn tale_of_tinuviel_returns_a_creature_then_gives_lifelink() {
    let chapter = |lore| {
        let s = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[TALE_OF_TINUVIEL, GRIZZLY_BEARS, SAVANNAH_LIONS])
            .counters(P0, &TALE_OF_TINUVIEL, CounterKind::lore(), lore)
            .graveyard(P0, &[HILL_GIANT, SHOCK])
            .build();
        advance_until(&s, asks_for_targets)
    };
    let s = chapter(0);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());

    let s = chapter(1);
    let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears), obj(lions)]));
    for id in [bears, lions] {
        assert!(s.has_keyword(id, Keyword::Lifelink));
    }
    assert!(s.find_in_graveyard(P0, &TALE_OF_TINUVIEL).is_some());
}

/// Took Reaper dies: the Ring tempts you, creature or no creature.
#[test]
fn took_reaper_dies_and_the_ring_tempts() {
    let s = Scenario::new()
        .card_in_hand(P0, smite())
        .battlefield(P0, &[TOOK_REAPER])
        .build();
    let reaper = bf(&s, P0, &TOOK_REAPER);
    let s = resolve_stack(&cast_named(&s, "Test Smite", vec![obj(reaper)]));
    assert_eq!((tempted(&s), bearer(&s)), (1, None));
}

/// War of the Last Alliance I and II find a legendary creature card.
#[test]
fn war_of_the_last_alliance_finds_a_legend() {
    let s = Scenario::new()
        .hand(P0, &[WAR_OF_THE_LAST_ALLIANCE])
        .library(P0, &[GRIZZLY_BEARS, KARAKAS, ISAMARU_HOUND_OF_KONDA])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &WAR_OF_THE_LAST_ALLIANCE, vec![]));
    let find = |c: &OracleId| GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, c).unwrap()],
    };
    assert!(apply(&s, find(&GRIZZLY_BEARS), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, find(&KARAKAS), &ApplyFlags::NONE).is_err());
    let s = act(&s, find(&ISAMARU_HOUND_OF_KONDA));
    assert!(s.find_in_hand(P0, &ISAMARU_HOUND_OF_KONDA).is_some());

    // Chapter II the same.
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[WAR_OF_THE_LAST_ALLIANCE])
        .library(P0, &[ISAMARU_HOUND_OF_KONDA, FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    let isamaru = find_in_library(&s, P0, &ISAMARU_HOUND_OF_KONDA).unwrap();
    let s = choose(&s, P0, vec![isamaru]);
    assert!(s.find_in_hand(P0, &ISAMARU_HOUND_OF_KONDA).is_some());
}

/// War of the Last Alliance III: double strike for your creatures, and the
/// Ring tempts you.
#[test]
fn war_of_the_last_alliance_ends_with_double_strike() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[WAR_OF_THE_LAST_ALLIANCE, GRIZZLY_BEARS])
        .counters(P0, &WAR_OF_THE_LAST_ALLIANCE, CounterKind::lore(), 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::DoubleStrike));
    assert_eq!((tempted(&s), bearer(&s)), (1, Some(bears)));
    assert!(s.find_in_graveyard(P0, &WAR_OF_THE_LAST_ALLIANCE).is_some());
}

/// Westfold Rider: sacrificed to destroy an artifact or enchantment, only as
/// a sorcery.
#[test]
fn westfold_rider_destroys_an_artifact_at_sorcery_speed() {
    let base = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[WESTFOLD_RIDER])
            .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
            .build()
    };
    let used = |s: &GameState, c: &OracleId| {
        let target = vec![obj(bf(s, P1, c))];
        use_ability(s, P0, &WESTFOLD_RIDER, "Sacrifice this creature", target)
    };
    let s = base(Step::PrecombatMain);
    assert!(used(&s, &GRIZZLY_BEARS).is_err());
    assert!(used(&base(Step::Upkeep), &ORNITHOPTER).is_err());
    let s = resolve_top(&used(&s, &ORNITHOPTER).unwrap());
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &WESTFOLD_RIDER).is_some());
}

/// You Cannot Pass!: a creature that blocked or was blocked by a legendary
/// creature this turn, during that combat or later; no other.
#[test]
fn you_cannot_pass_destroys_what_a_legend_faced() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[YOU_CANNOT_PASS])
        .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS, PLAINS])
        .battlefield(P1, &[GIANT_SPIDER, HILL_GIANT])
        .build();
    let (isamaru, lions, plains) = (
        bf(&s, P0, &ISAMARU_HOUND_OF_KONDA),
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &PLAINS),
    );
    let (spider, giant) = (bf(&s, P1, &GIANT_SPIDER), bf(&s, P1, &HILL_GIANT));
    let pass = |s: &GameState, id| {
        try_cast(
            s,
            P0,
            &YOU_CANNOT_PASS,
            vec![obj(id)],
            Payment::tap(&[plains]),
        )
    };
    let s = attack(&s, P0, &[isamaru, lions], P1);
    assert!(pass(&s, spider).is_err(), "not yet");
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(spider, isamaru), (giant, lions)]).unwrap();
    assert!(pass(&s, giant).is_err(), "its attacker isn't legendary");
    assert!(pass(&s, spider).is_ok());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&pass(&s, spider).unwrap());
    assert!(s.find_in_graveyard(P1, &GIANT_SPIDER).is_some());
}

/// You Cannot Pass!: what counts is that the creature was legendary as it
/// was blocked: a Ring-bearer that no longer is one still counts, and one
/// that became legendary since doesn't.
#[test]
fn you_cannot_pass_looks_at_the_legend_as_it_was() {
    let s = Scenario::new()
        .hand(P0, &[YOU_CANNOT_PASS])
        .card_in_hand(P0, tempt())
        .card_in_hand(P0, tempt())
        .battlefield(P0, &[GIANT_SPIDER, GRIZZLY_BEARS, PLAINS])
        .permanent(P1, vanilla("Test Wall", &["Wall"], 0, 5))
        .permanent(P1, vanilla("Test Hedge", &["Wall"], 0, 5))
        .build();
    let (spider, bears) = (bf(&s, P0, &GIANT_SPIDER), bf(&s, P0, &GRIZZLY_BEARS));
    let plains = bf(&s, P0, &PLAINS);
    let on_theirs = |name| s.find_on_battlefield_named(P1, name).unwrap();
    let (wall, hedge) = (on_theirs("Test Wall"), on_theirs("Test Hedge"));
    let tempted_with = |s: &GameState, who| {
        choose(
            &resolve_top(&cast_named(s, "Test Tempt", vec![])),
            P0,
            vec![who],
        )
    };
    let s = tempted_with(&s, spider);
    let s = attack(&to_declare_attackers(&s), P0, &[spider, bears], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(wall, spider), (hedge, bears)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = tempted_with(&s, bears);
    let pass = |id| {
        try_cast(
            &s,
            P0,
            &YOU_CANNOT_PASS,
            vec![obj(id)],
            Payment::tap(&[plains]),
        )
    };
    assert!(pass(hedge).is_err(), "the Bears are legendary only since");
    assert!(pass(wall).is_ok(), "the Spider was legendary then");
}

/// Gandalf the White: a "one or more" ability that a legendary creature and
/// another dying together cause triggers twice, whichever of them is first.
#[test]
fn gandalf_the_white_doubles_a_one_or_more_trigger() {
    let mourner = CardDefinition::enchantment(OracleId::new("test-mourner"), "Test Mourner", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ));
    let sweep = || {
        free_spell(
            "Test Sweep",
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().max_power(2))),
        )
    };
    for (cards, gained) in [
        ([ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS], 2),
        ([GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA], 2),
        ([GRIZZLY_BEARS, SAVANNAH_LIONS], 1),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GANDALF_THE_WHITE])
            .permanent(P0, mourner.clone())
            .battlefield(P1, &cards)
            .card_in_hand(P0, sweep())
            .build();
        let s = resolve_stack(&cast_named(&s, "Test Sweep", vec![]));
        assert_eq!(s.player(P0).life, 20 + gained, "{cards:?}");
    }
}
