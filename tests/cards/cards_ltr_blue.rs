//! Behaviour tests for the blue The Lord of the Rings: Tales of
//! Middle-earth (LTR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pool() -> Payment {
    Payment::from_pool()
}

/// A free instant with this effect.
fn free_instant(id: &str, name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), name, "{0}").spell(targets, effect)
}

/// "Test Scry" {0} instant: "Scry 1."
fn scry_spell() -> CardDefinition {
    free_instant("test-scry", "Test Scry", vec![], Effect::scry(1))
}

/// "Test Removal" {0} instant: "Destroy target permanent."
fn removal() -> CardDefinition {
    free_instant(
        "test-removal",
        "Test Removal",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Test Grave Robber" {0} instant: "Exile target card from a graveyard."
fn grave_robber() -> CardDefinition {
    free_instant(
        "test-grave-robber",
        "Test Grave Robber",
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    )
}

/// A vanilla creature.
fn vanilla(id: &str, name: &str, cost: &str, types: &[&str], p: i32, t: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), name, cost, types, p, t)
}

fn cast_free(s: &GameState, player: PlayerId, id: &str, targets: Vec<Target>) -> GameState {
    cast(s, player, &OracleId::new(id), targets, pool())
}

/// The scry spell is cast and resolves, everything staying on top; what
/// triggered is left on the stack.
fn scry(s: &GameState) -> GameState {
    keep_all(&resolve_top(&cast_free(s, P0, "test-scry", vec![])))
}

/// The permanents `player` controls with this subtype.
fn with_subtype(s: &GameState, player: PlayerId, subtype: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .collect()
}

/// The only Army `player` controls.
fn army(s: &GameState, player: PlayerId) -> ObjectId {
    let armies = with_subtype(s, player, "Army");
    assert_eq!(armies.len(), 1);
    assert!(
        s.characteristics(armies[0]).unwrap().has_subtype("Orc"),
        "an Orc Army"
    );
    armies[0]
}

fn ring_bearers(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.objects_matching(&ObjectFilter::your_ring_bearer(), player, None)
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn count(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(kind.to_string()))
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

fn is_scry(s: &GameState, n: usize) -> bool {
    matches!(&s.pending, Some(Decision::EffectChoice { choice: EffectChoice::Scry { looked, .. }, .. }) if looked.len() == n)
}

fn trigger_targets(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

/// Arwen's Gift costs {1} less with two legendary creatures, not with one;
/// it scries 2, then draws two.
#[test]
fn arwens_gift_costs_less_with_two_legendary_creatures() {
    let with = |cards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, cards)
            .hand(P0, &[ARWENS_GIFT])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 3)
            .build();
        try_cast(&s, P0, &ARWENS_GIFT, vec![], pool())
    };
    assert!(with(&[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS]).is_err());
    let s = with(&[ISAMARU_HOUND_OF_KONDA, GANDALF_FRIEND_OF_THE_SHIRE]).unwrap();
    let s = resolve_top(&s);
    assert!(is_scry(&s, 2), "{:?}", s.pending);
    assert_eq!(hand_size(&s, P0), 0, "the scry comes first");
    assert_eq!(hand_size(&keep_all(&s), P0), 2);
}

/// The Bath Song's first chapter draws two cards, then discards one.
#[test]
fn the_bath_song_draws_two_then_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[THE_BATH_SONG])
        .library(P0, &[ISLAND, OPT, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_BATH_SONG, vec![]));
    assert_eq!(hand_size(&s, P0), 2);
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.pending.is_none());
}

/// P0's Bath Song about to resolve its third chapter, its targets to choose.
fn bath_song_chapter_three() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[THE_BATH_SONG])
        .counters(
            P0,
            &THE_BATH_SONG,
            CounterKind::Named("lore".to_string()),
            1,
        )
        .graveyard(P0, &[OPT, ISLAND])
        .card_in_hand(P1, grave_robber())
        .unknown_library(P0, 5)
        .build();
    advance_until(&s, |s| s.pending.is_some())
}

/// The Bath Song's last chapter shuffles the chosen cards into the library
/// and adds {U}{U}; with no target chosen it still adds the mana.
#[test]
fn the_bath_song_shuffles_cards_in_and_adds_mana() {
    let asked = bath_song_chapter_three();
    let opt = asked.find_in_graveyard(P0, &OPT).unwrap();
    let island = asked.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = resolve_top(&choose_targets(
        &asked,
        P0,
        vec![Target::Object(opt), Target::Object(island)],
    ));
    assert!(s.player(P0).graveyard.len() == 1, "only the Saga");
    assert!(find_in_library(&s, P0, &OPT).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);

    let s = resolve_top(&choose_targets(&asked, P0, vec![]));
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
}

/// The ruling: with every chosen target illegal, no mana is added.
#[test]
fn the_bath_song_adds_no_mana_if_every_target_is_illegal() {
    let asked = bath_song_chapter_three();
    let opt = asked.find_in_graveyard(P0, &OPT).unwrap();
    let s = choose_targets(&asked, P0, vec![Target::Object(opt)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast_free(&s, P1, "test-grave-robber", vec![Target::Object(opt)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Bewitching Leechcraft taps the creature; in its controller's untap step a
/// +1/+1 counter is removed and it untaps, and without one it stays tapped.
#[test]
fn bewitching_leechcraft_untaps_only_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BEWITCHING_LEECHCRAFT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &BEWITCHING_LEECHCRAFT, vec![Target::Object(bears)]);
    assert!(!tapped(&s, bears), "the trigger is on the stack");
    let s = resolve_top(&s);
    assert!(tapped(&s, bears));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!tapped(&s, bears), "a counter was removed");
    assert_eq!(plus_ones(&s, bears), 0);
    // Tapped again (it attacks), it has no counter left to remove.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(tapped(&s, bears));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(tapped(&s, bears), "nothing removed, so it doesn't untap");
}

/// Bewitching Leechcraft removes no counter from a creature that's already
/// untapped: it wouldn't untap.
#[test]
fn bewitching_leechcraft_leaves_an_untapped_creature_its_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .attached(P0, &BEWITCHING_LEECHCRAFT, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(plus_ones(&s, bears), 2);
}

/// Bill Ferny attacks and two creatures block: one trigger, its mode asked.
/// P0 controls the Horse named, if any, and has the removal spell.
fn bill_ferny_blocked(horse: Option<OracleId>) -> GameState {
    let mut scenario = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BILL_FERNY_BREE_SWINDLER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P1, removal());
    if let Some(horse) = horse {
        scenario = scenario.battlefield(P0, &[horse]);
    }
    let s = scenario.build();
    let bill = bf(&s, P0, &BILL_FERNY_BREE_SWINDLER);
    let s = to_declare_blockers(&attack(&s, P0, &[bill], P1));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    try_declare_blocks(&s, P1, &[(bears, bill), (giant, bill)]).unwrap()
}

/// Bill Ferny's first mode creates a Treasure; the second isn't offered
/// without a Horse.
#[test]
fn bill_ferny_creates_a_treasure_when_blocked() {
    let s = bill_ferny_blocked(None);
    let s = if s.pending.is_some() {
        assert!(
            matches!(&s.pending, Some(Decision::TriggerMode { available, .. }) if available == &vec![0]),
            "{:?}",
            s.pending
        );
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "once, however many blockers");
    let s = resolve_top(&s);
    assert_eq!(with_subtype(&s, P0, "Treasure").len(), 1);
}

/// Bill Ferny's second mode gives the Horse away, removes Bill from combat
/// still tapped, and creates three Treasures.
#[test]
fn bill_ferny_trades_a_horse_for_three_treasures() {
    let s = bill_ferny_blocked(Some(HIPPARION));
    let bill = bf(&s, P0, &BILL_FERNY_BREE_SWINDLER);
    let horse = bf(&s, P0, &HIPPARION);
    let s = option(&s, P0, 1);
    let chosen = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(horse)]);
    let s = resolve_top(&chosen);
    assert_eq!(s.object(horse).unwrap().controller, P1);
    assert_eq!(with_subtype(&s, P0, "Treasure").len(), 3);
    assert!(!s.object(bill).unwrap().is_attacking());
    assert!(tapped(&s, bill));

    // The Horse gone, they don't gain control of it: no Treasure, and Bill
    // stays in combat.
    let s = act(&chosen, GameAction::pass(P0));
    let s = cast_free(&s, P1, "test-removal", vec![Target::Object(horse)]);
    let s = resolve_stack(&s);
    assert!(with_subtype(&s, P0, "Treasure").is_empty());
    assert!(s.object(bill).unwrap().is_attacking());
}

/// Birthday Escape draws a card and the Ring tempts you.
#[test]
fn birthday_escape_draws_and_tempts() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BIRTHDAY_ESCAPE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = play(&s, P0, &BIRTHDAY_ESCAPE, vec![]);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(ring_bearers(&s, P0), vec![bf(&s, P0, &GRIZZLY_BEARS)]);
}

/// Borne Upon a Wind lets you cast spells as though they had flash this
/// turn, sorceries and creatures alike, and draws a card.
#[test]
fn borne_upon_a_wind_gives_your_spells_flash_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[BORNE_UPON_A_WIND, GRIZZLY_BEARS, DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()).is_err());
    let s = cast(&s, P0, &BORNE_UPON_A_WIND, vec![], pool());
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 3, "a card drawn");
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    let s = cast(&s, P0, &DIVINATION, vec![], pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Captain of Umbar draws, then discards.
#[test]
fn captain_of_umbar_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_OF_UMBAR])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &CAPTAIN_OF_UMBAR, "Draw a card", vec![]).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(tapped(&s, bf(&s, P0, &CAPTAIN_OF_UMBAR)));
}

/// Council's Deliberation in the graveyard, a scry having resolved.
fn councils_deliberation_after_scry(land: OracleId) -> GameState {
    scry(
        &Scenario::new()
            .battlefield(P0, &[land])
            .graveyard(P0, &[COUNCILS_DELIBERATION])
            .card_in_hand(P0, scry_spell())
            .card_in_hand(P1, grave_robber())
            .unknown_library(P0, 5)
            .build(),
    )
}

/// Council's Deliberation draws a card; from the graveyard, a scry with an
/// Island lets you exile it to draw, or not.
#[test]
fn councils_deliberation_is_exiled_to_draw_when_you_scry() {
    let s = Scenario::new()
        .hand(P0, &[COUNCILS_DELIBERATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert_eq!(
        hand_size(&play(&s, P0, &COUNCILS_DELIBERATION, vec![]), P0),
        1
    );

    let s = councils_deliberation_after_scry(ISLAND);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let yes = option(&asked, P0, 1);
    assert_eq!(hand_size(&yes, P0), 1);
    assert!(yes.find_in_graveyard(P0, &COUNCILS_DELIBERATION).is_none());
    assert_eq!(exiled_owned_by(&yes, P0).len(), 1);
    let no = option(&asked, P0, 0);
    assert_eq!(hand_size(&no, P0), 0);
    assert!(no.find_in_graveyard(P0, &COUNCILS_DELIBERATION).is_some());
}

/// Council's Deliberation doesn't trigger without an Island, and exiled in
/// response it can't be exiled for a card.
#[test]
fn councils_deliberation_needs_an_island_and_itself() {
    assert!(councils_deliberation_after_scry(FOREST).stack.is_empty());

    let s = councils_deliberation_after_scry(ISLAND);
    let card = s.find_in_graveyard(P0, &COUNCILS_DELIBERATION).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_free(&s, P1, "test-grave-robber", vec![Target::Object(card)]);
    let s = resolve_stack(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(hand_size(&s, P0), 0);
}

/// Deceive the Messenger gives -3/-0 and amasses Orcs 1.
#[test]
fn deceive_the_messenger_shrinks_and_amasses() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DECEIVE_THE_MESSENGER])
        .card_in_hand(P1, removal())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let on_stack = cast(
        &s,
        P0,
        &DECEIVE_THE_MESSENGER,
        vec![Target::Object(bears)],
        pool(),
    );
    let s = resolve_top(&on_stack);
    assert_eq!(pt(&s, bears), (-1, 2));
    assert_eq!(pt(&s, army(&s, P0)), (1, 1));
    // The ruling: its target gone, it doesn't resolve and nothing is amassed.
    let s = act(&on_stack, GameAction::pass(P0));
    let s = cast_free(&s, P1, "test-removal", vec![Target::Object(bears)]);
    assert!(with_subtype(&resolve_stack(&s), P0, "Army").is_empty());
}

/// Dreadful as the Storm sets base power and toughness (counters still
/// count), and the Ring tempts you.
#[test]
fn dreadful_as_the_storm_makes_a_base_five_five() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[DREADFUL_AS_THE_STORM])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &DREADFUL_AS_THE_STORM, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (6, 6));
    assert_eq!(ring_bearers(&s, P0), vec![bears]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, bears), (3, 3), "until end of turn");
}

/// Elrond scries as he and each other creature enter; only the second time
/// in a turn does the Ring tempt you.
#[test]
fn elrond_tempts_the_second_time_it_resolves() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                ELROND_LORD_OF_RIVENDELL,
                GRIZZLY_BEARS,
                BEAR_CUB,
                LLANOWAR_ELVES,
            ],
        )
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let enters = |s: &GameState, card: &OracleId| {
        let s = resolve_top(&play(s, P0, card, vec![]));
        assert!(is_scry(&s, 1), "{:?}", s.pending);
        keep_all(&s)
    };
    let s = enters(&s, &ELROND_LORD_OF_RIVENDELL);
    assert_eq!(s.player(P0).ring_tempted, 0);
    assert!(s.pending.is_none());
    let s = enters(&s, &GRIZZLY_BEARS);
    let elrond = bf(&s, P0, &ELROND_LORD_OF_RIVENDELL);
    let s = choose(&s, P0, vec![elrond]);
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(ring_bearers(&s, P0), vec![elrond]);
    let s = enters(&s, &BEAR_CUB);
    assert_eq!(s.player(P0).ring_tempted, 1, "not the third time");
}

/// Gandalf has flash, lets you cast sorceries (not creatures) as though they
/// had flash, and draws only if another creature was chosen.
#[test]
fn gandalf_friend_of_the_shire_draws_when_another_bears_the_ring() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(
            P0,
            &[GANDALF_FRIEND_OF_THE_SHIRE, BIRTHDAY_ESCAPE, HILL_GIANT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BIRTHDAY_ESCAPE, vec![], pool()).is_err());
    let s = cast(&s, P0, &GANDALF_FRIEND_OF_THE_SHIRE, vec![], pool());
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], pool()).is_err());
    let asked = resolve_top(&cast(&s, P0, &BIRTHDAY_ESCAPE, vec![], pool()));
    assert_eq!(hand_size(&asked, P0), 2, "Hill Giant and the card drawn");
    let gandalf = bf(&asked, P0, &GANDALF_FRIEND_OF_THE_SHIRE);
    let bears = bf(&asked, P0, &GRIZZLY_BEARS);
    let s = choose(&asked, P0, vec![bears]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(hand_size(&resolve_top(&s), P0), 3);
    assert!(choose(&asked, P0, vec![gandalf]).stack.is_empty());
}

/// Glorious Gale counters a creature spell; the Ring tempts you only if it
/// was legendary.
#[test]
fn glorious_gale_tempts_for_a_legendary_spell() {
    let against = |card: OracleId, mana: ManaType, n: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[GLORIOUS_GALE])
            .hand(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, mana, n)
            .build();
        let s = cast(&s, P1, &card, vec![], pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = play(&s, P0, &GLORIOUS_GALE, vec![Target::Object(spell)]);
        assert!(s.find_in_graveyard(P1, &card).is_some());
        assert!(s.stack.is_empty());
        s.player(P0).ring_tempted
    };
    assert_eq!(against(ISAMARU_HOUND_OF_KONDA, ManaType::White, 1), 1);
    assert_eq!(against(GRIZZLY_BEARS, ManaType::Green, 2), 0);
}

/// Grey Havens Navigator has flash and scries 1 as it enters; Willow-Wind
/// flies and scries 2.
#[test]
fn grey_havens_navigator_and_willow_wind_scry_as_they_enter() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GREY_HAVENS_NAVIGATOR])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&play(&s, P0, &GREY_HAVENS_NAVIGATOR, vec![]));
    assert!(is_scry(&s, 1), "{:?}", s.pending);

    let s = Scenario::new()
        .hand(P0, &[WILLOW_WIND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &WILLOW_WIND, vec![]));
    assert!(is_scry(&s, 2), "{:?}", s.pending);
    assert!(s.has_keyword(bf(&s, P0, &WILLOW_WIND), Keyword::Flying));
}

/// Hithlain Knots taps, scries and draws; an already tapped creature is a
/// legal target and changes nothing else.
#[test]
fn hithlain_knots_taps_scries_and_draws() {
    for already in [false, true] {
        let scenario = Scenario::new()
            .hand(P0, &[HITHLAIN_KNOTS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 2);
        let s = if already {
            scenario.battlefield_tapped(P1, &[GRIZZLY_BEARS])
        } else {
            scenario.battlefield(P1, &[GRIZZLY_BEARS])
        }
        .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = play(&s, P0, &HITHLAIN_KNOTS, vec![Target::Object(bears)]);
        assert!(tapped(&s, bears));
        assert!(is_scry(&s, 1));
        assert_eq!(hand_size(&keep_all(&s), P0), 1);
    }
}

/// Horses of the Bruinen returns up to two creatures, scries, and tempts;
/// it can be cast with no target.
#[test]
fn horses_of_the_bruinen_returns_up_to_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[HORSES_OF_THE_BRUINEN])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let both = keep_all(&play(&s, P0, &HORSES_OF_THE_BRUINEN, vec![bears, giant]));
    assert_eq!(hand_size(&both, P1), 2);
    assert_eq!(ring_bearers(&both, P0), vec![bf(&both, P0, &BEAR_CUB)]);
    let none = keep_all(&play(&s, P0, &HORSES_OF_THE_BRUINEN, vec![]));
    assert_eq!(hand_size(&none, P1), 0);
    assert_eq!(none.player(P0).ring_tempted, 1);
}

/// Ioreth untaps another permanent, or two other legendary creatures: never
/// herself, nor one creature twice, nor a nonlegendary one.
#[test]
fn ioreth_untaps_others() {
    let s = Scenario::new()
        .battlefield(P0, &[IORETH_OF_THE_HEALING_HOUSE])
        .battlefield_tapped(P0, &[ISAMARU_HOUND_OF_KONDA, FOREST, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[GANDALF_FRIEND_OF_THE_SHIRE])
        .build();
    let ioreth = Target::Object(bf(&s, P0, &IORETH_OF_THE_HEALING_HOUSE));
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let gandalf = bf(&s, P1, &GANDALF_FRIEND_OF_THE_SHIRE);
    let forest = bf(&s, P0, &FOREST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let one = |t| {
        use_ability(
            &s,
            P0,
            &IORETH_OF_THE_HEALING_HOUSE,
            "another target",
            vec![t],
        )
    };
    let two = |a, b| {
        use_ability(
            &s,
            P0,
            &IORETH_OF_THE_HEALING_HOUSE,
            "two other target",
            vec![a, b],
        )
    };
    assert!(one(ioreth).is_err());
    let after = resolve_top(&one(Target::Object(forest)).unwrap());
    assert!(!tapped(&after, forest));
    let (i, g) = (Target::Object(isamaru), Target::Object(gandalf));
    assert!(two(i, i).is_err());
    assert!(two(i, ioreth).is_err());
    assert!(two(i, Target::Object(bears)).is_err());
    let after = resolve_top(&two(i, g).unwrap());
    assert!(!tapped(&after, isamaru) && !tapped(&after, gandalf));
}

/// Isolation at Orthanc puts the creature second from the top; into an empty
/// library it's the only card.
#[test]
fn isolation_at_orthanc_puts_it_second_from_the_top() {
    for library in [vec![ISLAND, FOREST], vec![]] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P1, &library)
            .hand(P0, &[ISOLATION_AT_ORTHANC])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = play(&s, P0, &ISOLATION_AT_ORTHANC, vec![Target::Object(bears)]);
        let at = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
        let place = s.player(P1).library.iter().position(|id| *id == at);
        assert_eq!(place, Some(library.len().min(1)));
    }
}

/// Ithilien Kingfisher draws a card as it dies.
#[test]
fn ithilien_kingfisher_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ITHILIEN_KINGFISHER])
        .card_in_hand(P0, removal())
        .unknown_library(P0, 3)
        .build();
    let bird = bf(&s, P0, &ITHILIEN_KINGFISHER);
    assert!(s.has_keyword(bird, Keyword::Flying));
    let s = resolve_stack(&cast_free(
        &s,
        P0,
        "test-removal",
        vec![Target::Object(bird)],
    ));
    assert_eq!(hand_size(&s, P0), 1);
}

/// Knights of Dol Amroth grows at the second card drawn each turn, not the
/// first or third.
#[test]
fn knights_of_dol_amroth_grows_at_the_second_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHTS_OF_DOL_AMROTH])
        .hand(P0, &[BIRTHDAY_ESCAPE, LORIEN_REVEALED])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let knights = bf(&s, P0, &KNIGHTS_OF_DOL_AMROTH);
    let s = resolve_stack(&play(&s, P0, &BIRTHDAY_ESCAPE, vec![]));
    assert_eq!(plus_ones(&s, knights), 0, "one card drawn");
    let s = resolve_stack(&play(&s, P0, &LORIEN_REVEALED, vec![]));
    assert_eq!(plus_ones(&s, knights), 1, "four cards drawn");
}

/// Lórien Revealed draws three cards, or islandcycles for {1}.
#[test]
fn lorien_revealed_draws_three_or_finds_an_island() {
    let s = Scenario::new()
        .hand(P0, &[LORIEN_REVEALED])
        .library(P0, &[FOREST, SNOW_COVERED_ISLAND, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    assert_eq!(hand_size(&play(&s, P0, &LORIEN_REVEALED, vec![]), P0), 3);
    let cycled = cycle(&s, P0, &LORIEN_REVEALED);
    assert_eq!(cycled.player(P0).mana_pool.total(), 4);
    let asked = resolve_top(&cycled);
    let island = find_in_library(&asked, P0, &SNOW_COVERED_ISLAND).unwrap();
    let forest = find_in_library(&asked, P0, &FOREST).unwrap();
    let pick = |card| {
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![card],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(forest).is_err());
    let s = pick(island).unwrap();
    assert!(s.find_in_hand(P0, &SNOW_COVERED_ISLAND).is_some());
    assert_eq!(hand_size(&s, P0), 1);
}

/// Lost Isle Calling with `n` verse counters, on `active`'s turn, with a scry
/// spell in hand.
fn lost_isle(n: u32, active: PlayerId) -> GameState {
    Scenario::new()
        .active_player(active)
        .battlefield(P0, &[LOST_ISLE_CALLING])
        .counters(
            P0,
            &LOST_ISLE_CALLING,
            CounterKind::Named("verse".to_string()),
            n,
        )
        .card_in_hand(P0, scry_spell())
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 6)
        .build()
}

/// Lost Isle Calling gets a verse counter for a scry; exiled, it draws one
/// card for each, and seven or more give an extra turn.
#[test]
fn lost_isle_calling_draws_for_its_verse_counters() {
    let s = resolve_top(&scry(&lost_isle(5, P0)));
    let isle = bf(&s, P0, &LOST_ISLE_CALLING);
    assert_eq!(count(&s, isle, "verse"), 6);
    let used = |s: &GameState| {
        let s = use_ability(s, P0, &LOST_ISLE_CALLING, "Exile this", vec![]).unwrap();
        assert!(s.find_on_battlefield(P0, &LOST_ISLE_CALLING).is_none());
        assert_eq!(exiled_owned_by(&s, P0).len(), 1);
        resolve_top(&s)
    };
    let next_turn = |s: &GameState| {
        let now = s.turn.number;
        let s = advance_until(s, |s| s.turn.step == Step::End);
        // Discarding to hand size.
        let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
        let s = match &s.pending {
            Some(Decision::Discard { count, .. }) => {
                let n = *count;
                let cards = s.player(P0).hand[..n].to_vec();
                choose(&s, P0, cards)
            }
            _ => s,
        };
        assert_eq!(s.turn.number, now + 1);
        s.turn.active_player
    };
    let six = used(&s);
    assert_eq!(hand_size(&six, P0), 6);
    assert_eq!(next_turn(&six), P1);
    let seven = used(&lost_isle(7, P0));
    assert_eq!(hand_size(&seven, P0), 8, "seven and the scry spell");
    assert_eq!(next_turn(&seven), P0, "an extra turn");
}

/// Lost Isle Calling's ability is activated only as a sorcery.
#[test]
fn lost_isle_calling_only_at_sorcery_speed() {
    let s = act(&lost_isle(2, P1), GameAction::pass(P1));
    assert!(use_ability(&s, P0, &LOST_ISLE_CALLING, "Exile this", vec![]).is_err());
}

/// Meneldor's combat damage flickers a creature you own, back under your
/// control even if another player controlled it; it's a new object.
#[test]
fn meneldor_returns_a_creature_you_own_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[MENELDOR_SWIFT_SAVIOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = give_away(&s, P0, bears);
    let meneldor = bf(&s, P0, &MENELDOR_SWIFT_SAVIOR);
    let s = attack(&to_declare_attackers(&s), P0, &[meneldor], P1);
    let s = advance_until(&s, trigger_targets);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not one you own"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears);
    assert_eq!(plus_ones(&s, back), 0);
    assert!(!tapped(&s, back));
}

/// Nimrodel Watcher gets +1/+0 and can't be blocked after the first scry of
/// the turn; the second doesn't trigger it.
#[test]
fn nimrodel_watcher_triggers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMRODEL_WATCHER])
        .card_in_hand(P0, scry_spell())
        .card_in_hand(P0, scry_spell())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let elf = bf(&s, P0, &NIMRODEL_WATCHER);
    assert!(!s.cant_be_blocked(elf));
    let s = resolve_top(&scry(&s));
    assert_eq!(pt(&s, elf), (3, 1));
    let s = scry(&s);
    assert!(s.stack.is_empty(), "only once each turn");
    assert!(s.cant_be_blocked(elf));
    assert_eq!(pt(&s, elf), (3, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.cant_be_blocked(elf), "this turn only");
    assert_eq!(pt(&s, elf), (2, 1));
}

/// Pelargir Survivor's mana casts instants and sorceries only; its other
/// ability mills three.
#[test]
fn pelargir_survivor_adds_mana_for_instants_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[PELARGIR_SURVIVOR])
        .hand(P0, &[SHOCK, RAGING_GOBLIN])
        .unknown_library(P1, 5)
        .build();
    let survivor = bf(&s, P0, &PELARGIR_SURVIVOR);
    let pay = Payment {
        mana_sources: vec![ManaSource::new(survivor, 0, Some(ManaType::Red))],
        ..pool()
    };
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], pay.clone()).is_err());
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pay));
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[PELARGIR_SURVIVOR])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = use_ability(
        &s,
        P0,
        &PELARGIR_SURVIVOR,
        "mills three",
        vec![Target::Player(P1)],
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).graveyard.len(), 3);
}

fn offered(s: &GameState) -> Option<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => Some(*card),
        _ => None,
    }
}

/// Press the Enemy returns a nonland permanent an opponent controls, then
/// lets you cast an instant or sorcery of at most its mana value for free.
#[test]
fn press_the_enemy_returns_a_permanent_and_casts_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        // Hill Giant's mana value is 4: Divination (3) can be cast, not
        // Lórien Revealed (5) or a creature.
        .hand(
            P0,
            &[PRESS_THE_ENEMY, DIVINATION, LORIEN_REVEALED, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let refused =
        |id| try_cast(&s, P0, &PRESS_THE_ENEMY, vec![Target::Object(id)], pool()).is_err();
    assert!(refused(bf(&s, P0, &BEAR_CUB)));
    assert!(refused(bf(&s, P1, &FOREST)));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PRESS_THE_ENEMY, vec![Target::Object(giant)]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    assert_eq!(offered(&s), Some(divination), "{:?}", s.pending);
    let cast = resolve_top(&cast_from(&s, P0, divination, vec![], free()).unwrap());
    assert_eq!(hand_size(&cast, P0), 4);
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
}

/// Press the Enemy offers one spell among those cheap enough, the player
/// choosing which.
#[test]
fn press_the_enemy_casts_only_one_spell() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PRESS_THE_ENEMY, DIVINATION, OPT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PRESS_THE_ENEMY, vec![Target::Object(giant)]);
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    assert_eq!(castable_now(&s), [divination, opt]);
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 3, "Opt and the two cards drawn");
}

/// Press the Enemy returns a spell, whose mana value has the X chosen for
/// it.
#[test]
fn press_the_enemy_counts_the_returned_spells_x() {
    let with_x = |x: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[PRESS_THE_ENEMY, DIVINATION])
            .hand(P1, &[BLAZE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 4)
            .mana(P1, ManaType::Red, x + 1)
            .build();
        let blaze = s.find_in_hand(P1, &BLAZE).unwrap();
        let s = act(
            &s,
            GameAction::cast(P1, blaze)
                .targets(vec![Target::Player(P0)])
                .x(x)
                .payment(pool())
                .build(),
        );
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = play(&s, P0, &PRESS_THE_ENEMY, vec![Target::Object(spell)]);
        assert!(s.find_in_hand(P1, &BLAZE).is_some());
        assert_eq!(s.player(P0).life, 20);
        offered(&s).is_some()
    };
    assert!(with_x(2), "mana value 3");
    assert!(!with_x(1), "mana value 2");
}

/// Rangers of Ithilien (3/3) cast with these creatures on P1's side, its
/// trigger's target to choose.
fn rangers_enter() -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[RANGERS_OF_ITHILIEN])
        .card_in_hand(P0, removal())
        .card_in_hand(P1, removal())
        .mana(P0, ManaType::Blue, 4)
        .build();
    play(&s, P0, &RANGERS_OF_ITHILIEN, vec![])
}

/// Rangers of Ithilien gains control of a creature with lesser power, which
/// can bear the Ring at once, until its controller loses the Rangers.
#[test]
fn rangers_of_ithilien_take_a_weaker_creature() {
    let s = rangers_enter();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "equal power"
    );
    let on_stack = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&on_stack);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(ring_bearers(&s, P0), vec![bears]);
    let rangers = Target::Object(bf(&s, P0, &RANGERS_OF_ITHILIEN));
    let s = resolve_top(&cast_free(&s, P0, "test-removal", vec![rangers]));
    assert_eq!(s.object(bears).unwrap().controller, P1);

    // The Rangers gone first: no control change, the Ring still tempts.
    let s = resolve_top(&cast_free(&on_stack, P0, "test-removal", vec![rangers]));
    let s = resolve_stack(&s);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.player(P0).ring_tempted, 1);
    // The target gone: nothing happens.
    let s = act(&on_stack, GameAction::pass(P0));
    let s = cast_free(&s, P1, "test-removal", vec![Target::Object(bears)]);
    assert_eq!(resolve_stack(&s).player(P0).ring_tempted, 0);
}

/// Rangers of Ithilien with no target still has the Ring tempt you.
#[test]
fn rangers_of_ithilien_tempt_without_a_target() {
    let s = resolve_top(&choose_targets(&rangers_enter(), P0, vec![]));
    assert_eq!(ring_bearers(&s, P0), vec![bf(&s, P0, &RANGERS_OF_ITHILIEN)]);
}

/// Saruman the White cast as the first spell: the next is the second, and
/// amasses Orcs 2; the third doesn't.
#[test]
fn saruman_the_white_amasses_at_the_second_spell() {
    let s = Scenario::new()
        .hand(P0, &[SARUMAN_THE_WHITE, BEAR_CUB, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &SARUMAN_THE_WHITE, vec![]);
    let s = cast(&s, P0, &BEAR_CUB, vec![], pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, army(&s, P0)), (2, 2));
    let third = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    assert_eq!(third.stack.len(), 1);
    // Ward {2}.
    let saruman = Target::Object(bf(&s, P0, &SARUMAN_THE_WHITE));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &SHOCK, vec![saruman], pool()));
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty());
}

/// Saruman's Trickery counters a spell and amasses Orcs 1, onto the Army you
/// already have.
#[test]
fn sarumans_trickery_counters_and_amasses() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            vanilla(
                "test-army",
                "Test Army",
                "{1}{B}",
                &["Zombie", "Army"],
                2,
                2,
            ),
        )
        .hand(P0, &[SARUMANS_TRICKERY])
        .hand(P1, &[DIVINATION])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SARUMANS_TRICKERY, vec![Target::Object(spell)]);
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_some());
    let army = army(&s, P0);
    assert_eq!(pt(&s, army), (3, 3));
    assert!(s.characteristics(army).unwrap().has_subtype("Zombie"));
}

/// Scroll of Isildur takes an artifact for as long as you control the Saga,
/// and the Ring tempts you.
#[test]
fn scroll_of_isildur_borrows_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[SCROLL_OF_ISILDUR])
        .card_in_hand(P0, removal())
        .mana(P0, ManaType::Blue, 3)
        .build();
    let stone = bf(&s, P1, &MIND_STONE);
    let s = play(&s, P0, &SCROLL_OF_ISILDUR, vec![]);
    let scroll = bf(&s, P0, &SCROLL_OF_ISILDUR);
    let on_stack = choose_targets(&s, P0, vec![Target::Object(stone)]);
    let s = resolve_top(&on_stack);
    assert_eq!(s.object(stone).unwrap().controller, P0);
    assert_eq!(s.player(P0).ring_tempted, 1);
    let destroy = |s: &GameState| {
        resolve_top(&cast_free(
            s,
            P0,
            "test-removal",
            vec![Target::Object(scroll)],
        ))
    };
    assert_eq!(destroy(&s).object(stone).unwrap().controller, P1);
    // The ruling: the Saga gone first, control doesn't change at all.
    let s = resolve_stack(&destroy(&on_stack));
    assert_eq!(s.object(stone).unwrap().controller, P1);
    assert_eq!(s.player(P0).ring_tempted, 1);
}

/// Scroll of Isildur at its draw step before chapter `chapter`, P1 having
/// two creatures; the chapter's targets are to choose.
fn scroll_chapter(chapter: u32, tapped: bool) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[SCROLL_OF_ISILDUR])
        .unknown_library(P0, 5);
    let s = if chapter > 2 {
        s.counters(
            P0,
            &SCROLL_OF_ISILDUR,
            CounterKind::Named("lore".to_string()),
            chapter - 2,
        )
    } else {
        s
    };
    let creatures = [GRIZZLY_BEARS, HILL_GIANT];
    let s = if tapped {
        s.battlefield_tapped(P0, &[BEAR_CUB])
            .battlefield_tapped(P1, &creatures)
            .battlefield_tapped(P1, &[FOREST])
            .battlefield(P1, &[GIANT_SPIDER])
    } else {
        s.battlefield(P1, &creatures)
    };
    advance_until(&s.build(), |s| {
        s.turn.step == Step::PrecombatMain && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Scroll of Isildur's second chapter taps up to two creatures and stuns
/// each; its third draws for the target opponent's tapped creatures.
#[test]
fn scroll_of_isildur_stuns_then_draws() {
    let s = scroll_chapter(2, false);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(giant)],
    ));
    for id in [bears, giant] {
        assert!(tapped(&s, id));
        assert_eq!(count(&s, id, "stun"), 1);
    }
    let s = scroll_chapter(3, true);
    let s = if trigger_targets(&s) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(hand_size(&resolve_top(&s), P0), 2);
}

/// Soothing of Sméagol returns a nontoken creature and tempts you.
#[test]
fn soothing_of_smeagol_returns_a_nontoken_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DECEIVE_THE_MESSENGER, SOOTHING_OF_SMEAGOL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &DECEIVE_THE_MESSENGER, vec![giant]);
    let token = Target::Object(army(&s, P0));
    assert!(try_cast(&s, P0, &SOOTHING_OF_SMEAGOL, vec![token], pool()).is_err());
    let s = play(&s, P0, &SOOTHING_OF_SMEAGOL, vec![giant]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(ring_bearers(&s, P0), vec![bears]);
}

/// Stern Scolding counters a creature spell with power or toughness 2 or
/// less: either is enough, 3/3 isn't, nor is a noncreature spell.
#[test]
fn stern_scolding_counters_small_creatures() {
    let can = |card: CardDefinition| {
        let id = card.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[STERN_SCOLDING])
            .card_in_hand(P1, card)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = cast(&s, P1, &id, vec![], pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        match try_cast(&s, P0, &STERN_SCOLDING, vec![Target::Object(spell)], pool()) {
            Ok(s) => {
                let s = resolve_top(&s);
                assert!(s.stack.is_empty() && s.find_in_graveyard(P1, &id).is_some());
                true
            }
            Err(_) => false,
        }
    };
    let creature = |p, t| vanilla("test-spell", "Test Spell", "{0}", &["Bear"], p, t);
    assert!(can(creature(2, 5)));
    assert!(can(creature(5, 2)));
    assert!(!can(creature(3, 3)));
    assert!(!can(scry_spell()));
}

/// Storm of Saruman copies the second spell each turn, the copy not
/// legendary; a creature spell's copy becomes a token.
#[test]
fn storm_of_saruman_copies_a_legendary_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_OF_SARUMAN])
        .hand(P0, &[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pool());
    assert_eq!(s.stack.len(), 1, "not the first spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![], pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "no legend rule: {:?}", s.pending);
    let hounds = with_subtype(&s, P0, "Dog");
    assert_eq!(hounds.len(), 2);
    let legendary = |id: &&ObjectId| {
        s.characteristics(**id)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    };
    assert_eq!(hounds.iter().filter(legendary).count(), 1);
}

/// Storm of Saruman's copy may get new targets.
#[test]
fn storm_of_saruman_copy_may_choose_new_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_OF_SARUMAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool());
    let s = resolve_top(&s);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.player(P1).life, 16, "the two cast");
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Storm of Saruman has ward {3}, and counts a spell cast before it (ruling).
#[test]
fn storm_of_saruman_has_ward_and_may_be_the_first_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_OF_SARUMAN])
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 5)
        .build();
    let storm = bf(&s, P0, &STORM_OF_SARUMAN);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &DISENCHANT, vec![Target::Object(storm)], pool());
    let s = resolve_top(&s);
    let paid = resolve_stack(&pay(&s, P1, Some(pool())));
    assert!(paid.find_in_graveyard(P0, &STORM_OF_SARUMAN).is_some());
    let unpaid = resolve_stack(&pay(&s, P1, None));
    assert!(unpaid.find_on_battlefield(P0, &STORM_OF_SARUMAN).is_some());

    let s = Scenario::new()
        .hand(P0, &[STORM_OF_SARUMAN, SHOCK])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &STORM_OF_SARUMAN, vec![]);
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool());
    assert_eq!(s.stack.len(), 2, "the second spell");
}

/// Surrounded by Orcs amasses 3, then mills the amassed Army's power, what
/// it already had included.
#[test]
fn surrounded_by_orcs_mills_the_armys_power() {
    let s = Scenario::new()
        .permanent(
            P0,
            vanilla("test-army", "Test Army", "{1}{B}", &["Orc", "Army"], 2, 2),
        )
        .hand(P0, &[SURROUNDED_BY_ORCS])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = play(&s, P0, &SURROUNDED_BY_ORCS, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, army(&s, P0)), (5, 5));
    assert_eq!(s.player(P1).graveyard.len(), 5);

    let s = Scenario::new()
        .hand(P0, &[SURROUNDED_BY_ORCS])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = play(&s, P0, &SURROUNDED_BY_ORCS, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Treason of Isengard puts an instant or sorcery card on top and amasses
/// Orcs 2; it can be cast without a target, but does nothing if its target
/// is illegal.
#[test]
fn treason_of_isengard_puts_a_card_on_top_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[TREASON_OF_ISENGARD])
        .graveyard(P0, &[OPT, GRIZZLY_BEARS])
        .card_in_hand(P1, grave_robber())
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let opt = Target::Object(s.find_in_graveyard(P0, &OPT).unwrap());
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    assert!(try_cast(&s, P0, &TREASON_OF_ISENGARD, vec![bears], pool()).is_err());
    let on_stack = cast(&s, P0, &TREASON_OF_ISENGARD, vec![opt], pool());
    let after = resolve_top(&on_stack);
    assert_eq!(
        after.player(P0).library.first().copied(),
        find_in_library(&after, P0, &OPT)
    );
    assert_eq!(pt(&after, army(&after, P0)), (2, 2));
    let after = play(&s, P0, &TREASON_OF_ISENGARD, vec![]);
    assert_eq!(pt(&after, army(&after, P0)), (2, 2));
    let s = act(&on_stack, GameAction::pass(P0));
    let s = resolve_stack(&cast_free(&s, P1, "test-grave-robber", vec![opt]));
    assert!(with_subtype(&s, P0, "Army").is_empty());
}

/// The Watcher in the Water enters tapped with nine stun counters, and makes
/// a Tentacle for each card drawn in an opponent's turn, not in yours.
#[test]
fn the_watcher_in_the_water_makes_tentacles_on_opponents_turns() {
    let s = Scenario::new()
        .hand(P0, &[THE_WATCHER_IN_THE_WATER, BIRTHDAY_ESCAPE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &THE_WATCHER_IN_THE_WATER, vec![]);
    let watcher = bf(&s, P0, &THE_WATCHER_IN_THE_WATER);
    assert!(tapped(&s, watcher));
    assert_eq!(count(&s, watcher, "stun"), 9);
    let s = play(&s, P0, &BIRTHDAY_ESCAPE, vec![]);
    assert!(s.stack.is_empty(), "your own turn");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_WATCHER_IN_THE_WATER])
        .card_in_hand(
            P0,
            free_instant("test-draw", "Test Draw", vec![], Effect::draw(2)),
        )
        .unknown_library(P0, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast_free(&s, P0, "test-draw", vec![]));
    let tentacles = with_subtype(&s, P0, "Tentacle");
    assert_eq!(tentacles.len(), 2);
    assert_eq!(pt(&s, tentacles[0]), (1, 1));
}

/// When a Tentacle dies, the Watcher can be both targets: a stun counter
/// comes off in place of untapping, then one goes on; without any it untaps.
/// Either target may be left out.
#[test]
fn the_watcher_in_the_water_untaps_when_a_tentacle_dies() {
    let dies = |stun: u32| {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[THE_WATCHER_IN_THE_WATER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .permanent(
                P0,
                vanilla("test-tentacle", "Tentacle", "{U}", &["Tentacle"], 1, 1),
            )
            .card_in_hand(P0, removal())
            .counters(
                P0,
                &THE_WATCHER_IN_THE_WATER,
                CounterKind::Named("stun".to_string()),
                stun,
            )
            .build();
        let tentacle = with_subtype(&s, P0, "Tentacle")[0];
        let s = cast_free(&s, P0, "test-removal", vec![Target::Object(tentacle)]);
        let s = resolve_top(&s);
        assert!(trigger_targets(&s), "{:?}", s.pending);
        s
    };
    let s = dies(3);
    let watcher = bf(&s, P0, &THE_WATCHER_IN_THE_WATER);
    let w = Target::Object(watcher);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let both = resolve_top(&choose_targets(&s, P0, vec![w, w]));
    assert!(tapped(&both, watcher));
    assert_eq!(count(&both, watcher, "stun"), 3, "one off, one on");
    let other = resolve_top(&choose_targets(&s, P0, vec![w, Target::Object(bears)]));
    assert_eq!(count(&other, watcher, "stun"), 2);
    assert_eq!(count(&other, bears, "stun"), 1);
    let second = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Unchosen, Target::Object(bears)],
    ));
    assert_eq!(count(&second, watcher, "stun"), 3);
    assert_eq!(count(&second, bears, "stun"), 1);

    let s = dies(0);
    let watcher = bf(&s, P0, &THE_WATCHER_IN_THE_WATER);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(watcher)]));
    assert!(!tapped(&s, watcher));
}

/// Rule 122.5: a moved counter is removed from the permanent it was on.
#[test]
fn moving_counters_removes_them() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTEAN_HYDRA, GRIZZLY_BEARS])
        .counters(P0, &PROTEAN_HYDRA, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[FATE_TRANSFER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let hydra = Target::Object(bf(&s, P0, &PROTEAN_HYDRA));
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &FATE_TRANSFER, vec![hydra, bears]);
    // "Whenever a +1/+1 counter is removed from this creature": twice.
    assert!(!s.stack.is_empty());
}

/// The first ability: one counter of each kind Goldberry lacks, removed
/// from the other permanent.
#[test]
fn goldberry_takes_a_counter_of_each_new_kind() {
    let charge = || CounterKind::Named("charge".to_string());
    let s = Scenario::new()
        .battlefield(P0, &[GOLDBERRY_RIVER_DAUGHTER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, charge(), 3)
        .counters(P0, &GOLDBERRY_RIVER_DAUGHTER, charge(), 1)
        .build();
    let goldberry = bf(&s, P0, &GOLDBERRY_RIVER_DAUGHTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let fragment = "Move a counter of each kind";
    for wrong in [goldberry, bf(&s, P1, &HILL_GIANT)] {
        let wrong = vec![Target::Object(wrong)];
        assert!(use_ability(&s, P0, &GOLDBERRY_RIVER_DAUGHTER, fragment, wrong).is_err());
    }
    let s = use_ability(
        &s,
        P0,
        &GOLDBERRY_RIVER_DAUGHTER,
        fragment,
        vec![Target::Object(bears)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!((plus_ones(&s, goldberry), plus_ones(&s, bears)), (1, 1));
    assert_eq!(
        (count(&s, goldberry, "charge"), count(&s, bears, "charge")),
        (1, 3)
    );
}

/// The second: any number of her counters, at least one, and a card only if
/// one moved.
#[test]
fn goldberry_gives_counters_and_draws() {
    let start = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[GOLDBERRY_RIVER_DAUGHTER, GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 1);
        let s = if counters > 0 {
            s.counters(
                P0,
                &GOLDBERRY_RIVER_DAUGHTER,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .counters(
                P0,
                &GOLDBERRY_RIVER_DAUGHTER,
                CounterKind::Named("charge".to_string()),
                1,
            )
        } else {
            s
        };
        let s = s.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        resolve_top(
            &use_ability(
                &s,
                P0,
                &GOLDBERRY_RIVER_DAUGHTER,
                "Move one or more counters",
                vec![Target::Object(bears)],
            )
            .unwrap(),
        )
    };
    let s = start(0);
    assert!(s.pending.is_none());
    assert_eq!(hand_size(&s, P0), 0);

    let s = start(2);
    let labels = queries::choice_labels(&s);
    // 0-2 of one kind and 0-1 of the other, but not none at all.
    assert_eq!(labels.len(), 5, "{labels:?}");
    let two = labels
        .iter()
        .position(|l| l == "Move 2 +1/+1 counters")
        .unwrap_or_else(|| panic!("{labels:?}"));
    let s = option(&s, P0, two);
    let goldberry = bf(&s, P0, &GOLDBERRY_RIVER_DAUGHTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((plus_ones(&s, goldberry), plus_ones(&s, bears)), (0, 2));
    assert_eq!(count(&s, goldberry, "charge"), 1);
    assert_eq!(hand_size(&s, P0), 1);
}
