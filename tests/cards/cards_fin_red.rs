//! Final Fantasy (FIN) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Barret Wallace: "it deals damage equal to the number of equipped
/// creatures you control to defending player". Only the equipped creature
/// counts, not the plain one.
#[test]
fn barret_wallace_counts_equipped_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARRET_WALLACE, GRIZZLY_BEARS])
        .attached(P0, &CORAL_SWORD, P0, &BARRET_WALLACE)
        .build();
    let barret = s.find_on_battlefield(P0, &BARRET_WALLACE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[barret], P1));
    assert_eq!(s.player(P1).life, 19);
}

/// Barret Wallace with two equipped creatures deals 2.
#[test]
fn barret_wallace_counts_each_equipped_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARRET_WALLACE, GRIZZLY_BEARS])
        .attached(P0, &CORAL_SWORD, P0, &BARRET_WALLACE)
        .attached(P0, &CORAL_SWORD, P0, &GRIZZLY_BEARS)
        .build();
    let barret = s.find_on_battlefield(P0, &BARRET_WALLACE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[barret], P1));
    assert_eq!(s.player(P1).life, 18);
}

/// Blazing Bomb: a +1/+1 counter for a noncreature spell with four or more
/// mana spent, none for a cheaper one.
#[test]
fn blazing_bomb_grows_on_a_four_mana_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BLAZING_BOMB,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JUDGMENT_BOLT, LIGHTNING_BOLT])
        .build();
    let bomb = s.find_on_battlefield(P0, &BLAZING_BOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    // One mana: no trigger.
    let cheap = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(cheap.stack.len(), 1, "no trigger for one mana");
    // Four mana: the trigger goes on the stack and resolves.
    let s = cast(
        &s,
        P0,
        &JUDGMENT_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&mountains[..4]),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.power(bomb), Some(2));
}

/// Blazing Bomb's Blow Up: tap and sacrifice, damage equal to its power,
/// only as a sorcery.
#[test]
fn blazing_bomb_blow_up_deals_damage_equal_to_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAZING_BOMB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &BLAZING_BOMB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &BLAZING_BOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let blow_up = ability_index(&s, bomb, "Blow Up");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bomb,
            blow_up,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BLAZING_BOMB).is_some());
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
}

#[test]
fn blazing_bomb_blow_up_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BLAZING_BOMB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bomb = s.find_on_battlefield(P0, &BLAZING_BOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let blow_up = ability_index(&s, bomb, "Blow Up");
    assert!(
        activate(
            &s,
            P0,
            bomb,
            blow_up,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
}

/// The permanents `player` controls with this name (tokens included).
fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Answers a pending library search with the first candidate.
fn take_first_candidate(s: &GameState, player: PlayerId) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => choose(s, player, vec![candidates[0]]),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Call the Mountain Chocobo: fetches a Mountain (not another land) and
/// makes a Bird; Flashback {5}{R} from the graveyard.
#[test]
fn call_the_mountain_chocobo_searches_and_makes_a_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[CALL_THE_MOUNTAIN_CHOCOBO])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_THE_MOUNTAIN_CHOCOBO,
        vec![],
        Payment::tap(&mountains),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 1, "only the Mountain qualifies"),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = take_first_candidate(&s, P0);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
    assert_eq!(permanents_named(&s, P0, "Bird Token").len(), 1);
}

#[test]
fn call_the_mountain_chocobo_has_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .graveyard(P0, &[CALL_THE_MOUNTAIN_CHOCOBO])
        .library(P0, &[MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_graveyard(P0, &CALL_THE_MOUNTAIN_CHOCOBO).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::tap(&mountains)
            },
        )
        .unwrap(),
    );
    let s = take_first_candidate(&s, P0);
    assert_eq!(permanents_named(&s, P0, "Bird Token").len(), 1);
    assert_eq!(exiled(&s, &CALL_THE_MOUNTAIN_CHOCOBO), s.exile[0]);
}

/// Choco-Comet: X damage to any target and a Bird.
#[test]
fn choco_comet_deals_x_damage_and_makes_a_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[CHOCO_COMET])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CHOCO_COMET,
        vec![Target::Player(P1)],
        3,
        Payment::tap(&mountains),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(permanents_named(&s, P0, "Bird Token").len(), 1);
}

/// Coral Sword: flash; as it enters it attaches to a creature you control
/// that gains first strike until end of turn; equipped creature gets +1/+0.
#[test]
fn coral_sword_attaches_and_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[CORAL_SWORD])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORAL_SWORD,
        vec![],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let sword = s.find_on_battlefield(P0, &CORAL_SWORD).unwrap();
    assert_eq!(s.object(sword).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    // The first strike lasts until end of turn only.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(s.power(bears), Some(3), "still equipped");
}

/// Freya Crescent: flying only during your turn.
#[test]
fn freya_crescent_flies_only_on_your_turn() {
    let mine = Scenario::new().battlefield(P0, &[FREYA_CRESCENT]).build();
    let freya = mine.find_on_battlefield(P0, &FREYA_CRESCENT).unwrap();
    assert!(mine.has_keyword(freya, Keyword::Flying));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FREYA_CRESCENT])
        .build();
    let freya = theirs.find_on_battlefield(P0, &FREYA_CRESCENT).unwrap();
    assert!(!theirs.has_keyword(freya, Keyword::Flying));
}

/// Freya Crescent's {R}: only for Equipment spells and equip abilities.
#[test]
fn freya_crescent_mana_pays_for_equipment_only() {
    let s = Scenario::new()
        .battlefield(P0, &[FREYA_CRESCENT])
        .hand(P0, &[CORAL_SWORD, GRIZZLY_BEARS])
        .build();
    let freya = s.find_on_battlefield(P0, &FREYA_CRESCENT).unwrap();
    let s = activate(&s, P0, freya, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not a creature spell"
    );
    let s = resolve_top(&cast(&s, P0, &CORAL_SWORD, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &CORAL_SWORD).is_some());
}

/// Haste Magic: +3/+1 and haste until end of turn, and the top card is
/// exiled and playable.
#[test]
fn haste_magic_pumps_and_exiles_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[HASTE_MAGIC])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HASTE_MAGIC,
        vec![Target::Object(bears)],
        Payment::tap(&mountains),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Haste));
    exiled(&s, &SERRA_ANGEL);
}

/// Hill Gigas: trample, haste, Mountaincycling {2}.
#[test]
fn hill_gigas_mountaincycles() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HILL_GIGAS])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let gigas = s.find_in_hand(P0, &HILL_GIGAS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, gigas, "cycling");
    let s = activate(&s, P0, gigas, index, vec![], Payment::tap(&mountains)).unwrap();
    let s = resolve_top(&s);
    let s = take_first_candidate(&s, P0);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIGAS).is_some());
}

/// Item Shopkeep: "Whenever you attack, target attacking equipped creature
/// gains menace": the equipped attacker only.
#[test]
fn item_shopkeep_gives_menace_to_an_equipped_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ITEM_SHOPKEEP, GRIZZLY_BEARS])
        .attached(P0, &CORAL_SWORD, P0, &GRIZZLY_BEARS)
        .build();
    let shopkeep = s.find_on_battlefield(P0, &ITEM_SHOPKEEP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[shopkeep, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(!s.has_keyword(shopkeep, Keyword::Menace));
}

#[test]
fn item_shopkeep_cannot_target_an_unequipped_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ITEM_SHOPKEEP, GRIZZLY_BEARS])
        .attached(P0, &CORAL_SWORD, P0, &GRIZZLY_BEARS)
        .build();
    let shopkeep = s.find_on_battlefield(P0, &ITEM_SHOPKEEP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[shopkeep, bears], P1);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(shopkeep)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

/// Judgment Bolt: 5 to the creature and X to its controller, X = Equipment
/// its caster controls (two here, the opponent's own Equipment not counted).
#[test]
fn judgment_bolt_hits_the_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CORAL_SWORD, P0, &GRIZZLY_BEARS)
        .attached(P0, &CORAL_SWORD, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P1, &CORAL_SWORD, P1, &SERRA_ANGEL)
        .hand(P0, &[JUDGMENT_BOLT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUDGMENT_BOLT,
        vec![Target::Object(angel)],
        Payment::tap(&mountains),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Laughing Mad: discard as an additional cost, draw two; Flashback {3}{R}
/// also needs the discard.
#[test]
fn laughing_mad_discards_to_draw_two_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[LAUGHING_MAD, GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[MOUNTAIN; 6])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAUGHING_MAD,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bears)],
            ..Payment::tap(&mountains[..3])
        },
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "Serra Angel and two drawn");
    let card = s.find_in_graveyard(P0, &LAUGHING_MAD).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                additional: vec![AdditionalCost::Discard(angel)],
                ..Payment::tap(&mountains[3..])
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
    exiled(&s, &LAUGHING_MAD);
}

/// Light of Judgment: 6 damage, then destroys up to one Equipment attached
/// to that creature (chosen as it resolves, not targeted; an Equipment
/// attached to something else isn't a candidate).
#[test]
fn light_of_judgment_destroys_an_attached_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .attached(P1, &CORAL_SWORD, P1, &SERRA_ANGEL)
        .attached(P1, &SHREDDERS_ARMOR, P1, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHT_OF_JUDGMENT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let sword = s.find_on_battlefield(P1, &CORAL_SWORD).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHT_OF_JUDGMENT,
        vec![Target::Object(angel)],
        Payment::tap(&mountains),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![sword]),
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![sword]);
    assert!(s.find_in_graveyard(P1, &CORAL_SWORD).is_some());
    assert!(s.find_on_battlefield(P1, &SHREDDERS_ARMOR).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Clive, Ifrit's Dominant: "you may discard your hand, then draw cards
/// equal to your devotion to red" (Clive's {R}{R} plus Heartfire
/// Immolator's {R}).
#[test]
fn clive_discards_hand_and_draws_for_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P0, &[HEARTFIRE_IMMOLATOR])
        .hand(
            P0,
            &[CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO, OPT, OPT],
        )
        .library(P0, &[MOUNTAIN; 6])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "both Opts discarded");
    assert_eq!(s.player(P0).hand.len(), 3, "devotion to red is 3");
}

#[test]
fn clive_may_keep_his_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO, OPT])
        .library(P0, &[MOUNTAIN; 6])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Clive transforms into Ifrit (a Saga creature) for {4}{R}{R}, {T} at
/// sorcery speed; chapter I: Ifrit fights up to one other target creature.
#[test]
fn clive_transforms_into_ifrit_which_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P0, &[CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let clive = s
        .find_on_battlefield(P0, &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, clive, "Exile Clive");
    let s = resolve_top(&activate(&s, P0, clive, index, vec![], Payment::tap(&mountains)).unwrap());
    let ifrit = s
        .find_on_battlefield(P0, &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO)
        .unwrap();
    assert_eq!(face_name(&s, ifrit), "Ifrit, Warden of Inferno");
    assert_eq!((s.power(ifrit), s.toughness(ifrit)), (Some(9), Some(9)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(ifrit).unwrap().damage, 2);
}

/// Ifrit, chapter II: add {R}{R}{R}{R}; with fewer than three lore
/// counters it stays.
#[test]
fn ifrit_chapter_two_adds_mana_and_stays() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO])
        .library(P0, &[MOUNTAIN; 4])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    let ifrit = s
        .find_on_battlefield(P0, &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO)
        .unwrap();
    assert_eq!(face_name(&s, ifrit), "Ifrit, Warden of Inferno");
}

/// Ifrit, chapter III: add {R}{R}{R}{R}, then exile it and return it front
/// face up (as Clive).
#[test]
fn ifrit_chapter_three_returns_as_clive() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO])
        .counters(
            P0,
            &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO,
            CounterKind::lore(),
            1,
        )
        .library(P0, &[MOUNTAIN; 4])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    let clive = s
        .find_on_battlefield(P0, &CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO)
        .unwrap();
    assert_eq!(face_name(&s, clive), "Clive, Ifrit's Dominant");
}

/// Gilgamesh: looks at the top six, puts any number of Equipment onto the
/// battlefield (the seventh card isn't looked at), then may attach one of
/// them to a Samurai (Gilgamesh himself).
#[test]
fn gilgamesh_puts_equipment_onto_the_battlefield_and_attaches() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[GILGAMESH_MASTER_AT_ARMS])
        .library(
            P0,
            &[
                BARK_OF_DORAN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                BRAWLERS_PLATE,
                BARK_OF_DORAN,
            ],
        )
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILGAMESH_MASTER_AT_ARMS,
        vec![],
        Payment::tap(&mountains),
    ));
    let gilgamesh = s
        .find_on_battlefield(P0, &GILGAMESH_MASTER_AT_ARMS)
        .unwrap();
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "the seventh card isn't looked at");
    let s = choose(&s, P0, candidates.clone());
    let s = resolve_top(&s);
    // Choose the Equipment to attach, then the Samurai.
    let sword = s.find_on_battlefield(P0, &BARK_OF_DORAN).unwrap();
    let s = choose(&s, P0, vec![sword]);
    let s = choose(&s, P0, vec![gilgamesh]);
    assert_eq!(s.object(sword).unwrap().attached_to, Some(gilgamesh));
    let armor = s.find_on_battlefield(P0, &BRAWLERS_PLATE).unwrap();
    assert_eq!(s.object(armor).unwrap().attached_to, None);
}

/// Gilgamesh with no Equipment among the top six: nothing enters, nothing
/// to attach; the six go to the bottom.
#[test]
fn gilgamesh_with_no_equipment_does_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GILGAMESH_MASTER_AT_ARMS])
        .library(P0, &[MOUNTAIN; 7])
        .build();
    let gilgamesh = s
        .find_on_battlefield(P0, &GILGAMESH_MASTER_AT_ARMS)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[gilgamesh], P1));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 7);
}

/// Lightning, Security Sergeant: on combat damage to a player, exile the
/// top card; it's playable while Lightning is controlled.
#[test]
fn lightning_exiles_the_top_card_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_SECURITY_SERGEANT])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .build();
    let lightning = s
        .find_on_battlefield(P0, &LIGHTNING_SECURITY_SERGEANT)
        .unwrap();
    let s = hit_unblocked(&s, lightning);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    exiled(&s, &SERRA_ANGEL);
}

/// Nibelheim Aflame: the chosen creature deals damage equal to its power
/// to each other creature (its own controller's too, not itself).
#[test]
fn nibelheim_aflame_damages_each_other_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[NIBELHEIM_AFLAME, OPT])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIBELHEIM_AFLAME,
        vec![Target::Object(angel)],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1, "not cast from a graveyard");
}

/// Cast from the graveyard with flashback, Nibelheim Aflame also has its
/// caster discard their hand and draw four cards.
#[test]
fn nibelheim_aflame_from_a_graveyard_discards_and_draws_four() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 7])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[NIBELHEIM_AFLAME])
        .hand(P0, &[OPT, OPT])
        .library(P0, &[MOUNTAIN; 6])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_graveyard(P0, &NIBELHEIM_AFLAME).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::tap(&mountains)
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "the two Opts (Aflame is exiled)"
    );
    exiled(&s, &NIBELHEIM_AFLAME);
}

/// Opera Love Song, first mode: exile the top two cards, playable.
#[test]
fn opera_love_song_exiles_the_top_two_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[OPERA_LOVE_SONG])
        .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OPERA_LOVE_SONG,
        vec![],
        Payment::tap(&mountains),
        Some(0),
    ));
    exiled(&s, &SERRA_ANGEL);
    exiled(&s, &GRIZZLY_BEARS);
}

/// Opera Love Song, second mode: one or two target creatures get +2/+0.
#[test]
fn opera_love_song_pumps_one_or_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[OPERA_LOVE_SONG])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &OPERA_LOVE_SONG,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::tap(&mountains),
        Some(1),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(angel), Some(6));
    assert_eq!(s.toughness(angel), Some(4));
}

/// Prompto Argentum: a Treasure for a noncreature spell with four or more
/// mana spent, none for a cheaper one.
#[test]
fn prompto_makes_a_treasure_for_a_four_mana_spell() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PROMPTO_ARGENTUM, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JUDGMENT_BOLT, LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let cheap = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(cheap.stack.len(), 1);
    let s = cast(
        &s,
        P0,
        &JUDGMENT_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&mountains),
    );
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
}

/// Mysidian Elder: a 0/1 Wizard token that pings each opponent whenever
/// its controller casts a noncreature spell (not a creature spell).
#[test]
fn mysidian_elder_makes_a_wizard_that_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[MYSIDIAN_ELDER, LIGHTNING_BOLT])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSIDIAN_ELDER,
        vec![],
        Payment::tap(&mountains[..3]),
    ));
    let s = resolve_top(&s);
    let wizards = permanents_named(&s, P0, "Wizard Token");
    assert_eq!(wizards.len(), 1);
    assert_eq!(
        (s.power(wizards[0]), s.toughness(wizards[0])),
        (Some(0), Some(1))
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[3..]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19, "the Wizard's ping");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Queen Brahne: prowess, and a Wizard token whenever she attacks.
#[test]
fn queen_brahne_makes_a_wizard_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUEEN_BRAHNE])
        .build();
    let brahne = s.find_on_battlefield(P0, &QUEEN_BRAHNE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[brahne], P1));
    assert_eq!(permanents_named(&s, P0, "Wizard Token").len(), 1);
}

#[test]
fn queen_brahne_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_BRAHNE, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let brahne = s.find_on_battlefield(P0, &QUEEN_BRAHNE).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(brahne), s.toughness(brahne)), (Some(3), Some(2)));
}

/// Random Encounter: the four milled cards that are creatures enter with
/// haste and go back to their owner's hand at the next end step.
#[test]
fn random_encounter_puts_milled_creatures_onto_the_battlefield_then_returns_them() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[RANDOM_ENCOUNTER])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT, MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RANDOM_ENCOUNTER,
        vec![],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.player(P0).library.len(), 0);
    let creatures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_creature())
        .map(|o| o.id)
        .collect();
    assert_eq!(creatures.len(), 2, "the two creature cards milled");
    for c in &creatures {
        assert!(s.has_keyword(*c, Keyword::Haste));
    }
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "the spell and two noncreature cards"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_some() || s.find_in_hand(P0, &SERRA_ANGEL).is_some()
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Raubahn: Ward—Pay life equal to Raubahn's power. The opponent's Lightning
/// Bolt is countered unless they pay 2 life.
#[test]
fn raubahn_ward_costs_life_equal_to_his_power() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[RAUBAHN_BULL_OF_ALA_MHIGO])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[LIGHTNING_BOLT])
            .build()
    };
    let s = build();
    let raubahn = s
        .find_on_battlefield(P0, &RAUBAHN_BULL_OF_ALA_MHIGO)
        .unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let cast_bolt = |s: &GameState| {
        cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(raubahn)],
            Payment::tap(&[mountain]),
        )
    };
    // Pays: the Bolt resolves and Raubahn dies, the payer lost 2 life.
    let paid = resolve_top(&cast_bolt(&s));
    let paid = pay(&paid, P1, Some(Payment::default()));
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P1).life, 18);
    assert!(
        paid.find_in_graveyard(P0, &RAUBAHN_BULL_OF_ALA_MHIGO)
            .is_some()
    );
    // Declines: countered.
    let declined = resolve_top(&cast_bolt(&s));
    let declined = pay(&declined, P1, None);
    assert_eq!(declined.player(P1).life, 20);
    let declined = resolve_top(&declined);
    assert!(
        declined
            .find_on_battlefield(P0, &RAUBAHN_BULL_OF_ALA_MHIGO)
            .is_some()
    );
}

/// Raubahn attacking: attach up to one target Equipment you control to
/// target attacking creature.
#[test]
fn raubahn_attaches_an_equipment_to_an_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[RAUBAHN_BULL_OF_ALA_MHIGO, GRIZZLY_BEARS, BARK_OF_DORAN],
        )
        .build();
    let raubahn = s
        .find_on_battlefield(P0, &RAUBAHN_BULL_OF_ALA_MHIGO)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bark = s.find_on_battlefield(P0, &BARK_OF_DORAN).unwrap();
    let s = attack(&s, P0, &[raubahn, bears], P1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bark), Target::Object(bears)],
    ));
    assert_eq!(s.object(bark).unwrap().attached_to, Some(bears));
}

/// "Up to one" Equipment: Raubahn's trigger can be put on the stack with
/// no Equipment, and the attacking creature alone as its target.
#[test]
fn raubahn_needs_no_equipment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAUBAHN_BULL_OF_ALA_MHIGO, GRIZZLY_BEARS])
        .build();
    let raubahn = s
        .find_on_battlefield(P0, &RAUBAHN_BULL_OF_ALA_MHIGO)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[raubahn, bears], P1);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(bears)],
    ));
    assert!(s.stack.is_empty());
}

/// Sabotender: reach, and landfall deals 1 damage to each opponent.
#[test]
fn sabotender_pings_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SABOTENDER])
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = resolve_top(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P1).life, 19);
}

/// Sandworm: destroy target land; its controller may fetch a basic land,
/// tapped. Here the opponent does; with "no", they don't.
#[test]
fn sandworm_destroys_a_land_and_its_controller_may_search() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN; 5])
            .battlefield(P1, &[FOREST])
            .hand(P0, &[SANDWORM])
            .library(P1, &[FOREST, PLAINS])
            .build()
    };
    let s = build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(&s, P0, &SANDWORM, vec![], Payment::tap(&mountains));
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    // P1 is asked.
    let s = option(&s, P1, 1);
    let s = take_first_candidate(&s, P1);
    let fetched = s
        .permanents()
        .filter(|o| o.controller == P1 && o.tapped)
        .count();
    assert_eq!(fetched, 1, "a tapped basic land for the land's controller");
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

#[test]
fn sandworm_controller_may_decline_the_search() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SANDWORM])
        .library(P1, &[FOREST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast(&s, P0, &SANDWORM, vec![], Payment::tap(&mountains));
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    let s = option(&s, P1, 0);
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 0);
}

/// Self-Destruct: X = the creature's power, to any other target and to
/// itself; it can't be its own second target.
#[test]
fn self_destruct_deals_its_power_to_another_target_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SERRA_ANGEL])
        .hand(P0, &[SELF_DESTRUCT])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(
        try_cast(
            &s,
            P0,
            &SELF_DESTRUCT,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::tap(&mountains)
        )
        .is_err(),
        "any OTHER target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELF_DESTRUCT,
        vec![Target::Object(angel), Target::Player(P1)],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.player(P1).life, 16);
    assert!(
        s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(),
        "4 damage to itself"
    );
}

/// Suplex, first mode: 3 damage; if the creature would die this turn it's
/// exiled instead.
#[test]
fn suplex_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SUPLEX])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SUPLEX,
        vec![Target::Object(bears)],
        Payment::tap(&mountains),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Suplex, second mode: exile target artifact (and only an artifact).
#[test]
fn suplex_exiles_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BARK_OF_DORAN, GRIZZLY_BEARS])
        .hand(P0, &[SUPLEX])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bark = s.find_on_battlefield(P1, &BARK_OF_DORAN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let refused = apply(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &SUPLEX).unwrap())
            .targets(vec![Target::Object(bears)])
            .payment(Payment::tap(&mountains))
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a creature isn't an artifact");
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SUPLEX,
        vec![Target::Object(bark)],
        Payment::tap(&mountains),
        Some(1),
    ));
    exiled(&s, &BARK_OF_DORAN);
}

/// Zell Dincht: an additional land each turn, +1/+0 per land you control,
/// and at the beginning of your end step a land returns to its owner's hand.
#[test]
fn zell_dincht_grows_with_lands_and_returns_one_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ZELL_DINCHT, MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let zell = s.find_on_battlefield(P0, &ZELL_DINCHT).unwrap();
    assert_eq!(s.power(zell), Some(3));
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = play_land(&s, P0, &MOUNTAIN);
    assert_eq!(s.power(zell), Some(5), "two lands played in one turn");
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(zell), Some(4));
}

/// Seifer Almasy: a creature attacking alone gains double strike; two
/// attackers don't.
#[test]
fn seifer_gives_double_strike_to_a_lone_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEIFER_ALMASY, GRIZZLY_BEARS])
        .build();
    let seifer = s.find_on_battlefield(P0, &SEIFER_ALMASY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let alone = resolve_top(&attack(&s, P0, &[bears], P1));
    assert!(alone.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!alone.has_keyword(seifer, Keyword::DoubleStrike));
    let together = attack(&s, P0, &[bears, seifer], P1);
    assert!(together.stack.is_empty(), "not attacking alone");
}

/// Seifer's Fire Cross: cast an instant or sorcery with mana value 3 or
/// less from the graveyard for free; it's exiled instead of going back to
/// the graveyard. A mana value 4 card isn't a legal target.
#[test]
fn seifer_fire_cross_casts_a_cheap_spell_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SEIFER_ALMASY])
        .graveyard(P0, &[LIGHTNING_BOLT, JUDGMENT_BOLT])
        .build();
    let seifer = s.find_on_battlefield(P0, &SEIFER_ALMASY).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let big = s.find_in_graveyard(P0, &JUDGMENT_BOLT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[seifer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(big)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "mana value 4");
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 3 - 3);
    exiled(&s, &LIGHTNING_BOLT);
}

/// Summon: Brynhildr, chapter I: exile the top card; it may be played
/// during any turn you put a lore counter on the Saga (this turn: yes).
#[test]
fn summon_brynhildr_exiles_a_card_playable_on_lore_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SUMMON_BRYNHILDR])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_BRYNHILDR,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s);
    let land = exiled(&s, &MOUNTAIN);
    let played = apply(
        &s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    );
    assert!(played.is_ok(), "a lore counter was put on it this turn");
}

/// Summon: Brynhildr, chapter II: the next creature spell this turn gains
/// haste; a noncreature spell doesn't use it up.
#[test]
fn summon_brynhildr_chapter_two_gives_the_next_creature_spell_haste() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SUMMON_BRYNHILDR, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HEARTFIRE_IMMOLATOR, LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN; 3])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // A noncreature spell first.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEARTFIRE_IMMOLATOR,
        vec![],
        Payment::tap(&mountains[1..]),
    ));
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &HEARTFIRE_IMMOLATOR).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Summon: Esper Ramuh chapter I: damage equal to the noncreature,
/// nonland cards in your graveyard to target creature an opponent controls.
#[test]
fn summon_esper_ramuh_deals_damage_per_noncreature_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[SUMMON_ESPER_RAMUH])
        .graveyard(P0, &[LIGHTNING_BOLT, OPT, GRIZZLY_BEARS, MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_ESPER_RAMUH,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    // Two cards count: the Bolt and Opt, so 2 damage kills the Bears.
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Ramuh chapters II and III: Wizards you control get +1/+0 until end of
/// turn (including Ramuh himself, a Wizard).
#[test]
fn summon_esper_ramuh_pumps_wizards() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SUMMON_ESPER_RAMUH, MYSIDIAN_ELDER, GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN; 3])
        .build();
    let ramuh = s.find_on_battlefield(P0, &SUMMON_ESPER_RAMUH).unwrap();
    let elder = s.find_on_battlefield(P0, &MYSIDIAN_ELDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(ramuh), Some(4));
    assert_eq!(s.power(elder), Some(2));
    assert_eq!(s.power(bears), Some(2));
}

/// Summon: G.F. Cerberus chapter II copies the next instant or sorcery
/// once; chapter III twice.
#[test]
fn summon_gf_cerberus_copies_the_next_instant_or_sorcery() {
    for (lore, copies) in [(1u32, 1), (2, 2)] {
        let s = Scenario::new()
            .step(Step::Upkeep)
            .battlefield(P0, &[SUMMON_G_F_CERBERUS, MOUNTAIN])
            .counters(P0, &SUMMON_G_F_CERBERUS, CounterKind::lore(), lore - 1)
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[MOUNTAIN; 3])
            .build();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = resolve_top(&s);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        );
        // The delayed trigger copies it; answer any "new targets" choices by
        // keeping the targets and resolving everything.
        let mut s = s;
        for _ in 0..12 {
            if s.stack.is_empty() && s.pending.is_none() {
                break;
            }
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::NewTargets { .. },
                    ..
                }) => choose_targets(&s, *player, vec![Target::Player(P1)]),
                Some(other) => panic!("pending {other:?}"),
                None => resolve_top(&s),
            };
        }
        assert_eq!(s.player(P1).life, 20 - 3 * (1 + copies), "lore {lore}");
    }
}

/// Summon: G.F. Cerberus chapter I: surveil 1.
#[test]
fn summon_gf_cerberus_surveils() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SUMMON_G_F_CERBERUS])
        .build();
    assert_eq!(s.stack.len(), 0);
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SUMMON_G_F_CERBERUS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_G_F_CERBERUS,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Summon: G.F. Ifrit, chapters I and II: may discard, and if you do,
/// draw; chapters III and IV add {R}.
#[test]
fn summon_gf_ifrit_loots_then_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SUMMON_G_F_IFRIT, OPT])
        .library(P0, &[FOREST])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_G_F_IFRIT,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s);
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(
        s.find_in_hand(P0, &FOREST).is_some(),
        "drew after discarding"
    );
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
}

#[test]
fn summon_gf_ifrit_chapter_three_adds_red() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SUMMON_G_F_IFRIT])
        .counters(P0, &SUMMON_G_F_IFRIT, CounterKind::lore(), 2)
        .library(P0, &[MOUNTAIN; 3])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// The Fire Crystal: red spells cost {1} less, creatures you control have
/// haste, and the activated copy is sacrificed at the next end step.
#[test]
fn the_fire_crystal_discounts_red_spells_and_grants_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRE_CRYSTAL, MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[HASTE_MAGIC, SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    // Haste Magic ({1}{R}) costs {R}: one Mountain pays for it; a white
    // spell isn't discounted.
    assert!(
        try_cast(
            &s,
            P0,
            &HASTE_MAGIC,
            vec![Target::Object(bears)],
            Payment::tap(&[mountain])
        )
        .is_ok()
    );
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::tap(&[mountain])).is_err());
}

#[test]
fn the_fire_crystal_copies_a_creature_until_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRE_CRYSTAL, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN; 6])
        .build();
    let crystal = s.find_on_battlefield(P0, &THE_FIRE_CRYSTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, crystal, "Create a token that's a copy");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crystal,
            index,
            vec![Target::Object(bears)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    assert_eq!(permanents_named(&s, P0, "Grizzly Bears").len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(permanents_named(&s, P0, "Grizzly Bears").len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// The Fire Crystal: the copy is still sacrificed at the next end step when
/// the Crystal left the battlefield before the ability resolved.
#[test]
fn the_fire_crystal_copy_is_sacrificed_even_if_the_crystal_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRE_CRYSTAL, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN; 8])
        .hand(P0, &[SHATTER])
        .build();
    let crystal = s.find_on_battlefield(P0, &THE_FIRE_CRYSTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, crystal, "Create a token that's a copy");
    let s = activate(
        &s,
        P0,
        crystal,
        index,
        vec![Target::Object(bears)],
        Payment::tap(&mountains[..6]),
    )
    .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(crystal)],
        Payment::tap(&mountains[6..]),
    ));
    assert!(s.find_on_battlefield(P0, &THE_FIRE_CRYSTAL).is_none());
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Grizzly Bears").len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(permanents_named(&s, P0, "Grizzly Bears").len(), 1);
}

/// Summon: Brynhildr's exiled card is playable only during a turn you put a
/// lore counter on the Saga: an instant can't be cast on the opponent's turn
/// (no lore counter then), but can on your next turn (chapter II).
#[test]
fn summon_brynhildr_permission_is_limited_to_lore_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SUMMON_BRYNHILDR])
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P1, 10)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_BRYNHILDR,
        vec![],
        Payment::tap(&mountains[..2]),
    ));
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // The opponent's turn: no lore counter is put on the Saga.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[2..])
        )
        .is_err(),
        "no lore counter this turn"
    );
    // On P0's next turn the lore counter for chapter II is put on it.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[2..]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Triple Triad: each player exiles their top card; you may play your own
/// and each other one with a lesser mana value, free.
#[test]
fn triple_triad_lets_you_play_your_card_and_lesser_ones_free() {
    let build = |theirs: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .turn(2)
            .battlefield(P0, &[TRIPLE_TRIAD])
            .library(P0, &[GRIZZLY_BEARS, MOUNTAIN])
            .library(P1, &[theirs, MOUNTAIN])
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
        resolve_top(&s)
    };
    // The opponent's Lightning Bolt (mana value 1 < 2): both playable.
    let s = build(LIGHTNING_BOLT);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s2 = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s2.player(P1).life, 17);
    let s3 = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s3.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The opponent's card with an equal mana value isn't playable.
    let s = build(GRIZZLY_BEARS);
    let theirs: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().owner == P1)
        .collect();
    assert_eq!(theirs.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert!(cast_from(&s, P0, theirs[0], vec![], free()).is_err());
}

/// A noncreature Kindred Rogue permanent (rule 308).
fn kindred_rogue() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-kindred-rogue"), "Kindred Rogue", "{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"])
}

/// Vaan: a Scout dealing combat damage to a player exiles that player's top
/// card; casting it is optional, and not casting it gives a Treasure.
#[test]
fn vaan_exiles_the_top_card_and_you_may_cast_it() {
    let build = || {
        let s = Scenario::new()
            .battlefield(P0, &[VAAN_STREET_THIEF, MOUNTAIN])
            .permanent(P0, kindred_rogue())
            .library(P1, &[LIGHTNING_BOLT, MOUNTAIN])
            .build();
        let vaan = s.find_on_battlefield(P0, &VAAN_STREET_THIEF).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[vaan], P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        resolve_top(&s)
    };
    let s = build();
    let vaan = s.find_on_battlefield(P0, &VAAN_STREET_THIEF).unwrap();
    assert_eq!(s.player(P1).life, 18);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // Cast it (paying its cost): no Treasure.
    let cast = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    assert!(permanents_named(&cast, P0, "Treasure Token").is_empty());
    // Casting a spell you don't own (P1 owns the Bolt) puts a +1/+1 counter
    // on each Scout, Pirate and Rogue you control: Vaan's second ability.
    assert_eq!(cast.stack.len(), 2);
    let cast = resolve_top(&cast);
    assert_eq!(cast.power(vaan), Some(3));
    // Each Rogue permanent, not only creatures: the Kindred Rogue too.
    let rogue = cast
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| cast.object(*id).unwrap().card.name == "Kindred Rogue")
        .unwrap();
    assert_eq!(
        cast.object(rogue)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let cast = resolve_top(&cast);
    assert_eq!(cast.player(P1).life, 15);
    // Decline: a Treasure.
    let declined = option(&s, P0, 0);
    assert_eq!(permanents_named(&declined, P0, "Treasure Token").len(), 1);
    exiled(&declined, &LIGHTNING_BOLT);
}

/// Plays Sidequest: Play Blitzball's turn for `attackers` (P0's creatures):
/// the beginning-of-combat pump goes on `pumped`, then the attackers hit
/// P1; returns the state once the end-of-combat trigger (if any) is on the
/// stack.
fn blitzball_combat(s: &GameState, pumped: ObjectId, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pumped)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    })
}

/// Sidequest: Play Blitzball: +2/+0 at the beginning of combat; with 6 or
/// more combat damage dealt to a player it transforms at end of combat and
/// attaches to a creature you control.
#[test]
fn sidequest_play_blitzball_transforms_after_six_combat_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
            ],
        )
        .build();
    let quest = s
        .find_on_battlefield(
            P0,
            &SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
        )
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = blitzball_combat(&s, bears, &[bears, angel]);
    assert_eq!(s.player(P1).life, 20 - 4 - 4, "Bears got +2/+0");
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(face_name(&s, quest), "World Champion, Celestial Weapon");
    assert_eq!(s.object(quest).unwrap().attached_to, Some(angel));
    // Equipped creature gets +2/+0 and has double strike.
    assert!(s.has_keyword(angel, Keyword::DoubleStrike));
    assert_eq!(s.power(angel), Some(6));
}

/// Below 6 combat damage it stays a Sidequest.
#[test]
fn sidequest_play_blitzball_stays_below_six_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let quest = s
        .find_on_battlefield(
            P0,
            &SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
        )
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(face_name(&s, quest), "Sidequest: Play Blitzball");
}

/// World Champion, Celestial Weapon: Equip {3}; equipped creature gets +2/+0
/// and has double strike.
#[test]
fn world_champion_gives_double_strike_when_equipped_by_hand() {
    let s = Scenario::new()
        .battlefield_transformed(
            P0,
            &[SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let weapon = s
        .find_on_battlefield(
            P0,
            &SIDEQUEST_PLAY_BLITZBALL_WORLD_CHAMPION_CELESTIAL_WEAPON,
        )
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, weapon, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weapon,
            index,
            vec![Target::Object(bears)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

// ----- Sorceress's Schemes ------------------------------------------------------

/// "Return target instant or sorcery card from your graveyard or exiled
/// card with flashback you own to your hand. Add {R}."
#[test]
fn sorceresss_schemes_returns_a_spell_or_an_exiled_flashback_card() {
    let s = Scenario::new()
        .hand(P0, &[SORCERESSS_SCHEMES])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .exile(P0, &[THINK_TWICE])
        .exile(P1, &[THINK_TWICE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let mine = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().owner == P0)
        .unwrap();
    let theirs = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().owner == P1)
        .unwrap();
    let schemes = |target| {
        try_cast(
            &s,
            P0,
            &SORCERESSS_SCHEMES,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(schemes(bear).is_err(), "not an instant or sorcery");
    assert!(schemes(theirs).is_err(), "not one you own");
    let s1 = resolve_top(&schemes(bolt).unwrap());
    assert!(s1.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s1.player(P0).mana_pool.get(ManaType::Red), 1);
    let s2 = resolve_top(&schemes(mine).unwrap());
    assert!(s2.find_in_hand(P0, &THINK_TWICE).is_some());
}

/// Flashback {4}{R}: cast from the graveyard, then exiled.
#[test]
fn sorceresss_schemes_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[SORCERESSS_SCHEMES, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let schemes = s.find_in_graveyard(P0, &SORCERESSS_SCHEMES).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            schemes,
            vec![Target::Object(bolt)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.exile.len(), 1, "exiled by flashback");
}

/// Unexpected Request: steal, untap and haste the creature; attach our
/// Equipment to it, and it's unattached at the beginning of the next end
/// step (staying with us).
#[test]
fn unexpected_request_lends_an_equipment_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESHRIEKER])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[UNEXPECTED_REQUEST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_REQUEST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![blade]);
    let obj = s.object(bear).unwrap();
    assert_eq!(obj.controller, P0);
    assert!(!obj.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(s.object(blade).unwrap().attached_to, None);
    assert_eq!(s.object(blade).unwrap().controller, P0);
}

/// Unexpected Request: attaching nothing creates no delayed ability.
#[test]
fn unexpected_request_may_attach_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESHRIEKER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNEXPECTED_REQUEST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_REQUEST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.object(blade).unwrap().attached_to, None);
    assert!(s.delayed_triggers.is_empty());
}

/// Casts a job select Equipment from P0's hand and resolves it and its
/// trigger (rule 702.182a): the state, the Hero and the Equipment, attached
/// to it.
fn job_select(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s
        .find_on_battlefield_named(P0, "Hero Token")
        .expect("a Hero");
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(hero));
    (s, hero, equipment)
}

#[test]
fn fire_magic_deals_damage_to_each_creature_by_tier() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[FIRE_MAGIC])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let fire = |mode| {
        cast_mode(
            &s,
            P0,
            &FIRE_MAGIC,
            vec![],
            Payment::from_pool(),
            Some(mode),
        )
    };
    let s1 = resolve_top(&fire(0));
    assert!(s1.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s1.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let s2 = resolve_top(&fire(1));
    assert!(s2.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s2.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let card = s.find_in_hand(P0, &FIRE_MAGIC).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .mode(Some(2))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "Firaga costs {{R}} + {{5}}"
    );
}

#[test]
fn thunder_magic_deals_two_four_or_eight_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THUNDER_MAGIC])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let thunder = |mode| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &THUNDER_MAGIC,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let s0 = thunder(0);
    assert_eq!(s0.object(giant).unwrap().damage, 2);
    assert_eq!(s0.player(P0).mana_pool.total(), 6);
    let s1 = thunder(1);
    assert!(s1.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s1.player(P0).mana_pool.total(), 3);
    let s2 = thunder(2);
    assert!(s2.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
}

#[test]
fn firion_copies_entering_equipment_with_cheaper_equip_until_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRION_WILD_ROSE_WARRIOR, BEAR_CUB])
        .hand(P0, &[LEONIN_SCIMITAR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let firion = s
        .find_on_battlefield(P0, &FIRION_WILD_ROSE_WARRIOR)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEONIN_SCIMITAR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Firion's trigger");
    let s = resolve_top(&s);
    let scimitars: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Leonin Scimitar")
        .map(|o| o.id)
        .collect();
    assert_eq!(scimitars.len(), 2);
    let original = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    let token = *scimitars.iter().find(|id| **id != original).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    // The token's equip {1} costs {2} less: {0}; the original's still {1}.
    let equip = |s: &GameState, gear: ObjectId, to: ObjectId| {
        activate(
            s,
            P0,
            gear,
            ability_index(s, gear, "Equip"),
            vec![Target::Object(to)],
            Payment::default(),
        )
    };
    assert!(equip(&s, original, firion).is_err());
    let s = resolve_top(&equip(&s, token, bear).unwrap());
    assert_eq!(s.object(token).unwrap().attached_to, Some(bear));
    // Equipped creatures you control have haste.
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(firion, Keyword::Haste));
    // Sacrificed at the beginning of the next upkeep (P1's).
    let s = advance_until(&s, |s| s.object(token).is_none());
    assert_eq!(s.turn.active_player, P1);
    assert!(s.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_some());
}

#[test]
fn red_mages_rapier_pumps_on_noncreature_spells() {
    let s = Scenario::new()
        .hand(P0, &[RED_MAGES_RAPIER, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (s, hero, _) = job_select(&s, &RED_MAGES_RAPIER);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(1), Some(1)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Wizard"));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(1)));
}

#[test]
fn samurais_katana_gives_trample_haste_and_samurai() {
    let s = Scenario::new()
        .hand(P0, &[SAMURAIS_KATANA])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (s, hero, _) = job_select(&s, &SAMURAIS_KATANA);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(3)));
    assert!(s.has_keyword(hero, Keyword::Trample));
    assert!(s.has_keyword(hero, Keyword::Haste));
    assert!(s.characteristics(hero).unwrap().has_subtype("Samurai"));
    // Haste: the new Hero may attack at once.
    let s = hit_unblocked(&s, hero);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn warriors_sword_makes_a_four_three_warrior() {
    let s = Scenario::new()
        .hand(P0, &[WARRIORS_SWORD])
        .mana(P0, ManaType::Red, 4)
        .build();
    let (s, hero, _) = job_select(&s, &WARRIORS_SWORD);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(4), Some(3)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Warrior"));
}
