//! Behaviour tests for the multicolor Tarkir: Dragonstorm (TDM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn wbg(s: Scenario, generic: u32) -> Scenario {
    s.mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, generic)
}

/// Perennation: the permanent card comes back with a hexproof counter and
/// an indestructible counter, and so has both keywords.
#[test]
fn perennation() {
    let s = wbg(Scenario::new(), 3)
        .hand(P0, &[PERENNATION])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERENNATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let o = s.object(angel).unwrap();
    assert_eq!(o.counter(&CounterKind::Named("hexproof".into())), 1);
    assert_eq!(o.counter(&CounterKind::Named("indestructible".into())), 1);
    assert!(s.has_keyword(angel, Keyword::Hexproof));
    assert!(s.has_keyword(angel, Keyword::Indestructible));
}

/// Stalwart Successor: the first counters put on a creature you control
/// this turn get it another +1/+1 counter, once even when they come as two
/// events (Invigorating Surge's counter, then the doubling); the next
/// counters on it that turn don't, nor do counters on an opponent's
/// creature.
#[test]
fn stalwart_successor() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .battlefield(P0, &[STALWART_SUCCESSOR, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INVIGORATING_SURGE, SNAKESKIN_VEIL, SNAKESKIN_VEIL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plus = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVIGORATING_SURGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "one trigger for the two counter events");
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bear), 3, "1, doubled to 2, plus the trigger's");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAKESKIN_VEIL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "not the first time this turn");
    assert_eq!(plus(&s, bear), 4);

    // An opponent's creature doesn't count.
    let s = Scenario::new()
        .mana(P1, ManaType::Green, 1)
        .active_player(P1)
        .battlefield(P0, &[STALWART_SUCCESSOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SNAKESKIN_VEIL])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SNAKESKIN_VEIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

fn dragon(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, cost, &["Dragon"], 2, 2)
}

/// Call the Spirit Dragons at the beginning of P0's upkeep, with these
/// permanents.
fn spirit_dragons_upkeep(dragons: Vec<CardDefinition>) -> GameState {
    let mut sc = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CALL_THE_SPIRIT_DRAGONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    for d in dragons {
        sc = sc.permanent(P0, d);
    }
    let s = advance_until(&sc.build(), |s| {
        s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    resolve_top(&s)
}

/// Call the Spirit Dragons: Dragons you control have indestructible; one
/// Dragon of each color gets a +1/+1 counter, and five different Dragons
/// win the game.
#[test]
fn call_the_spirit_dragons_wins_with_five_dragons() {
    let s = spirit_dragons_upkeep(vec![
        dragon("W Dragon", "{W}"),
        dragon("U Dragon", "{U}"),
        dragon("B Dragon", "{B}"),
        dragon("R Dragon", "{R}"),
        dragon("G Dragon", "{G}"),
    ]);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

/// A white-blue Dragon chosen for both colors gets two counters but is one
/// Dragon: four Dragons, no win. Non-Dragons get nothing.
#[test]
fn call_the_spirit_dragons_counts_different_dragons() {
    let s = spirit_dragons_upkeep(vec![
        dragon("WU Dragon", "{W}{U}"),
        dragon("B Dragon", "{B}"),
        dragon("R Dragon", "{R}"),
        dragon("G Dragon", "{G}"),
    ]);
    assert_eq!(s.status, GameStatus::InProgress);
    let wu = s.find_on_battlefield_named(P0, "WU Dragon").unwrap();
    assert_eq!(
        s.object(wu).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(s.has_keyword(wu, Keyword::Indestructible));
    let b = s.find_on_battlefield_named(P0, "B Dragon").unwrap();
    assert_eq!(
        s.object(b).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Roar of Endless Song I: a 5/5 Elephant as it enters.
#[test]
fn roar_of_endless_song_makes_an_elephant() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[ROAR_OF_ENDLESS_SONG])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ROAR_OF_ENDLESS_SONG,
        vec![],
        Payment::from_pool(),
    )));
    let elephants: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Elephant Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(elephants.len(), 1);
    assert_eq!(
        (s.power(elephants[0]), s.toughness(elephants[0])),
        (Some(5), Some(5))
    );
}

/// Roar of Endless Song III: each creature you control doubles its own
/// power and toughness; the opponent's doesn't.
#[test]
fn roar_of_endless_song_doubles_each_creature() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[ROAR_OF_ENDLESS_SONG, SAVANNAH_LIONS, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &ROAR_OF_ENDLESS_SONG, CounterKind::lore(), 1)
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    let lions = g.bf(P0, &SAVANNAH_LIONS);
    let angel = g.bf(P0, &SERRA_ANGEL);
    let bears = g.bf(P1, &GRIZZLY_BEARS);
    let s = &g.s;
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(2)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(8), Some(8)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert!(s.find_on_battlefield(P0, &ROAR_OF_ENDLESS_SONG).is_none());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A creature with the given stats, for positions that need a size no
/// printed card gives.
fn test_creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-tdm-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

fn named_on_battlefield(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(p, name)
        .unwrap_or_else(|| panic!("{name} not on {p}'s battlefield"))
}

/// A scenario with P0 holding this much coloured mana.
fn colours(r: u32, w: u32, b: u32, g: u32, u: u32) -> Scenario {
    Scenario::new()
        .mana(P0, ManaType::Red, r)
        .mana(P0, ManaType::White, w)
        .mana(P0, ManaType::Black, b)
        .mana(P0, ManaType::Green, g)
        .mana(P0, ManaType::Blue, u)
}

/// Auroral Procession: "Return target card from your graveyard to your
/// hand."
#[test]
fn auroral_procession_returns_a_card_from_your_graveyard() {
    let s = colours(0, 0, 0, 1, 1)
        .hand(P0, &[AURORAL_PROCESSION])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    // The opponent's graveyard isn't "your graveyard".
    assert!(
        try_cast(
            &s,
            P0,
            &AURORAL_PROCESSION,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURORAL_PROCESSION,
        vec![obj(mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Defibrillating Current: "... deals 4 damage to target creature or
/// planeswalker and you gain 2 life."
#[test]
fn defibrillating_current_damages_a_creature_and_gains_life() {
    let s = colours(1, 1, 1, 0, 0)
        .hand(P0, &[DEFIBRILLATING_CURRENT])
        .permanent(P1, test_creature("Big", 1, 5))
        .permanent(P1, test_creature("Small", 1, 4))
        .build();
    let big = named_on_battlefield(&s, P1, "Big");
    let small = named_on_battlefield(&s, P1, "Small");
    // Not a player.
    assert!(
        try_cast(
            &s,
            P0,
            &DEFIBRILLATING_CURRENT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &DEFIBRILLATING_CURRENT,
        vec![obj(small)],
        Payment::from_pool(),
    ));
    assert!(after.find_in_graveyard_named(P1, "Small").is_some());
    assert_eq!(after.player(P0).life, 22);
    let after = resolve_top(&cast(
        &s,
        P0,
        &DEFIBRILLATING_CURRENT,
        vec![obj(big)],
        Payment::from_pool(),
    ));
    assert_eq!(after.object(big).unwrap().damage, 4);
    assert!(after.find_on_battlefield_named(P1, "Big").is_some());
}

/// Defibrillating Current's hybrid {2/R}{2/W}{2/B} can be paid with six
/// generic mana.
#[test]
fn defibrillating_current_can_be_paid_with_six_generic_mana() {
    let s = Scenario::new()
        .hand(P0, &[DEFIBRILLATING_CURRENT])
        .permanent(P1, test_creature("Small", 1, 4))
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let small = named_on_battlefield(&s, P1, "Small");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFIBRILLATING_CURRENT,
        vec![obj(small)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard_named(P1, "Small").is_some());
}

/// Frontline Rush: "Choose one — • Create two 1/1 red Goblin creature
/// tokens. • Target creature gets +X/+X until end of turn, where X is the
/// number of creatures you control."
#[test]
fn frontline_rush_makes_two_goblins() {
    let s = colours(1, 1, 0, 0, 0).hand(P0, &[FRONTLINE_RUSH]).build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &FRONTLINE_RUSH,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let goblins: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(goblins.len(), 2);
    assert!(
        goblins
            .iter()
            .all(|g| (s.power(*g), s.toughness(*g)) == (Some(1), Some(1)))
    );
}

#[test]
fn frontline_rush_pumps_by_the_number_of_creatures_you_control() {
    let s = colours(1, 1, 0, 0, 0)
        .hand(P0, &[FRONTLINE_RUSH])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    // Targets any creature; X counts only the caster's creatures.
    let on_theirs = resolve_top(&cast_mode(
        &s,
        P0,
        &FRONTLINE_RUSH,
        vec![obj(theirs)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(on_theirs.power(theirs), Some(4));
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &FRONTLINE_RUSH,
        vec![obj(mine)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(
        (after.power(mine), after.toughness(mine)),
        (Some(4), Some(4))
    );
}

/// Death Begets Life: "Destroy all creatures and enchantments. Draw a card
/// for each permanent destroyed this way."
#[test]
fn death_begets_life_destroys_creatures_and_enchantments_and_draws() {
    let s = colours(0, 0, 1, 1, 1)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[DEATH_BEGETS_LIFE])
        .battlefield(P0, &[BEAR_CUB, FOREST, CITADEL_SIEGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            test_creature("Immortal", 1, 1).with_keywords(&[Keyword::Indestructible]),
        )
        .unknown_library(P0, 10)
        .build();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATH_BEGETS_LIFE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &CITADEL_SIEGE).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    assert!(
        s.find_on_battlefield_named(P1, "Immortal").is_some(),
        "indestructible"
    );
    // Three permanents were destroyed (the indestructible one wasn't);
    // the spell left the hand.
    assert_eq!(s.player(P0).hand.len(), hand_before - 1 + 3);
}

/// Cori Mountain Stalwart: "Flurry — Whenever you cast your second spell
/// each turn, this creature deals 2 damage to each opponent and you gain 2
/// life."
#[test]
fn cori_mountain_stalwart_triggers_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CORI_MOUNTAIN_STALWART])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for the first spell");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "two spells and the flurry trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "no trigger for the third spell");
}

/// Armament Dragon: "Flying. When this creature enters, distribute three
/// +1/+1 counters among one, two, or three target creatures you control."
#[test]
fn armament_dragon_distributes_three_counters() {
    let s = colours(0, 1, 1, 1, 0)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[ARMAMENT_DRAGON])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARMAMENT_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    // Two counters on one creature, one on another.
    let s = choose_targets(&s, P0, vec![obj(cub), obj(cub), obj(bears)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bf(&s, P0, &ARMAMENT_DRAGON), Keyword::Flying));
}

#[test]
fn armament_dragon_cannot_put_counters_on_an_opponents_creature() {
    let s = colours(0, 1, 1, 1, 0)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[ARMAMENT_DRAGON])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARMAMENT_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = bf(&s, P0, &ARMAMENT_DRAGON);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(giant), obj(giant), obj(giant)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose_targets(&s, P0, vec![obj(dragon), obj(dragon), obj(dragon)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, dragon), 3);
}

/// Betor, Kin to All: P0's Betor and a second, tapped creature of the given
/// toughness in the postcombat main phase; advance to the end step and let
/// the trigger resolve (if there is one).
fn betor_end_step(other_toughness: i32) -> GameState {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield_tapped(P0, &[BETOR_KIN_TO_ALL])
        .permanent_tapped(P0, test_creature("Wall", 0, other_toughness))
        .library(P0, &[FOREST, FOREST])
        .life(P1, 15)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

/// Betor, Kin to All: "At the beginning of your end step, if creatures you
/// control have total toughness 10 or greater, draw a card."
#[test]
fn betor_draws_only_with_total_toughness_ten() {
    // Betor is 5/7: 7 alone isn't enough.
    let s = betor_end_step(0);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = betor_end_step(3);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Below 20: nothing untaps, the opponent keeps their life.
    let betor = bf(&s, P0, &BETOR_KIN_TO_ALL);
    assert!(s.object(betor).unwrap().tapped);
    assert_eq!(s.player(P1).life, 15);
}

/// "Then if creatures you control have total toughness 20 or greater,
/// untap each creature you control."
#[test]
fn betor_untaps_your_creatures_at_total_toughness_twenty() {
    let s = betor_end_step(13);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.permanents()
            .filter(|o| o.controller == P0)
            .all(|o| !o.tapped)
    );
    assert_eq!(s.player(P1).life, 15);
}

/// "Then if creatures you control have total toughness 40 or greater, each
/// opponent loses half their life, rounded up."
#[test]
fn betor_makes_each_opponent_lose_half_their_life_at_total_toughness_forty() {
    let s = betor_end_step(33);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.permanents()
            .filter(|o| o.controller == P0)
            .all(|o| !o.tapped)
    );
    // Half of 15, rounded up, is 8.
    assert_eq!(s.player(P1).life, 7);
}

/// Dragonback Assault: "When this enchantment enters, it deals 3 damage to
/// each creature and each planeswalker."
#[test]
fn dragonback_assault_damages_creatures_and_planeswalkers_but_not_players() {
    let s = colours(1, 0, 0, 1, 1)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[DRAGONBACK_ASSAULT])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, test_creature("Wall", 0, 4))
        .battlefield(P1, &[AJANI_OUTLAND_CHAPERONE])
        .counters(P1, &AJANI_OUTLAND_CHAPERONE, CounterKind::Loyalty, 2)
        .build();
    let ajani = bf(&s, P1, &AJANI_OUTLAND_CHAPERONE);
    let wall = named_on_battlefield(&s, P1, "Wall");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONBACK_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(wall).unwrap().damage, 3);
    assert_eq!(s.object(ajani).unwrap().counter(&CounterKind::Loyalty), 2);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// "Landfall — Whenever a land you control enters, create a 4/4 red Dragon
/// creature token with flying."
#[test]
fn dragonback_assault_makes_a_dragon_for_your_lands_only() {
    // The opponent's land entering does nothing.
    let s0 = Scenario::new()
        .battlefield(P0, &[DRAGONBACK_ASSAULT])
        .hand(P1, &[FOREST])
        .active_player(P1)
        .build();
    let s0 = play_land(&s0, P1, &FOREST);
    assert!(s0.stack.is_empty());
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBACK_ASSAULT])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let dragon = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Dragon Token")
        .map(|o| o.id)
        .expect("a Dragon token");
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

/// Gurmag Nightwatch: "When this creature enters, look at the top three
/// cards of your library. You may put one of those cards back on top of your
/// library. Put the rest into your graveyard."
#[test]
fn gurmag_nightwatch_keeps_one_of_the_top_three_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[GURMAG_NIGHTWATCH])
        .mana(P0, ManaType::Colorless, 6)
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GURMAG_NIGHTWATCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(find_in_library(&s, P0, &ISLAND).is_some());
    assert!(find_in_library(&s, P0, &SWAMP).is_some(), "the fourth card");
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_none());
}

#[test]
fn gurmag_nightwatch_may_put_all_three_into_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GURMAG_NIGHTWATCH])
        .mana(P0, ManaType::Colorless, 6)
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GURMAG_NIGHTWATCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Dragonclaw Strike: "Double the power and toughness of target creature you
/// control until end of turn. Then it fights up to one target creature an
/// opponent controls."
#[test]
fn dragonclaw_strike_doubles_then_fights() {
    let s = colours(1, 0, 0, 1, 1)
        .hand(P0, &[DRAGONCLAW_STRIKE])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, test_creature("Wall", 1, 3))
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let wall = named_on_battlefield(&s, P1, "Wall");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONCLAW_STRIKE,
        vec![obj(cub), obj(wall)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(
        s.find_in_graveyard_named(P1, "Wall").is_some(),
        "4 damage from the doubled power kills the 1/3"
    );
    assert_eq!(s.object(cub).unwrap().damage, 1);
}

#[test]
fn dragonclaw_strike_doubles_without_a_fight_target() {
    let s = colours(1, 0, 0, 1, 1)
        .hand(P0, &[DRAGONCLAW_STRIKE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    // The fight target must be an opponent's creature.
    let own = test_creature("Own", 1, 1);
    let bad = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[DRAGONCLAW_STRIKE])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, own)
        .build();
    let own_id = named_on_battlefield(&bad, P0, "Own");
    assert!(
        try_cast(
            &bad,
            P0,
            &DRAGONCLAW_STRIKE,
            vec![obj(bf(&bad, P0, &BEAR_CUB)), obj(own_id)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONCLAW_STRIKE,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert_eq!(s.object(theirs).unwrap().damage, 0, "no fight");
    // It must be a creature you control that is doubled.
    let s2 = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[DRAGONCLAW_STRIKE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert!(
        try_cast(
            &s2,
            P0,
            &DRAGONCLAW_STRIKE,
            vec![obj(bf(&s2, P1, &BEAR_CUB))],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Effortless Master: "This creature enters with two +1/+1 counters on it if
/// you've cast two or more spells this turn."
#[test]
fn effortless_master_enters_with_counters_after_a_second_spell() {
    let position = |hand: &[OracleId]| {
        Scenario::new()
            .hand(P0, hand)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position(&[EFFORTLESS_MASTER]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EFFORTLESS_MASTER,
        vec![],
        Payment::from_pool(),
    ));
    let master = bf(&s, P0, &EFFORTLESS_MASTER);
    assert_eq!(plus_counters(&s, master), 0);
    assert_eq!((s.power(master), s.toughness(master)), (Some(4), Some(3)));

    let s = position(&[SHOCK, EFFORTLESS_MASTER]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EFFORTLESS_MASTER,
        vec![],
        Payment::from_pool(),
    ));
    let master = bf(&s, P0, &EFFORTLESS_MASTER);
    assert_eq!(plus_counters(&s, master), 2);
    assert_eq!((s.power(master), s.toughness(master)), (Some(6), Some(5)));
    assert!(s.has_keyword(master, Keyword::Vigilance));
    assert!(s.has_keyword(master, Keyword::Menace));
}

/// Eshki Dragonclaw: "At the beginning of combat on your turn, if you've cast
/// both a creature spell and a noncreature spell this turn, draw a card and
/// put two +1/+1 counters on Eshki Dragonclaw."
#[test]
fn eshki_dragonclaw_needs_both_a_creature_and_a_noncreature_spell() {
    let position = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ESHKI_DRAGONCLAW])
            .hand(P0, hand)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .library(P0, &[FOREST, FOREST])
            .build()
    };
    let to_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        })
    };
    let cast_all = |mut s: GameState, cards: &[OracleId]| {
        for c in cards {
            let targets = if *c == SHOCK {
                vec![Target::Player(P1)]
            } else {
                vec![]
            };
            s = resolve_top(&cast(&s, P0, c, targets, Payment::from_pool()));
        }
        s
    };
    // Both kinds: it triggers.
    let s = cast_all(position(&[BEAR_CUB, SHOCK]), &[BEAR_CUB, SHOCK]);
    let eshki = bf(&s, P0, &ESHKI_DRAGONCLAW);
    let s = to_combat(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, eshki), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Only a creature spell: no trigger.
    let s = cast_all(position(&[BEAR_CUB]), &[BEAR_CUB]);
    let s = to_combat(&s);
    assert!(s.stack.is_empty());
    // Only a noncreature spell: no trigger.
    let s = cast_all(position(&[SHOCK]), &[SHOCK]);
    let s = to_combat(&s);
    assert!(s.stack.is_empty());
    // Keywords.
    assert!(s.has_keyword(eshki_id(&s), Keyword::Trample));
}

fn eshki_id(s: &GameState) -> ObjectId {
    bf(s, P0, &ESHKI_DRAGONCLAW)
}

/// Felothar, Dawn of the Abzan: "Trample. Whenever Felothar enters or
/// attacks, you may sacrifice a nonland permanent. When you do, put a +1/+1
/// counter on each creature you control."
#[test]
fn felothar_sacrifices_a_nonland_permanent_on_entering_for_counters() {
    let s = colours(0, 1, 1, 1, 0)
        .hand(P0, &[FELOTHAR_DAWN_OF_THE_ABZAN])
        .battlefield(P0, &[BEAR_CUB, CITADEL_SIEGE, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let siege = bf(&s, P0, &CITADEL_SIEGE);
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FELOTHAR_DAWN_OF_THE_ABZAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // A land isn't a legal sacrifice.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![siege]);
    assert!(s.find_in_graveyard(P0, &CITADEL_SIEGE).is_some());
    // The reflexive trigger.
    let s = resolve_top(&s);
    let felothar = bf(&s, P0, &FELOTHAR_DAWN_OF_THE_ABZAN);
    assert_eq!(plus_counters(&s, felothar), 1);
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(
        plus_counters(&s, bf(&s, P1, &GRIZZLY_BEARS)),
        0,
        "only your creatures"
    );
}

#[test]
fn felothar_may_decline_to_sacrifice() {
    let s = colours(0, 1, 1, 1, 0)
        .hand(P0, &[FELOTHAR_DAWN_OF_THE_ABZAN])
        .battlefield(P0, &[BEAR_CUB, CITADEL_SIEGE])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FELOTHAR_DAWN_OF_THE_ABZAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &CITADEL_SIEGE).is_some());
    assert_eq!(plus_counters(&s, cub), 0);
}

#[test]
fn felothar_triggers_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[FELOTHAR_DAWN_OF_THE_ABZAN, BEAR_CUB])
        .build();
    let felothar = bf(&s, P0, &FELOTHAR_DAWN_OF_THE_ABZAN);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[felothar], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Sacrifice the other creature (a nonland permanent).
    let s = choose(&s, P0, vec![cub]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, felothar), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Fangkeeper's Familiar: "Flash. When this creature enters, choose one —
/// • You gain 3 life and surveil 3. • Destroy target enchantment. • Counter
/// target creature spell."
#[test]
fn fangkeepers_familiar_gains_life_and_surveils() {
    let s = colours(0, 0, 1, 1, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FANGKEEPERS_FAMILIAR])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANGKEEPERS_FAMILIAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // Surveil 3: put the top card into the graveyard.
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn fangkeepers_familiar_destroys_an_enchantment() {
    let s = colours(0, 0, 1, 1, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FANGKEEPERS_FAMILIAR])
        .battlefield(P1, &[CITADEL_SIEGE, BEAR_CUB])
        .build();
    let siege = bf(&s, P1, &CITADEL_SIEGE);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANGKEEPERS_FAMILIAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Only an enchantment is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(siege)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &CITADEL_SIEGE).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn fangkeepers_familiar_counters_a_creature_spell_with_flash() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, OPT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[FANGKEEPERS_FAMILIAR])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    // Flash: cast in response on the opponent's turn.
    let s = cast(&s, P1, &FANGKEEPERS_FAMILIAR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P1, 2);
    let s = choose_targets(&s, P1, vec![obj(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &FANGKEEPERS_FAMILIAR).is_some());
}

#[test]
fn fangkeepers_familiar_cannot_counter_a_noncreature_spell() {
    let s = Scenario::new()
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[FANGKEEPERS_FAMILIAR])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &FANGKEEPERS_FAMILIAR,
        vec![],
        Payment::from_pool(),
    ));
    // With no creature spell to counter (and no enchantment), the third mode
    // can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P1,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = opt;
}

/// Flamehold Grappler: "First strike. When this creature enters, copy the
/// next spell you cast this turn when you cast it. You may choose new
/// targets for the copy."
#[test]
fn flamehold_grappler_copies_only_the_next_spell() {
    let s = colours(1, 1, 0, 0, 1)
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[FLAMEHOLD_GRAPPLER, SHOCK, SHOCK])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAMEHOLD_GRAPPLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.has_keyword(bf(&s, P0, &FLAMEHOLD_GRAPPLER), Keyword::FirstStrike));
    // The next spell: Shock to the opponent's face; its copy goes on the
    // stack above it.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Keep the same target for the copy.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16, "the Shock and its copy");
    // A later spell isn't copied.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn flamehold_grappler_copy_may_choose_new_targets() {
    let s = colours(1, 1, 0, 0, 1)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[FLAMEHOLD_GRAPPLER, SHOCK])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAMEHOLD_GRAPPLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The copy goes at the controller of the Grappler instead.
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

/// All-Out Assault: "Creatures you control get +1/+1 and have deathtouch."
#[test]
fn all_out_assault_pumps_and_grants_deathtouch_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ALL_OUT_ASSAULT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Deathtouch));
}

/// The steps with priority or a decision from `s` to the end step.
fn steps_to_end(s: &GameState) -> Vec<Step> {
    let seen = std::cell::RefCell::new(vec![]);
    advance_until(s, |s| {
        let mut seen = seen.borrow_mut();
        if seen.last() != Some(&s.turn.step) {
            seen.push(s.turn.step);
        }
        s.turn.step == Step::End
    });
    seen.into_inner()
}

/// "When this enchantment enters, if it's your main phase, there is an
/// additional combat phase after this phase followed by an additional main
/// phase."
#[test]
fn all_out_assault_adds_a_combat_and_a_main_phase() {
    let combat = [
        Step::BeginningOfCombat,
        Step::DeclareAttackers,
        Step::EndOfCombat,
    ];
    for main in [Step::PrecombatMain, Step::PostcombatMain] {
        let s = colours(1, 1, 1, 0, 0)
            .mana(P0, ManaType::Colorless, 2)
            .step(main)
            .hand(P0, &[ALL_OUT_ASSAULT])
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ALL_OUT_ASSAULT,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let mut expected = vec![main];
        expected.extend(combat);
        expected.push(Step::PostcombatMain);
        if main == Step::PrecombatMain {
            expected.extend(combat);
            expected.push(Step::PostcombatMain);
        }
        expected.push(Step::End);
        assert_eq!(steps_to_end(&s), expected, "cast in {main:?}");
    }
}

/// "When you next attack this turn, untap each creature you control."
#[test]
fn all_out_assault_untaps_your_creatures_when_you_next_attack() {
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[ALL_OUT_ASSAULT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALL_OUT_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    assert!(s.object(cub).unwrap().tapped);
    // The delayed trigger from the attack.
    let s = resolve_top(&s);
    assert!(!s.object(cub).unwrap().tapped, "the attacker untaps too");
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped, "only your creatures");
}

/// Awaken the Honored Dead: "I — Destroy target nonland permanent."
#[test]
fn awaken_the_honored_dead_chapter_one_destroys_a_nonland_permanent() {
    let s = colours(0, 0, 1, 1, 1)
        .hand(P0, &[AWAKEN_THE_HONORED_DEAD])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWAKEN_THE_HONORED_DEAD,
        vec![],
        Payment::from_pool(),
    ));
    // Not a land.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// The saga on its way to chapter `chapter`: it has `chapter - 1` lore
/// counters, and the game runs from the draw step to the precombat main
/// phase, where the next one is added.
fn awaken_at_chapter(chapter: u32, graveyard: &[OracleId], hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[AWAKEN_THE_HONORED_DEAD])
        .counters(
            P0,
            &AWAKEN_THE_HONORED_DEAD,
            CounterKind::lore(),
            chapter - 2,
        )
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN])
        .graveyard(P0, graveyard)
        .hand(P0, hand)
        .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    })
}

/// "II — Mill three cards."
#[test]
fn awaken_the_honored_dead_chapter_two_mills_three() {
    let s = awaken_at_chapter(2, &[], &[]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "III — You may discard a card. When you do, return target creature or
/// land card from your graveyard to your hand."
#[test]
fn awaken_the_honored_dead_chapter_three_discards_to_return_a_card() {
    let s = awaken_at_chapter(3, &[BEAR_CUB, CITADEL_SIEGE], &[SHOCK]);
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    let siege = s.find_in_graveyard(P0, &CITADEL_SIEGE).unwrap();
    // The reflexive trigger takes a creature or land card only.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(siege)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn awaken_the_honored_dead_chapter_three_declined_returns_nothing() {
    let s = awaken_at_chapter(3, &[BEAR_CUB], &[SHOCK]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Barrensteppe Siege (Abzan): "At the beginning of your end step, put a
/// +1/+1 counter on each creature you control."
#[test]
fn barrensteppe_siege_abzan_puts_counters_on_your_creatures() {
    let s = colours(0, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[BARRENSTEPPE_SIEGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRENSTEPPE_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

/// Barrensteppe Siege (Mardu): "At the beginning of your end step, if a
/// creature died under your control this turn, each opponent sacrifices a
/// creature of their choice."
#[test]
fn barrensteppe_siege_mardu_punishes_when_your_creature_died() {
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[BARRENSTEPPE_SIEGE, SHOCK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRENSTEPPE_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Shock your own creature.
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(cub)], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn barrensteppe_siege_mardu_does_nothing_when_only_their_creature_died() {
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[BARRENSTEPPE_SIEGE, SHOCK])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRENSTEPPE_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "no trigger");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Frostcliff Siege (Jeskai): "Whenever one or more creatures you control
/// deal combat damage to a player, draw a card."
#[test]
fn frostcliff_siege_jeskai_draws_when_your_creatures_hit_a_player() {
    let s = colours(1, 0, 0, 0, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FROSTCLIFF_SIEGE])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROSTCLIFF_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = hit_unblocked(&s, cub);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Jeskai gives no +1/+0.
    assert_eq!(s.power(cub), Some(2));
}

/// Frostcliff Siege (Temur): "Creatures you control get +1/+0 and have
/// trample and haste."
#[test]
fn frostcliff_siege_temur_pumps_and_grants_trample_and_haste() {
    let s = colours(1, 0, 0, 0, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FROSTCLIFF_SIEGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROSTCLIFF_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    // No card draw.
    let s = hit_unblocked(&s, cub);
    assert!(s.stack.is_empty());
}

/// Glacierwood Siege (Temur): "Whenever you cast an instant or sorcery
/// spell, target player mills four cards."
#[test]
fn glacierwood_siege_temur_mills_four_when_you_cast_an_instant_or_sorcery() {
    let s = colours(1, 0, 0, 1, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[GLACIERWOOD_SIEGE, SHOCK])
        .library(P1, &[FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIERWOOD_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 1);
    // The lands of the graveyard aren't playable under Temur.
    let s2 = Scenario::new()
        .battlefield(P0, &[GLACIERWOOD_SIEGE])
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s2.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s2,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Glacierwood Siege (Sultai): "You may play lands from your graveyard."
#[test]
fn glacierwood_siege_sultai_plays_lands_from_the_graveyard() {
    let s = colours(0, 0, 0, 1, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[GLACIERWOOD_SIEGE])
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIERWOOD_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // No mill trigger under Sultai.
    assert!(s.stack.is_empty());
}

/// Songcrafter Mage: as it enters, a Lightning Bolt in its controller's
/// graveyard gains harmonize with its mana cost {R} until end of turn; cast
/// that way it's exiled. Without the grant it can't be cast from there.
#[test]
fn songcrafter_mage_grants_harmonize_for_the_mana_cost() {
    let s = Scenario::new()
        .hand(P0, &[SONGCRAFTER_MAGE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let harmonize = Payment {
        alternative: Some(AlternativeCost::Harmonize),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], harmonize.clone()).is_err(),
        "no harmonize yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONGCRAFTER_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    // The enters trigger targets the only instant or sorcery card there.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bolt)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SONGCRAFTER_MAGE).is_some());
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], harmonize).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Zurgo, Thunder's Decree ------------------------------------------------

/// The Warrior tokens P0 controls.
fn zurgo_warriors(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Mobilize 2; during your end step, Warrior tokens can't be sacrificed,
/// so mobilize's own sacrifice leaves them.
#[test]
fn zurgo_keeps_his_mobilized_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGO_THUNDERS_DECREE])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let zurgo = s.find_on_battlefield(P0, &ZURGO_THUNDERS_DECREE).unwrap();
    let s = settle(&attack(&s, P0, &[zurgo], P1));
    let tokens = zurgo_warriors(&s);
    assert_eq!(tokens.len(), 2);
    // Outside the end step they can be sacrificed.
    assert!(tokens.iter().all(|t| !s.cant_be_sacrificed(*t)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert!(tokens.iter().all(|t| s.cant_be_sacrificed(*t)));
    // Zurgo is a Warrior, but not a token.
    assert!(!s.cant_be_sacrificed(zurgo));
    let s = settle(&s);
    assert_eq!(zurgo_warriors(&s), tokens, "they stay");
}

/// Without Zurgo, mobilized Warriors are sacrificed as usual; and on an
/// opponent's end step Zurgo doesn't protect them.
#[test]
fn zurgo_protects_only_during_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGO_THUNDERS_DECREE, DRAGONBACK_LANCER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let lancer = s.find_on_battlefield(P0, &DRAGONBACK_LANCER).unwrap();
    let s = settle(&attack(&s, P0, &[lancer], P1));
    let tokens = zurgo_warriors(&s);
    assert_eq!(tokens.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(zurgo_warriors(&s), tokens, "kept through P0's end step");
    // P1's turn: the token isn't protected on their end step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(!s.cant_be_sacrificed(tokens[0]));
}

/// Reputable Merchant: "When this creature enters or dies, put a +1/+1
/// counter on target creature you control." Only your own creatures are
/// legal targets.
#[test]
fn reputable_merchant_puts_a_counter_when_it_enters() {
    let s = colours(0, 1, 1, 1, 0)
        .hand(P0, &[REPUTABLE_MERCHANT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REPUTABLE_MERCHANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn reputable_merchant_puts_a_counter_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[REPUTABLE_MERCHANT, BEAR_CUB])
        .build();
    let merchant = bf(&s, P0, &REPUTABLE_MERCHANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(merchant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &REPUTABLE_MERCHANT).is_some());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 1);
}

/// Reigning Victor: "When this creature enters, target creature gets +1/+0
/// and gains indestructible until end of turn."
#[test]
fn reigning_victor_pumps_and_protects_a_creature_on_entering() {
    let s = colours(1, 1, 1, 0, 0)
        .hand(P0, &[REIGNING_VICTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REIGNING_VICTOR,
        vec![],
        Payment::from_pool(),
    ));
    // Any creature is a legal target, the opponent's included.
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Reigning Victor: Mobilize 1 makes a tapped and attacking Warrior.
#[test]
fn reigning_victor_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[REIGNING_VICTOR])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let victor = bf(&s, P0, &REIGNING_VICTOR);
    let s = settle(&attack(&s, P0, &[victor], P1));
    let warriors: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token)
        .collect();
    assert_eq!(warriors.len(), 1);
    assert!(warriors[0].tapped);
}

/// Temur Tawnyback: "When this creature enters, draw a card, then discard a
/// card."
#[test]
fn temur_tawnyback_loots_when_it_enters() {
    let s = colours(1, 0, 0, 1, 1)
        .hand(P0, &[TEMUR_TAWNYBACK, SHOCK])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMUR_TAWNYBACK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew the Forest");
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Skirmish Rhino: "each opponent loses 2 life and you gain 2 life."
#[test]
fn skirmish_rhino_drains_two() {
    let s = wbg(Scenario::new(), 0).hand(P0, &[SKIRMISH_RHINO]).build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SKIRMISH_RHINO,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Sonic Shrieker: "When this creature enters, it deals 2 damage to any
/// target and you gain 2 life. If a player is dealt damage this way, they
/// discard a card."
#[test]
fn sonic_shrieker_makes_a_damaged_player_discard() {
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[SONIC_SHRIEKER])
        .hand(P1, &[SHOCK, FOREST])
        .build();
    let s = cast(&s, P0, &SONIC_SHRIEKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P1, vec![shock]);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Damage to a creature isn't damage to a player: nobody discards, but you
/// still gain 2 life. Damage to yourself makes you discard.
#[test]
fn sonic_shrieker_discards_only_for_a_player_dealt_damage() {
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[SONIC_SHRIEKER])
        .hand(P1, &[SHOCK, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &SONIC_SHRIEKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 2);

    // Targeting yourself: you are the player dealt damage, you discard.
    let s = colours(1, 1, 1, 0, 0)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[SONIC_SHRIEKER, FOREST, SHOCK])
        .build();
    let s = cast(&s, P0, &SONIC_SHRIEKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).life, 20);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Temur Battlecrier: "During your turn, spells you cast cost {1} less to
/// cast for each creature you control with power 4 or greater." (Generic
/// mana only: Grizzly Bears' {1}{G} costs {G} with one, and never less.)
#[test]
fn temur_battlecrier_reduces_spells_during_your_turn() {
    // Battlecrier itself has power 4: {1}{G} costs {G}.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[TEMUR_BATTLECRIER])
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());

    // Two creatures with power 4 or greater: {3}{G} costs {1}{G}, but a
    // single one only takes it to {2}{G}.
    let big = || {
        CardDefinition::creature(
            OracleId::new("test-tdm-big"),
            "Test Big",
            "{3}{G}",
            &["Test"],
            1,
            1,
        )
    };
    let scenario = |battlefield: &[OracleId]| {
        Scenario::new()
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .card_in_hand(P0, big())
            .battlefield(P0, battlefield)
            .build()
    };
    let cast_big = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Big").unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(cast_big(&scenario(&[TEMUR_BATTLECRIER, SERRA_ANGEL])));
    assert!(!cast_big(&scenario(&[TEMUR_BATTLECRIER])));

    // Without a creature with power 4 or greater, nothing is reduced.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

#[test]
fn temur_battlecrier_does_not_reduce_spells_on_the_opponents_turn() {
    let reduced = |active: PlayerId| {
        let flash =
            CardDefinition::instant(OracleId::new("test-tdm-flash"), "Test Flash", "{1}{R}")
                .spell(vec![], Effect::gain_life(1));
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 1)
            .card_in_hand(P0, flash)
            .battlefield(P0, &[TEMUR_BATTLECRIER])
            .active_player(active)
            .unknown_library(P1, 3)
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let card = s.find_in_hand_named(P0, "Test Flash").unwrap();
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(reduced(P0), "{{R}} is enough on your turn");
    assert!(!reduced(P1), "no reduction on the opponent's turn");
}

/// Teval: "Spells you cast have delve." and "Whenever you cast a spell, you
/// lose life equal to its mana value."
#[test]
fn teval_gives_delve_and_costs_life_equal_to_mana_value() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[TEVAL_ARBITER_OF_VIRTUE])
        .hand(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST, SHOCK])
        .build();
    // {1}{G}: the Forest pays the generic {1}, the {G} from the pool.
    let yard = vec![s.find_in_graveyard(P0, &FOREST).unwrap()];
    let payment = Payment {
        additional: vec![AdditionalCost::Delve(yard)],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], payment);
    assert!(s.find_in_graveyard(P0, &FOREST).is_none(), "delved away");
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18, "Grizzly Bears has mana value 2");
}

#[test]
fn teval_does_not_trigger_on_the_opponents_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TEVAL_ARBITER_OF_VIRTUE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).life, 20);
}

/// Shiko: "When Shiko enters, exile target nonland card with mana value 3 or
/// less from your graveyard. Copy it, then you may cast the copy without
/// paying its mana cost."
#[test]
fn shiko_casts_a_copy_of_a_small_card_from_your_graveyard() {
    let s = colours(1, 1, 0, 0, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[SHIKO_PARAGON_OF_THE_WAY])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIKO_PARAGON_OF_THE_WAY,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [angel, forest, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value 3 or less, nonland, your graveyard"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected to cast the copy, got {other:?}"),
    };
    let s = resolve_top(&cast_from(&s, P0, copy, vec![], free()).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let token = s.find_on_battlefield_named(P0, "Bear Cub").unwrap();
    assert!(
        s.object(token).unwrap().card.is_token,
        "a copy becomes a token"
    );
    assert_eq!(s.exile.len(), 1, "the card itself stays exiled");
}

#[test]
fn shiko_may_decline_to_cast_the_copy() {
    let s = colours(1, 1, 0, 0, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[SHIKO_PARAGON_OF_THE_WAY])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIKO_PARAGON_OF_THE_WAY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield_named(P0, "Bear Cub").is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Severance Priest: the exiled card's owner creates an X/X white Spirit
/// when it leaves, X the exiled card's mana value.
#[test]
fn severance_priest_gives_the_opponent_a_spirit_when_it_leaves() {
    let s = colours(0, 1, 1, 1, 0)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SEVERANCE_PRIEST, LIGHTNING_BOLT])
        .hand(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEVERANCE_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // Lands aren't choosable.
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_none());
    let priest = bf(&s, P0, &SEVERANCE_PRIEST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(priest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token" && o.card.is_token)
        .expect("a Spirit token");
    assert_eq!(spirit.controller, P1, "the exiled card's owner creates it");
    assert_eq!(s.power(spirit.id), Some(5));
    assert_eq!(s.toughness(spirit.id), Some(5));
}

#[test]
fn severance_priest_makes_no_spirit_if_it_exiled_nothing() {
    let s = colours(0, 1, 1, 1, 0)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SEVERANCE_PRIEST, LIGHTNING_BOLT])
        .hand(P1, &[SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEVERANCE_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some(), "declined");
    let priest = bf(&s, P0, &SEVERANCE_PRIEST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(priest)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.permanents().all(|o| o.card.name != "Spirit Token"));
}

/// Yathan Roadwatcher: "When this creature enters, if you cast it, mill
/// four cards. When you do, return target creature card with mana value 3 or
/// less from your graveyard to the battlefield."
#[test]
fn yathan_roadwatcher_mills_four_then_returns_a_small_creature() {
    let s = colours(0, 1, 1, 1, 1)
        .hand(P0, &[YATHAN_ROADWATCHER])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, ISLAND])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YATHAN_ROADWATCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1, "four milled");
    // The reflexive trigger takes a creature card with mana value 3 or less.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Entering without being cast (here returned by Perennation) does nothing.
#[test]
fn yathan_roadwatcher_does_nothing_if_it_wasnt_cast() {
    let s = wbg(Scenario::new(), 3)
        .hand(P0, &[PERENNATION])
        .graveyard(P0, &[YATHAN_ROADWATCHER, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, ISLAND])
        .build();
    let yathan = s.find_in_graveyard(P0, &YATHAN_ROADWATCHER).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &PERENNATION,
        vec![obj(yathan)],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &YATHAN_ROADWATCHER).is_some());
    assert_eq!(s.player(P0).library.len(), 5, "nothing milled");
}

/// P0's saga on its way to chapter `chapter` (2 or more): it has one lore
/// counter fewer, and the game runs from the draw step to the precombat main
/// phase, where its chapter ability goes on the stack.
fn saga_at_chapter(
    saga: OracleId,
    chapter: u32,
    setup: impl FnOnce(Scenario) -> Scenario,
) -> GameState {
    let s = setup(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, std::slice::from_ref(&saga))
            .counters(P0, &saga, CounterKind::lore(), chapter - 2),
    )
    .build();
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    })
}

/// Riverwheel Sweep: "Tap target creature. Put three stun counters on it.
/// Exile the top two cards of your library. Choose one of them. Until the
/// end of your next turn, you may play that card."
#[test]
fn riverwheel_sweep_stuns_a_creature_and_lets_you_play_one_exiled_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 6)
        .hand(P0, &[RIVERWHEEL_SWEEP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, BEAR_CUB, PLAINS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIVERWHEEL_SWEEP,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let bears_obj = s.object(bears).unwrap();
    assert!(bears_obj.tapped);
    assert_eq!(bears_obj.counter(&CounterKind::Named("stun".into())), 3);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::GrantPlay { max: 1, .. },
            ..
        })
    ));
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.play_permissions.len(), 1, "one card, not both");
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.exile.len(), 1, "the other stays exiled");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rediscover the Way I, II: "Look at the top three cards of your library.
/// Put one of them into your hand and the rest on the bottom of your library
/// in any order."
#[test]
fn rediscover_the_way_chapter_one_takes_one_of_the_top_three() {
    let s = colours(1, 1, 0, 0, 1)
        .hand(P0, &[REDISCOVER_THE_WAY])
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDISCOVER_THE_WAY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    // The rest's order is the next decision, if any.
    let s = if s.pending.is_some() {
        let rest: Vec<_> = s
            .player(P0)
            .library
            .iter()
            .copied()
            .filter(|id| {
                [FOREST, PLAINS]
                    .iter()
                    .any(|c| Some(c.clone()) == s.object(*id).unwrap().card.oracle_id)
            })
            .collect();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    // The Swamp was not looked at: it is still on top; the other two went
    // beneath it.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SWAMP));
}

/// Rediscover the Way III: "Whenever you cast a noncreature spell this turn,
/// target creature you control gains double strike until end of turn."
#[test]
fn rediscover_the_way_chapter_three_grants_double_strike_on_noncreature_spells() {
    let s = saga_at_chapter(REDISCOVER_THE_WAY, 3, |sc| {
        sc.battlefield(P0, &[BEAR_CUB, MOUNTAIN, MOUNTAIN, FOREST, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK, BEAR_CUB])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
    });
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let cub = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = bf(&s, P0, &FOREST);
    // A creature spell doesn't trigger it.
    let s = cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&[forest, mountains[0]]),
    );
    assert_eq!(s.stack.len(), 1);
    assert!(s.pending.is_none(), "a creature spell doesn't trigger it");
    let s = resolve_top(&s);
    // A noncreature spell does; the target must be a creature you control.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(lions)]));
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
    assert!(!s.has_keyword(cub, Keyword::DoubleStrike));
}

/// Revival of the Ancestors I: three 1/1 white Spirits.
#[test]
fn revival_of_the_ancestors_chapter_one_makes_three_spirits() {
    let s = wbg(Scenario::new(), 1)
        .hand(P0, &[REVIVAL_OF_THE_ANCESTORS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &REVIVAL_OF_THE_ANCESTORS,
        vec![],
        Payment::from_pool(),
    )));
    let spirits: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Spirit Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(spirits.len(), 3);
    assert!(
        spirits
            .iter()
            .all(|id| (s.power(*id), s.toughness(*id)) == (Some(1), Some(1)))
    );
}

/// Revival of the Ancestors II: three +1/+1 counters divided among one,
/// two or three target creatures you control.
#[test]
fn revival_of_the_ancestors_chapter_two_distributes_three_counters() {
    let s = saga_at_chapter(REVIVAL_OF_THE_ANCESTORS, 2, |sc| {
        sc.battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS])
    });
    let cub = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    // The ability's targets are chosen as it goes on the stack: only
    // creatures you control, three units in all.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs), obj(cub), obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![obj(cub), obj(cub), obj(lions)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, lions), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

/// Revival of the Ancestors III: "Creatures you control gain trample and
/// lifelink until end of turn." Only creatures you control then.
#[test]
fn revival_of_the_ancestors_chapter_three_grants_trample_and_lifelink() {
    let s = saga_at_chapter(REVIVAL_OF_THE_ANCESTORS, 3, |sc| {
        sc.battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
    });
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&s);
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
}

/// Thunder of Unity I: "You draw two cards and you lose 2 life."
#[test]
fn thunder_of_unity_chapter_one_draws_two_and_loses_two() {
    let s = colours(1, 1, 1, 0, 0)
        .hand(P0, &[THUNDER_OF_UNITY])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THUNDER_OF_UNITY,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Thunder of Unity II, III: "Whenever a creature you control enters this
/// turn, each opponent loses 1 life and you gain 1 life." Not for the
/// opponent's creatures, and only this turn.
#[test]
fn thunder_of_unity_chapter_two_drains_for_each_creature_entering() {
    let s = saga_at_chapter(THUNDER_OF_UNITY, 2, |sc| {
        sc.battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[BEAR_CUB, BEAR_CUB])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
    });
    let s = resolve_top(&s);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = settle(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn thunder_of_unity_chapter_three_ignores_the_opponents_creatures() {
    let flash_bear = CardDefinition::creature(
        OracleId::new("test-tdm-flash-bear"),
        "Test Flash Bear",
        "{G}",
        &["Bear"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash]);
    let s = saga_at_chapter(THUNDER_OF_UNITY, 3, |sc| {
        sc.card_in_hand(P1, flash_bear)
            .battlefield(P1, &[FOREST])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
    });
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P0));
    let bear = s.find_in_hand_named(P1, "Test Flash Bear").unwrap();
    let forest = bf(&s, P1, &FOREST);
    let s = settle(&cast_from(&s, P1, bear, vec![], Payment::tap(&[forest])).unwrap());
    assert!(s.find_on_battlefield_named(P1, "Test Flash Bear").is_some());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

/// Windcrag Siege (Mardu): "If a creature attacking causes a triggered
/// ability of a permanent you control to trigger, that ability triggers an
/// additional time." Reigning Victor's mobilize 1 makes two Warriors with
/// the Mardu choice, one with the Jeskai choice.
fn windcrag_warriors(anchor: usize) -> usize {
    let s = colours(1, 1, 0, 0, 0)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[WINDCRAG_SIEGE])
        .battlefield(P0, &[REIGNING_VICTOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let victor = bf(&s, P0, &REIGNING_VICTOR);
    let s = resolve_top(&cast(&s, P0, &WINDCRAG_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, anchor);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[victor], P1));
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token)
        .count()
}

#[test]
fn windcrag_siege_mardu_triggers_attack_abilities_an_additional_time() {
    assert_eq!(windcrag_warriors(0), 2);
}

#[test]
fn windcrag_siege_jeskai_leaves_attack_abilities_alone() {
    assert_eq!(windcrag_warriors(1), 1);
}

/// Windcrag Siege (Jeskai): "At the beginning of your upkeep, create a 1/1
/// red Goblin creature token. It gains lifelink and haste until end of
/// turn."
#[test]
fn windcrag_siege_jeskai_makes_a_lifelink_hasty_goblin_each_upkeep() {
    let s = colours(1, 1, 0, 0, 0)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[WINDCRAG_SIEGE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &WINDCRAG_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    // Not on the opponent's upkeep, only on yours.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let goblin = s
        .permanents()
        .find(|o| o.card.name == "Goblin Token" && o.card.is_token)
        .expect("a Goblin token")
        .id;
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(1), Some(1)));
    assert!(s.has_keyword(goblin, Keyword::Lifelink));
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert_eq!(
        s.permanents().filter(|o| o.card.is_token).count(),
        1,
        "none made on the opponent's upkeep"
    );
}

/// Runescale Stormbrood: "Whenever you cast a noncreature spell or a Dragon
/// spell, this creature gets +2/+0 until end of turn."
#[test]
fn runescale_stormbrood_grows_for_noncreature_and_dragon_spells() {
    let cast_one = |card: CardDefinition, payment_mana: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Colorless, payment_mana)
            .mana(P0, ManaType::Red, 1)
            .battlefield(P0, &[RUNESCALE_STORMBROOD_CHILLING_SCREECH])
            .card_in_hand(P0, card)
            .build();
        let id = bf(&s, P0, &RUNESCALE_STORMBROOD_CHILLING_SCREECH);
        let hand = s.player(P0).hand[0];
        let targets = if s.object(hand).unwrap().card.has_type(CardType::Instant) {
            vec![Target::Player(P1)]
        } else {
            vec![]
        };
        let s = cast_from(&s, P0, hand, targets, Payment::from_pool()).unwrap();
        let triggered = s.stack.len() == 2;
        let s = settle(&s);
        (triggered, s.power(id))
    };
    let shock = CardDefinition::instant(OracleId::new("test-tdm-bolt"), "Test Bolt", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0));
    assert_eq!(cast_one(shock, 0), (true, Some(4)), "a noncreature spell");
    assert_eq!(
        cast_one(dragon("Test Dragon", "{R}"), 0),
        (true, Some(4)),
        "a Dragon spell"
    );
    assert_eq!(
        cast_one(test_creature("Plain Bear", 2, 2), 0),
        (false, Some(2)),
        "a non-Dragon creature spell"
    );
}

/// Chilling Screech: "Counter target spell with mana value 2 or less." Then
/// the card is shuffled into its owner's library.
#[test]
fn chilling_screech_counters_a_cheap_spell_and_is_shuffled_away() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK, SERRA_ANGEL])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 5)
        .hand(P0, &[RUNESCALE_STORMBROOD_CHILLING_SCREECH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shock_spell = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&shock_spell, 0);
    let s = act(&shock_spell, GameAction::pass(P1));
    let card = s
        .find_in_hand(P0, &RUNESCALE_STORMBROOD_CHILLING_SCREECH)
        .unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![obj(shock)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 20, "Shock was countered");
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(find_in_library(&s, P0, &RUNESCALE_STORMBROOD_CHILLING_SCREECH).is_some());

    // Mana value 5 is too much.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SERRA_ANGEL])
        .mana(P1, ManaType::White, 5)
        .hand(P0, &[RUNESCALE_STORMBROOD_CHILLING_SCREECH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let card = s
        .find_in_hand(P0, &RUNESCALE_STORMBROOD_CHILLING_SCREECH)
        .unwrap();
    assert!(cast_omen(&s, P0, card, vec![obj(angel)], Payment::from_pool()).is_err());
}

/// Twinmaw Stormbrood: "When this creature enters, you gain 5 life."
#[test]
fn twinmaw_stormbrood_gains_five_life_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[TWINMAW_STORMBROOD_CHARRING_BITE])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TWINMAW_STORMBROOD_CHARRING_BITE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 25);
    assert!(
        s.find_on_battlefield(P0, &TWINMAW_STORMBROOD_CHARRING_BITE)
            .is_some()
    );
}

/// Charring Bite: "deals 5 damage to target creature without flying." Then
/// the card is shuffled into its owner's library.
#[test]
fn charring_bite_hits_a_creature_without_flying() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[TWINMAW_STORMBROOD_CHARRING_BITE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let card = s
        .find_in_hand(P0, &TWINMAW_STORMBROOD_CHARRING_BITE)
        .unwrap();
    let cub = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        cast_omen(&s, P0, card, vec![obj(angel)], Payment::from_pool()).is_err(),
        "Serra Angel has flying"
    );
    let s = resolve_top(&cast_omen(&s, P0, card, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(find_in_library(&s, P0, &TWINMAW_STORMBROOD_CHARRING_BITE).is_some());
}

/// Whirlwing Stormbrood: Flash, and "You may cast sorcery spells and Dragon
/// spells as though they had flash." Other creature spells still need your
/// main phase.
#[test]
fn whirlwing_stormbrood_gives_flash_to_sorceries_and_dragons() {
    let sorcery = || {
        CardDefinition::sorcery(OracleId::new("test-tdm-sorcery"), "Test Sorcery", "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    // On the opponent's turn, after they pass priority.
    let on_their_turn = |battlefield: &[OracleId], card: CardDefinition| {
        let name = card.name.clone();
        let s = Scenario::new()
            .active_player(P1)
            .unknown_library(P1, 3)
            .battlefield(P0, battlefield)
            .card_in_hand(P0, card)
            .build();
        let s = act(&s, GameAction::pass(P1));
        let id = s.find_in_hand_named(P0, &name).unwrap();
        cast_from(&s, P0, id, vec![], Payment::from_pool()).is_ok()
    };
    let wb = [WHIRLWING_STORMBROOD_DYNAMIC_SOAR];
    assert!(on_their_turn(&wb, sorcery()));
    assert!(on_their_turn(&wb, dragon("Test Dragon", "{0}")));
    assert!(!on_their_turn(&wb, test_creature("Plain Bear", 2, 2)));
    assert!(!on_their_turn(&[], sorcery()), "no Whirlwing, no flash");
    assert!(!on_their_turn(&[], dragon("Test Dragon", "{0}")));

    // Whirlwing itself has flash.
    let s = Scenario::new()
        .active_player(P1)
        .unknown_library(P1, 3)
        .hand(P0, &[WHIRLWING_STORMBROOD_DYNAMIC_SOAR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHIRLWING_STORMBROOD_DYNAMIC_SOAR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &WHIRLWING_STORMBROOD_DYNAMIC_SOAR)
            .is_some()
    );
}

/// Dynamic Soar: "Put three +1/+1 counters on target creature you control."
/// Then the card is shuffled into its owner's library.
#[test]
fn dynamic_soar_puts_three_counters_on_your_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[WHIRLWING_STORMBROOD_DYNAMIC_SOAR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s
        .find_in_hand(P0, &WHIRLWING_STORMBROOD_DYNAMIC_SOAR)
        .unwrap();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(cast_omen(&s, P0, card, vec![obj(theirs)], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_omen(&s, P0, card, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, cub), 3);
    assert!(find_in_library(&s, P0, &WHIRLWING_STORMBROOD_DYNAMIC_SOAR).is_some());
}

/// The token with this oracle id as a card definition, for `Scenario::permanent`.
fn token_card(id: &OracleId) -> CardDefinition {
    mtg_engine::cards::token(id).expect("token")
}

/// Hardened Tactician: "{1}, Sacrifice a token: Draw a card." A nontoken
/// can't be sacrificed to it.
#[test]
fn hardened_tactician_sacrifices_a_token_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[HARDENED_TACTICIAN, BEAR_CUB])
        .permanent(P0, token_card(&mtg_engine::cards::token_ids::TREASURE))
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tactician = bf(&s, P0, &HARDENED_TACTICIAN);
    let cub = bf(&s, P0, &BEAR_CUB);
    let treasure = s
        .permanents()
        .find(|o| o.card.is_token && o.controller == P0)
        .unwrap()
        .id;
    let ability = ability_index(&s, tactician, "Sacrifice a token");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, tactician, ability, vec![], sac(cub)).is_err(),
        "a nontoken isn't a token"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&activate(&s, P0, tactician, ability, vec![], sac(treasure)).unwrap());
    assert!(s.object(treasure).is_none(), "the token is sacrificed");
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Hollowmurk Siege (Sultai): "Whenever a counter is put on a creature you
/// control, draw a card. This ability triggers only once each turn."
#[test]
fn hollowmurk_siege_sultai_draws_once_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[HOLLOWMURK_SIEGE, SNAKESKIN_VEIL, SNAKESKIN_VEIL])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOLLOWMURK_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let hand = s.player(P0).hand.len();
    let s = settle(&cast(
        &s,
        P0,
        &SNAKESKIN_VEIL,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand, "Veil cast, one card drawn");
    let s = settle(&cast(
        &s,
        P0,
        &SNAKESKIN_VEIL,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        hand - 1,
        "no second draw this turn"
    );
    assert_eq!(plus_counters(&s, cub), 2);
}

/// Hollowmurk Siege (Abzan): "Whenever you attack, put a +1/+1 counter on
/// target attacking creature. It gains menace until end of turn."
#[test]
fn hollowmurk_siege_abzan_counters_and_menace_an_attacker() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[HOLLOWMURK_SIEGE])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOLLOWMURK_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 1);
    assert!(s.has_keyword(cub, Keyword::Menace));
    assert_eq!(plus_counters(&s, bears), 0);
}

/// Host of the Hereafter: enters with two +1/+1 counters; when it or
/// another creature you control dies with counters on it, those counters
/// go on up to one target creature you control. A creature with no
/// counters doesn't trigger it.
#[test]
fn host_of_the_hereafter_moves_counters_from_a_dying_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[HOST_OF_THE_HEREAFTER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOST_OF_THE_HEREAFTER,
        vec![],
        Payment::from_pool(),
    ));
    let host = bf(&s, P0, &HOST_OF_THE_HEREAFTER);
    assert_eq!(plus_counters(&s, host), 2);

    // Another creature with counters dies: they move onto the Host.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HOST_OF_THE_HEREAFTER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let host = bf(&s, P0, &HOST_OF_THE_HEREAFTER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(host)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(plus_counters(&s, host), 1, "its counter moved over");

    // "Up to one": declining a target moves nothing.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HOST_OF_THE_HEREAFTER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let host = bf(&s, P0, &HOST_OF_THE_HEREAFTER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(plus_counters(&s, host), 0);

    // No counters: no trigger.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HOST_OF_THE_HEREAFTER, BEAR_CUB])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "nothing to move");
}

/// Inevitable Defeat: "This spell can't be countered. Exile target nonland
/// permanent. Its controller loses 3 life and you gain 3 life." A land is
/// no legal target.
#[test]
fn inevitable_defeat_exiles_and_drains() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[INEVITABLE_DEFEAT])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &INEVITABLE_DEFEAT,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INEVITABLE_DEFEAT,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Inevitable Defeat: "Its controller loses 3 life" is the controller as
/// the permanent last existed, not its owner (P0's creature that P1
/// controls).
#[test]
fn inevitable_defeat_drains_the_controller_not_the_owner() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[SWITCHEROO, INEVITABLE_DEFEAT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWITCHEROO,
        vec![obj(bears), obj(angel)],
        Payment::from_pool(),
    ));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INEVITABLE_DEFEAT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P1).life, 17, "its controller loses 3");
    assert_eq!(s.player(P0).life, 23);
}

/// Inevitable Defeat can't be countered.
#[test]
fn inevitable_defeat_cant_be_countered() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[INEVITABLE_DEFEAT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &INEVITABLE_DEFEAT,
        vec![obj(angel)],
        Payment::from_pool(),
    );
    let defeat = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![obj(defeat)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "it resolved"
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Jeskai Brushmaster: double strike and prowess.
#[test]
fn jeskai_brushmaster_has_double_strike_and_prowess() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[JESKAI_BRUSHMASTER])
        .build();
    let master = bf(&s, P0, &JESKAI_BRUSHMASTER);
    assert!(s.has_keyword(master, Keyword::DoubleStrike));
    assert_eq!(s.power(master), Some(2));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(master), s.toughness(master)), (Some(3), Some(5)));
}

/// Jeskai Revelation: returns a permanent, deals 4 damage to any target,
/// makes two Monks with prowess, draws two and gains four.
#[test]
fn jeskai_revelation_does_everything() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[JESKAI_REVELATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JESKAI_REVELATION,
        vec![obj(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(),
        "returned to hand"
    );
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
    let monks: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Monk Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(monks.len(), 2);
    for m in monks {
        ability_index(&s, m, "Prowess");
    }
}

/// Jeskai Revelation returns a spell to its owner's hand too.
#[test]
fn jeskai_revelation_returns_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Green, 2)
        .hand(P0, &[JESKAI_REVELATION])
        .hand(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &JESKAI_REVELATION,
        vec![obj(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(),
        "the spell came back"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Jeskai Shrinekeeper: combat damage to a player gains 1 life and draws.
#[test]
fn jeskai_shrinekeeper_gains_and_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_SHRINEKEEPER])
        .unknown_library(P0, 5)
        .build();
    let keeper = bf(&s, P0, &JESKAI_SHRINEKEEPER);
    let hand = s.player(P0).hand.len();
    let s = settle(&hit_unblocked(&s, keeper));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Karakyk Guardian: hexproof until it has dealt damage.
#[test]
fn karakyk_guardian_loses_hexproof_after_dealing_damage() {
    let s = Scenario::new().battlefield(P0, &[KARAKYK_GUARDIAN]).build();
    let guardian = bf(&s, P0, &KARAKYK_GUARDIAN);
    assert!(s.has_keyword(guardian, Keyword::Hexproof));
    let s = hit_unblocked(&s, guardian);
    assert!(
        !s.has_keyword(guardian, Keyword::Hexproof),
        "it has dealt damage"
    );
}

/// An instant exiling target card from a graveyard, for tests of "leaves
/// your graveyard".
fn grave_exiler() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-exiler"), "Grave Exiler", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    )
}

/// Kheru Goldkeeper: "Whenever one or more cards leave your graveyard
/// during your turn, create a Treasure token." Its renew puts two +1/+1
/// counters and a flying counter on target creature (a second Goldkeeper
/// leaving the graveyard also pays the trigger).
#[test]
fn kheru_goldkeeper_makes_a_treasure_and_renews() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[KHERU_GOLDKEEPER, BEAR_CUB])
        .graveyard(P0, &[KHERU_GOLDKEEPER])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let dead = s.find_in_graveyard(P0, &KHERU_GOLDKEEPER).unwrap();
    let ability = ability_index(&s, dead, "Renew");
    let s = activate(&s, P0, dead, ability, vec![obj(cub)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(
        s.object(cub)
            .unwrap()
            .counter(&CounterKind::Named("flying".into())),
        1
    );
    assert!(s.has_keyword(cub, Keyword::Flying));
    let treasures = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token" && o.controller == P0)
        .count();
    assert_eq!(treasures, 1);
}

/// Kheru Goldkeeper makes no Treasure when a card leaves your graveyard on
/// an opponent's turn, or when it's the opponent's graveyard.
#[test]
fn kheru_goldkeeper_only_on_your_turn_and_your_graveyard() {
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .count()
    };
    // The opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KHERU_GOLDKEEPER])
        .card_in_hand(P0, grave_exiler())
        .graveyard(P0, &[BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(cub)]));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert_eq!(treasures(&s), 0, "not during your turn");
    // Your turn, but the opponent's graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_GOLDKEEPER])
        .card_in_hand(P0, grave_exiler())
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(cub)]));
    assert_eq!(treasures(&s), 0, "not your graveyard");
    // Your turn, your graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_GOLDKEEPER])
        .card_in_hand(P0, grave_exiler())
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(cub)]));
    assert_eq!(treasures(&s), 1);
}

/// Casts the card in `p`'s hand with this name.
fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .player(p)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .unwrap_or_else(|| panic!("{name} not in hand"));
    cast_from(s, p, card, targets, Payment::from_pool()).unwrap()
}

/// Kin-Tree Severance: exiles a permanent with mana value 3 or greater;
/// cheaper permanents and lands are no legal targets. Payable with {W}{B}{G}
/// or six generic mana.
#[test]
fn kin_tree_severance_exiles_a_permanent_with_mana_value_three_or_more() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[KIN_TREE_SEVERANCE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    for cheap in [GRIZZLY_BEARS, FOREST] {
        let id = bf(&s, P1, &cheap);
        assert!(
            try_cast(
                &s,
                P0,
                &KIN_TREE_SEVERANCE,
                vec![obj(id)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &KIN_TREE_SEVERANCE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);

    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 6)
        .hand(P0, &[KIN_TREE_SEVERANCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KIN_TREE_SEVERANCE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Kishla Skimmer: draws when a card leaves your graveyard during your
/// turn, once each turn; not on an opponent's turn.
#[test]
fn kishla_skimmer_draws_once_each_turn_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KISHLA_SKIMMER])
        .card_in_hand(P0, grave_exiler())
        .card_in_hand(P0, grave_exiler())
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(cub)]));
    assert_eq!(
        s.player(P0).hand.len(),
        hand,
        "one Exiler cast, one card drawn"
    );
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(bears)]));
    assert_eq!(
        s.player(P0).hand.len(),
        hand - 1,
        "no second draw this turn"
    );

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KISHLA_SKIMMER])
        .card_in_hand(P0, grave_exiler())
        .graveyard(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_named(&s, P0, "Grave Exiler", vec![obj(cub)]));
    assert_eq!(s.player(P0).hand.len(), hand - 1, "not your turn: no draw");
}

/// Kotis, the Fangkeeper: combat damage to a player exiles that many cards
/// from the top of their library; spells among them with mana value at most
/// that much may be cast free, the rest stay exiled.
#[test]
fn kotis_exiles_the_top_and_casts_cheap_spells_free() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTIS_THE_FANGKEEPER])
        .library(P1, &[BEAR_CUB, SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let kotis = bf(&s, P0, &KOTIS_THE_FANGKEEPER);
    let s = settle(&hit_unblocked(&s, kotis));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).library.len(), 1, "two cards exiled");
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(cards.len(), 1, "the Angel costs more than 2");
    let s = settle(&cast_from(&s, P0, cards[0], vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some(), "cast free");
    exiled(&s, &SERRA_ANGEL);
}

/// Lie in Wait: returns a creature card from your graveyard to your hand
/// and deals damage equal to its power to target creature. A noncreature
/// card is no legal first target.
#[test]
fn lie_in_wait_returns_a_creature_and_deals_its_power() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[LIE_IN_WAIT])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &LIE_IN_WAIT,
            vec![obj(shock), obj(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIE_IN_WAIT,
        vec![obj(angel), obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "4 damage kills the 3/3"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Lie in Wait: "that card's power" is the card's in the graveyard (rule
/// 608.2h), not the power it had on the battlefield before it died this
/// turn: a 2/2 that died with a +1/+1 counter deals 2.
#[test]
fn lie_in_wait_uses_the_cards_power_not_its_power_before_it_died() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIE_IN_WAIT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIE_IN_WAIT,
        vec![obj(bears), obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 2, "the card's power, 2");
}

/// Lotuslight Dancers: lifelink; entering searches for a black, a green and
/// a blue card and puts them into the graveyard. A colour that isn't there
/// is just skipped.
#[test]
fn lotuslight_dancers_puts_a_black_a_green_and_a_blue_card_into_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[LOTUSLIGHT_DANCERS])
        .library(
            P0,
            &[LIGHTNING_BOLT, DOOM_BLADE, GRIZZLY_BEARS, COUNTERSPELL],
        )
        .build();
    let blade = find_in_library(&s, P0, &DOOM_BLADE).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let spell = find_in_library(&s, P0, &COUNTERSPELL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOTUSLIGHT_DANCERS,
        vec![],
        Payment::from_pool(),
    ));
    let dancers = bf(&s, P0, &LOTUSLIGHT_DANCERS);
    assert!(s.has_keyword(dancers, Keyword::Lifelink));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![blade, bears, spell]);
    for card in [DOOM_BLADE, GRIZZLY_BEARS, COUNTERSPELL] {
        assert!(s.find_in_graveyard(P0, &card).is_some());
    }
    assert!(
        find_in_library(&s, P0, &LIGHTNING_BOLT).is_some(),
        "the red card stays"
    );

    // No black card in the library: the others are still found.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[LOTUSLIGHT_DANCERS])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LOTUSLIGHT_DANCERS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS);
    let s = match (&s.pending, bears) {
        (Some(_), Some(bears)) => choose(&s, P0, vec![bears]),
        _ => s,
    };
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(find_in_library(&s, P0, &LIGHTNING_BOLT).is_some());
}

/// Mammoth Bellow: a 5/5 Elephant; harmonize {5}{G}{U}{R} from the
/// graveyard, tapping a creature to reduce the cost by its power, and the
/// spell is exiled afterwards.
#[test]
fn mammoth_bellow_makes_an_elephant_and_can_be_harmonized() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[MAMMOTH_BELLOW])
        .build();
    let s = resolve_top(&cast(&s, P0, &MAMMOTH_BELLOW, vec![], Payment::from_pool()));
    let elephant = named_on_battlefield(&s, P0, "Elephant Token");
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(5), Some(5))
    );
    assert!(s.find_in_graveyard(P0, &MAMMOTH_BELLOW).is_some());

    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .graveyard(P0, &[MAMMOTH_BELLOW])
        .battlefield(P0, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bellow = s.find_in_graveyard(P0, &MAMMOTH_BELLOW).unwrap();
    let harmonize = |creature: Vec<ObjectId>| Payment {
        alternative: Some(AlternativeCost::Harmonize),
        additional: creature
            .into_iter()
            .map(AdditionalCost::Harmonize)
            .collect(),
        ..Payment::from_pool()
    };
    assert!(
        cast_from(&s, P0, bellow, vec![], harmonize(vec![])).is_err(),
        "{{5}}{{G}}{{U}}{{R}} isn't affordable untapped"
    );
    let s = resolve_top(&cast_from(&s, P0, bellow, vec![], harmonize(vec![angel])).unwrap());
    assert!(s.object(angel).unwrap().tapped, "tapped to reduce the cost");
    named_on_battlefield(&s, P0, "Elephant Token");
    assert!(s.find_in_graveyard(P0, &MAMMOTH_BELLOW).is_none());
    exiled(&s, &MAMMOTH_BELLOW);
}

/// Mardu Siegebreaker: exiles another creature you control until it
/// leaves; when it attacks, a tapped and attacking token copy of the exiled
/// card is made and sacrificed at your next end step; when it leaves, the
/// card returns.
#[test]
fn mardu_siegebreaker_copies_the_exiled_creature_when_attacking() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[MARDU_SIEGEBREAKER])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = cast(&s, P0, &MARDU_SIEGEBREAKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "exiled");
    let breaker = bf(&s, P0, &MARDU_SIEGEBREAKER);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[breaker], P1));
    let token = s
        .permanents()
        .find(|o| o.card.name == "Bear Cub" && o.card.is_token)
        .expect("a token copy of the exiled card")
        .id;
    assert!(s.object(token).unwrap().tapped, "tapped");
    assert!(s.object(token).unwrap().is_attacking(), "attacking");
    // Unblocked: 4 + 2 combat damage.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14);
    let s = settle(&s);
    assert!(s.object(token).is_none(), "sacrificed at the end step");
}

/// Mardu Siegebreaker: with nothing exiled there's nothing to copy, and
/// when it leaves the battlefield the exiled card returns.
#[test]
fn mardu_siegebreaker_returns_the_exiled_card_when_it_leaves() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[MARDU_SIEGEBREAKER, SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARDU_SIEGEBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    let breaker = bf(&s, P0, &MARDU_SIEGEBREAKER);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![obj(breaker)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MARDU_SIEGEBREAKER).is_none());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "it came back"
    );
}

/// Marshal of the Lost: when you attack, target creature gets +X/+X where X
/// is the number of attacking creatures.
#[test]
fn marshal_of_the_lost_pumps_by_the_number_of_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[MARSHAL_OF_THE_LOST, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let marshal = bf(&s, P0, &MARSHAL_OF_THE_LOST);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(marshal, Keyword::Deathtouch));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[marshal, cub], P1);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(bears), s.toughness(bears)),
        (Some(4), Some(4)),
        "two attackers: +2/+2 on a creature that isn't attacking"
    );
}

/// Monastery Messenger: puts up to one noncreature, nonland card from your
/// graveyard on top of your library; creature cards aren't legal.
#[test]
fn monastery_messenger_puts_a_noncreature_card_on_top_of_the_library() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[MONASTERY_MESSENGER])
        .graveyard(P0, &[SHOCK, BEAR_CUB, FOREST])
        .unknown_library(P0, 3)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONASTERY_MESSENGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't legal"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card isn't legal"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(shock)]));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Shock");
}

/// Narset, Jeskai Waymaster: at your end step you may discard your hand;
/// if you do, draw a card for each spell you cast this turn.
#[test]
fn narset_discards_the_hand_and_draws_per_spell_cast() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 2)
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST, FOREST])
            .battlefield(P0, &[NARSET_JESKAI_WAYMASTER])
            .unknown_library(P0, 6)
            .build()
    };
    let s = position();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "two Forests discarded, two drawn"
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    // Declined: the hand stays.
    let s = settle(&cast(
        &position(),
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), hand);
}

/// Neriv, Heart of the Storm: a creature you control that entered this
/// turn deals twice as much damage; one that didn't doesn't.
#[test]
fn neriv_doubles_damage_from_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[JESKAI_SHRINEKEEPER])
        .battlefield(P0, &[NERIV_HEART_OF_THE_STORM, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JESKAI_SHRINEKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let keeper = bf(&s, P0, &JESKAI_SHRINEKEEPER);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[keeper, cub], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    // The hasty Shrinekeeper (3) deals 6; the Cub that was already there, 2.
    assert_eq!(s.player(P1).life, 20 - 6 - 2);
}

/// Neriv doesn't double an opponent's creature's damage.
#[test]
fn neriv_does_not_double_an_opponents_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NERIV_HEART_OF_THE_STORM])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 18);
}

/// New Way Forward: the next damage from a chosen source to you is
/// prevented; that source's controller is dealt that much damage and you
/// draw that many cards.
#[test]
fn new_way_forward_prevents_and_reflects_the_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[NEW_WAY_FORWARD])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let hand = s.player(P0).hand.len();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &NEW_WAY_FORWARD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bolt]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "prevented");
    // Rule 603.12: "when damage is prevented this way" is a reflexive
    // triggered ability, put on the stack.
    assert_eq!(s.stack.len(), 1, "the reflexive trigger");
    assert_eq!(s.player(P1).life, 20, "not yet");
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    let s = settle(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17, "3 damage back");
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 3, "drew three");
}

/// New Way Forward only covers the chosen source.
#[test]
fn new_way_forward_ignores_other_sources() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[NEW_WAY_FORWARD])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let hand = s.player(P0).hand.len();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &NEW_WAY_FORWARD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub]);
    let s = settle(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 17, "the Bolt isn't the chosen source");
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
}

/// Purging Stormbrood: flying, ward—pay 2 life; when it enters, remove all
/// counters from up to one target creature.
#[test]
fn purging_stormbrood_removes_all_counters_on_entering() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[PURGING_STORMBROOD_ABSORB_ESSENCE])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::Named("flying".into()), 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PURGING_STORMBROOD_ABSORB_ESSENCE,
        vec![],
        Payment::from_pool(),
    ));
    let brood = bf(&s, P0, &PURGING_STORMBROOD_ABSORB_ESSENCE);
    assert!(s.has_keyword(brood, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    let o = s.object(cub).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 0);
    assert_eq!(o.counter(&CounterKind::Named("flying".into())), 0);
}

/// Purging Stormbrood's ward: an opponent targeting it pays 2 life or the
/// spell is countered.
#[test]
fn purging_stormbrood_has_ward_pay_two_life() {
    let position = || {
        Scenario::new()
            .active_player(P1)
            .mana(P1, ManaType::Red, 1)
            .hand(P1, &[LIGHTNING_BOLT])
            .battlefield(P0, &[PURGING_STORMBROOD_ABSORB_ESSENCE])
            .build()
    };
    let s = position();
    let brood = bf(&s, P0, &PURGING_STORMBROOD_ABSORB_ESSENCE);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(brood)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(
        s.find_on_battlefield(P0, &PURGING_STORMBROOD_ABSORB_ESSENCE)
            .is_some(),
        "the Bolt was countered"
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Absorb Essence (the Omen of Purging Stormbrood): target creature gets
/// +2/+2 and gains lifelink and hexproof until end of turn; then the card
/// is shuffled into its owner's library.
#[test]
fn absorb_essence_pumps_and_the_card_is_shuffled_into_the_library() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[PURGING_STORMBROOD_ABSORB_ESSENCE])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let card = s
        .find_in_hand(P0, &PURGING_STORMBROOD_ABSORB_ESSENCE)
        .unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert!(
        find_in_library(&s, P0, &PURGING_STORMBROOD_ABSORB_ESSENCE).is_some(),
        "shuffled into the library"
    );
}

/// Rakshasa's Bargain: look at the top four, put two into your hand and the
/// rest into your graveyard.
#[test]
fn rakshasas_bargain_takes_two_of_the_top_four() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[RAKSHASAS_BARGAIN])
        .library(
            P0,
            &[BEAR_CUB, GRIZZLY_BEARS, SERRA_ANGEL, SHOCK, LIGHTNING_BOLT],
        )
        .build();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAKSHASAS_BARGAIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![cub, angel]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(
        find_in_library(&s, P0, &LIGHTNING_BOLT).is_some(),
        "the fifth card is untouched"
    );
}

// ----- Bone-Cairn Butcher -----------------------------------------------------

/// Mobilize 2, and "attacking tokens you control have deathtouch": the
/// Warriors have it, the Butcher (not a token) and a token that isn't
/// attacking don't.
#[test]
fn bone_cairn_butcher_mobilizes_and_gives_attacking_tokens_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BONE_CAIRN_BUTCHER])
        .permanent(
            P0,
            CardDefinition::creature_token("Test Token", &[], &[], 1, 1),
        )
        .step(Step::DeclareAttackers)
        .build();
    let butcher = s.find_on_battlefield(P0, &BONE_CAIRN_BUTCHER).unwrap();
    let idle = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    assert!(!s.has_keyword(idle, Keyword::Deathtouch));
    let s = settle(&attack(&s, P0, &[butcher], P1));
    let warriors = zurgo_warriors(&s);
    assert_eq!(warriors.len(), 2);
    for w in warriors {
        assert!(s.has_keyword(w, Keyword::Deathtouch), "an attacking token");
        assert_eq!(
            s.object(w).unwrap().attacking,
            Some(AttackTarget::Player(P1))
        );
    }
    assert!(!s.has_keyword(butcher, Keyword::Deathtouch), "not a token");
    assert!(!s.has_keyword(idle, Keyword::Deathtouch), "not attacking");
}

// ----- Disruptive Stormbrood // Petty Revenge ---------------------------------

fn stormbrood_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[DISRUPTIVE_STORMBROOD_PETTY_REVENGE])
        .battlefield(P1, &[SOL_RING, BEAR_CUB])
}

/// Disruptive Stormbrood: a 3/3 flying Dragon; "When this creature enters,
/// destroy up to one target artifact or enchantment."
#[test]
fn disruptive_stormbrood_destroys_an_artifact_or_enchantment() {
    let s = stormbrood_position().mana(P0, ManaType::Green, 5).build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISRUPTIVE_STORMBROOD_PETTY_REVENGE,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = s
        .find_on_battlefield(P0, &DISRUPTIVE_STORMBROOD_PETTY_REVENGE)
        .unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(3), Some(3)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    // A creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// "Up to one": it may choose nothing.
#[test]
fn disruptive_stormbrood_may_destroy_nothing() {
    let s = stormbrood_position().mana(P0, ManaType::Green, 5).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISRUPTIVE_STORMBROOD_PETTY_REVENGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Petty Revenge (the Omen, a sorcery): "Destroy target creature with power
/// 3 or less", then the card is shuffled into the library; power 4 is
/// illegal.
#[test]
fn petty_revenge_destroys_a_small_creature_and_is_shuffled_away() {
    let big = CardDefinition::creature(OracleId::new("test-big"), "Big", "{4}", &[], 4, 4);
    let s = Scenario::new()
        .hand(P0, &[DISRUPTIVE_STORMBROOD_PETTY_REVENGE])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, big)
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s
        .find_in_hand(P0, &DISRUPTIVE_STORMBROOD_PETTY_REVENGE)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let big = s.find_on_battlefield_named(P1, "Big").unwrap();
    assert!(
        cast_omen(
            &s,
            P0,
            card,
            vec![Target::Object(big)],
            Payment::from_pool()
        )
        .is_err(),
        "power 4"
    );
    let s = resolve_top(
        &cast_omen(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.player(P0).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &DISRUPTIVE_STORMBROOD_PETTY_REVENGE).is_some());
}

// ----- Glacial Dragonhunt ------------------------------------------------------

fn dragonhunt_position() -> Scenario {
    Scenario::new()
        .hand(P0, &[GLACIAL_DRAGONHUNT, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
}

/// "Draw a card, then you may discard a card. When you discard a nonland
/// card this way, Glacial Dragonhunt deals 3 damage to target creature."
#[test]
fn glacial_dragonhunt_deals_damage_when_a_nonland_card_is_discarded() {
    let s = dragonhunt_position().build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIAL_DRAGONHUNT,
        vec![],
        Payment::from_pool(),
    ));
    // "You may": yes.
    let s = option(&s, P0, 1);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// A land discarded this way deals no damage.
#[test]
fn glacial_dragonhunt_deals_no_damage_for_a_discarded_land() {
    let s = dragonhunt_position().build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIAL_DRAGONHUNT,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = settle(&choose(&s, P0, vec![forest]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Declining the discard: nothing else happens.
#[test]
fn glacial_dragonhunt_declined_discard_deals_no_damage() {
    let s = dragonhunt_position().build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLACIAL_DRAGONHUNT,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 0));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 2, "BEAR_CUB and the drawn Forest");
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Harmonize {4}{U}{R} from the graveyard; exiled afterwards.
#[test]
fn glacial_dragonhunt_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GLACIAL_DRAGONHUNT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Harmonize),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&option(&resolve_top(&s), P0, 0));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.exile.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
}

/// Ureni, the Song Unending: entering, it deals X damage divided among the
/// opponents' creatures and planeswalkers, X the number of lands P0
/// controls (four): exactly four units, none to P0's own creature.
#[test]
fn ureni_divides_damage_equal_to_the_lands_you_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[URENI_THE_SONG_UNENDING])
        .battlefield(P0, &[FOREST, FOREST, ISLAND, MOUNTAIN, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GARRUK_WILDSPEAKER])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let garruk = bf(&s, P1, &GARRUK_WILDSPEAKER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &URENI_THE_SONG_UNENDING,
        vec![],
        Payment::from_pool(),
    ));
    let try_targets = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(obj).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_targets(vec![giant, giant, garruk]).is_err(),
        "three of four"
    );
    assert!(
        try_targets(vec![giant, giant, giant, cub]).is_err(),
        "not P0's creature"
    );
    let s = resolve_top(&try_targets(vec![giant, giant, giant, garruk]).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
    assert_eq!(
        s.object(garruk).unwrap().counter(&CounterKind::Loyalty),
        2,
        "1 damage to Garruk"
    );
}

/// Rule 120.3: a player dealt damage meanwhile by something else (Vengeful
/// Archon, as it prevents this damage) isn't dealt damage this way.
#[test]
fn sonic_shrieker_looks_at_its_own_damage() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SONIC_SHRIEKER, FOREST])
        .hand(P1, &[FOREST])
        .battlefield(P1, &[VENGEFUL_ARCHON])
        .build();
    let archon = bf(&s, P1, &VENGEFUL_ARCHON);
    let s = resolve_top(&cast(&s, P0, &SONIC_SHRIEKER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = act(&s, GameAction::pass(P0));
    let shield = GameAction::activate(P1, archon, 1).x(2);
    let shield = shield.targets(vec![Target::Player(P0)]);
    let s = resolve_stack(&act(&s, shield.payment(Payment::from_pool()).build()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 1));
}
