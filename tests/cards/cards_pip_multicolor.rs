//! Behaviour tests for the multicolored Fallout (PIP, and two of them SLD)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

#![allow(dead_code)]

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named_counters(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(kind.to_string()))
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".to_string())
}

fn rad(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::rad())
}

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn with_energy(mut s: GameState, p: PlayerId, n: u32) -> GameState {
    s.player_mut(p).set_energy(n);
    s
}

fn indestructible(s: &GameState, id: ObjectId) -> bool {
    s.has_keyword(id, Keyword::Indestructible)
}

/// The object's name (a token's data says "Human Soldier Token", 111.4).
fn shown(o: &GameObject) -> &str {
    o.card.name.trim_end_matches(" Token")
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && shown(o) == name)
        .map(|o| o.id)
        .collect()
}

fn attacking(s: &GameState, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
        .contains(&id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The player's turn at the declare-attackers decision.
fn combat() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

fn creature(id: &str, name: &str, cost: &str, types: &[&str], p: i32, t: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), name, cost, types, p, t)
}

fn treasure() -> CardDefinition {
    CardDefinition::artifact_token("Treasure", &["Treasure"])
}

fn named_on_bf(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name}"))
}

fn proliferating(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        })
    )
}

fn exile_payment(alternative: AlternativeCost, cards: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(alternative),
        additional: cards.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

// ----- Agent Frank Horrigan -----------------------------------------------

/// Enters: proliferate twice (different choices each time). Indestructible
/// from being declared as an attacker to the end of the turn.
#[test]
fn agent_frank_horrigan_proliferates_twice_and_attacks_indestructible() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AGENT_FRANK_HORRIGAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = with_energy(s, P0, 2);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &AGENT_FRANK_HORRIGAN, vec![]);
    let s = resolve_top(&s);
    assert!(proliferating(&s));
    let s = choose_targets(&s, P0, vec![obj(bears), Target::Player(P0)]);
    assert!(proliferating(&s), "twice");
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!((plus(&s, bears), s.player(P0).energy()), (3, 3));
    assert!(!indestructible(&s, bf(&s, P0, &AGENT_FRANK_HORRIGAN)));

    let s = with_energy(
        combat().battlefield(P0, &[AGENT_FRANK_HORRIGAN]).build(),
        P0,
        1,
    );
    let frank = bf(&s, P0, &AGENT_FRANK_HORRIGAN);
    assert!(!indestructible(&s, frank));
    let s = attack(&s, P0, &[frank], P1);
    assert!(indestructible(&s, frank));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).energy(), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(life(&s, P1), 12);
    assert!(indestructible(&s, frank), "for the rest of the turn");
}

// ----- Almost Perfect -----------------------------------------------------

#[test]
fn almost_perfect_sets_base_power_and_toughness() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ALMOST_PERFECT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ALMOST_PERFECT, vec![obj(bears)]);
    assert_eq!(pt(&s, bears), (10, 11), "counters still apply");
    assert!(indestructible(&s, bears));
}

// ----- Alpha Deathclaw ----------------------------------------------------

#[test]
fn alpha_deathclaw_destroys_on_entering_and_on_becoming_monstrous() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(P0, &[ALPHA_DEATHCLAW])
        .battlefield(P1, &[FOREST, HILL_GIANT])
        .build();
    let (forest, giant) = (bf(&s, P1, &FOREST), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &ALPHA_DEATHCLAW, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some(), "any permanent");
    let claw = bf(&s, P0, &ALPHA_DEATHCLAW);
    let go = |s: &GameState| {
        let i = ability_index(s, claw, "Monstrosity 4");
        resolve_top(&activate(s, P0, claw, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = go(&s);
    assert_eq!(pt(&s, claw), (10, 10));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // Already monstrous: nothing happens.
    let s = go(&s);
    assert_eq!(pt(&s, claw), (10, 10));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Arcade Gannon ------------------------------------------------------

#[test]
fn arcade_gannon_loots_and_puts_a_quest_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCADE_GANNON])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let g = bf(&s, P0, &ARCADE_GANNON);
    let i = ability_index(&s, g, "Draw a card");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(hand(&s, P0), 1);
    assert_eq!(named_counters(&s, g, "quest"), 1);
}

/// Artifact or Human, mana value up to the quest counters, once, on your
/// turn, paying its cost.
#[test]
fn arcade_gannon_casts_one_artifact_or_human_from_the_graveyard() {
    let sc = |p: PlayerId| {
        plenty(Scenario::new(), P0)
            .active_player(p)
            .battlefield(P0, &[ARCADE_GANNON])
            .counters(P0, &ARCADE_GANNON, quest(), 1)
            .graveyard(P0, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS, HOWLING_MINE])
            .card_in_graveyard(P0, creature("test-h", "Hum", "{W}", &["Human"], 1, 1))
            .card_in_graveyard(P0, creature("test-e", "Elf", "{G}", &["Elf"], 1, 1))
            .build()
    };
    let s = sc(P0);
    let from = |s: &GameState, c: &OracleId, pay: Payment| {
        cast_from(s, P0, s.find_in_graveyard(P0, c).unwrap(), vec![], pay)
    };
    let hum = OracleId::new("test-h");
    let elf = OracleId::new("test-e");
    assert!(from(&s, &elf, Payment::from_pool()).is_err(), "neither");
    assert!(
        from(&s, &HOWLING_MINE, Payment::from_pool()).is_err(),
        "mana value 2"
    );
    assert!(from(&s, &hum, Payment::from_pool()).is_ok());
    let t = from(&s, &SOL_RING, Payment::from_pool()).unwrap();
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(
        from(&t, &ORNITHOPTER, Payment::from_pool()).is_err(),
        "once each turn"
    );
    // Not on the opponent's turn, even with flash (Ornithopter has none, so
    // a creature with flash).
    let flash =
        creature("test-f", "Quick", "{W}", &["Human"], 1, 1).with_keywords(&[Keyword::Flash]);
    for (active, ok) in [(P0, true), (P1, false)] {
        let s = plenty(Scenario::new(), P0)
            .active_player(active)
            .battlefield(P0, &[ARCADE_GANNON])
            .counters(P0, &ARCADE_GANNON, quest(), 1)
            .card_in_graveyard(P0, flash.clone())
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let r = from(&s, &OracleId::new("test-f"), Payment::from_pool());
        assert_eq!(r.is_ok(), ok, "{active:?}");
    }
}

// ----- Armory Paladin -----------------------------------------------------

#[test]
fn armory_paladin_exiles_a_card_to_play_for_an_aura_or_equipment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ARMORY_PALADIN])
        .hand(P0, &[BONESPLITTER, HOLY_STRENGTH, SOL_RING])
        .library(P0, &[FOREST, SHOCK, SHOCK, SHOCK, SHOCK])
        .unknown_library(P1, 3)
        .build();
    let pal = bf(&s, P0, &ARMORY_PALADIN);
    let t = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(t.stack.len(), 1, "neither an Aura nor an Equipment");
    let t = cast(&s, P0, &HOLY_STRENGTH, vec![obj(pal)], Payment::from_pool());
    assert_eq!(t.stack.len(), 2);
    let s = settle(&cast(&s, P0, &BONESPLITTER, vec![], Payment::from_pool()));
    let forest = exiled(&s, &FOREST);
    let t = act(&s, GameAction::play_land(P0, forest).build());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
    // Until the end of your next turn.
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    let t = act(&next, GameAction::play_land(P0, forest).build());
    assert!(t.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Atomize, Electrosiphon ---------------------------------------------

#[test]
fn atomize_destroys_a_nonland_permanent_and_proliferates() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ATOMIZE])
        .battlefield(P1, &[FOREST, SOL_RING])
        .build();
    let s = with_energy(s, P0, 1);
    let (forest, ring) = (bf(&s, P1, &FOREST), bf(&s, P1, &SOL_RING));
    assert!(try_cast(&s, P0, &ATOMIZE, vec![obj(forest)], Payment::from_pool()).is_err());
    let s = play(&s, P0, &ATOMIZE, vec![obj(ring)]);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).energy(), 2);
}

/// X counts as the value chosen for it.
#[test]
fn electrosiphon_gives_energy_equal_to_the_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[ELECTROSIPHON, BLAZE])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = plenty_pool(&s);
    let blaze = spell_at(&s, 0);
    let s = play(&s, P0, &ELECTROSIPHON, vec![obj(blaze)]);
    assert!(s.stack.is_empty());
    assert_eq!(life(&s, P1), 20);
    assert_eq!(s.player(P0).energy(), 4, "X is 3, plus {{R}}");
}

/// Two blue and a red more in P0's pool.
fn plenty_pool(s: &GameState) -> GameState {
    let mut s = s.clone();
    let pool = &mut s.player_mut(P0).mana_pool;
    for m in [ManaType::Blue, ManaType::Blue, ManaType::Red] {
        pool.add(m, 1);
    }
    s
}

// ----- Cait, Cage Brawler -------------------------------------------------

/// Counters if your discarded card has the greatest mana value or is tied.
#[test]
fn cait_cage_brawler_brawls_with_mana_values() {
    for (mine, theirs, counters) in [
        (HILL_GIANT, GRIZZLY_BEARS, 2),
        (GRIZZLY_BEARS, HILL_GIANT, 0),
        (GRIZZLY_BEARS, SOL_RING, 2),
        (HILL_GIANT, HILL_GIANT, 2),
    ] {
        let s = combat()
            .battlefield(P0, &[CAIT_CAGE_BRAWLER])
            .hand(P0, std::slice::from_ref(&mine))
            .hand(P1, std::slice::from_ref(&theirs))
            .library(P0, &[FOREST])
            .library(P1, &[ISLAND])
            .build();
        let cait = bf(&s, P0, &CAIT_CAGE_BRAWLER);
        assert!(indestructible(&s, cait), "your turn");
        let s = resolve_top(&attack(&s, P0, &[cait], P1));
        let s = choose(&s, P0, vec![s.find_in_hand(P0, &mine).unwrap()]);
        let s = choose(&s, P1, vec![s.find_in_hand(P1, &theirs).unwrap()]);
        assert_eq!((hand(&s, P0), hand(&s, P1)), (1, 1), "each drew first");
        assert!(s.find_in_graveyard(P0, &mine).is_some());
        assert!(s.find_in_graveyard(P1, &theirs).is_some());
        assert_eq!(plus(&s, cait), counters);
    }
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CAIT_CAGE_BRAWLER])
        .build();
    assert!(!indestructible(&s, bf(&s, P0, &CAIT_CAGE_BRAWLER)));
}

// ----- Colonel Autumn -----------------------------------------------------

#[test]
fn colonel_autumn_exploits_and_grows_your_creatures() {
    let sc = || {
        plenty(Scenario::new(), P0)
            .hand(P0, &[COLONEL_AUTUMN])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .build()
    };
    let s = sc();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = resolve_top(&play(&s, P0, &COLONEL_AUTUMN, vec![]));
    let no = choose(&s, P0, vec![]);
    assert!(no.stack.is_empty(), "nothing exploited");
    let s1 = resolve_top(&choose(&s, P0, vec![bears]));
    let colonel = bf(&s1, P0, &COLONEL_AUTUMN);
    assert_eq!((plus(&s1, colonel), plus(&s1, giant)), (1, 1));
    assert_eq!(plus(&s1, bf(&s1, P1, &SERRA_ANGEL)), 0);
    // Exploiting itself still triggers.
    let s2 = resolve_top(&choose(&s, P0, vec![colonel]));
    assert!(s2.find_in_graveyard(P0, &COLONEL_AUTUMN).is_some());
    assert_eq!((plus(&s2, bears), plus(&s2, giant)), (1, 1));
}

/// Other legendary creatures you control have exploit; others don't.
#[test]
fn colonel_autumn_gives_legendary_creatures_exploit() {
    let legend = creature("test-l", "Legend", "{G}", &["Bear"], 2, 2).legendary();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLONEL_AUTUMN])
        .card_in_hand(P0, legend)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &OracleId::new("test-l"), vec![]);
    let s = resolve_top(&s);
    let s = settle(&choose(&s, P0, vec![bears]));
    assert_eq!(plus(&s, bf(&s, P0, &COLONEL_AUTUMN)), 1);
    assert_eq!(plus(&s, named_on_bf(&s, P0, "Legend")), 1);
}

// ----- Contaminated Drink -------------------------------------------------

#[test]
fn contaminated_drink_draws_x_and_gives_half_rounded_up() {
    for (x, rads) in [(3, 2), (2, 1), (0, 0)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[CONTAMINATED_DRINK])
            .unknown_library(P0, 5)
            .build();
        let s = cast_x(&s, P0, &CONTAMINATED_DRINK, vec![], x, Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!((hand(&s, P0), rad(&s, P0)), (x as usize, rads));
        assert_eq!(rad(&s, P1), 0);
    }
}

// ----- Craig Boone, Novac Guard -------------------------------------------

/// Craig Boone and Grizzly Bears attack; the quest counters are put on and
/// the reflexive trigger's target chosen.
fn boone_attacks(target: Option<ObjectId>, s: &GameState) -> GameState {
    let team = [
        bf(s, P0, &CRAIG_BOONE_NOVAC_GUARD),
        bf(s, P0, &GRIZZLY_BEARS),
    ];
    let s = resolve_top(&attack(s, P0, &team, P1));
    assert_eq!(named_counters(&s, team[0], "quest"), 2);
    choose_targets(&s, P0, target.map(obj).into_iter().collect())
}

#[test]
fn craig_boone_novac_guard_shoots_unless_its_controller_is_shot() {
    let s = combat()
        .battlefield(P0, &[CRAIG_BOONE_NOVAC_GUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let alone = attack(&s, P0, &[bf(&s, P0, &CRAIG_BOONE_NOVAC_GUARD)], P1);
    assert!(alone.stack.is_empty(), "two or more creatures");
    let asked = resolve_top(&boone_attacks(Some(theirs), &s));
    let mut seen = vec![];
    for i in 0..2 {
        let t = option(&asked, P1, i);
        assert_eq!(life(&t, P0), 22, "lifelink");
        seen.push((
            life(&t, P1),
            t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        ));
    }
    seen.sort();
    assert_eq!(seen, vec![(18, false), (20, true)]);
    // No target: nothing is dealt.
    let none = resolve_top(&boone_attacks(None, &s));
    assert!(none.pending.is_none());
    assert_eq!((life(&none, P0), life(&none, P1)), (20, 20));
}

/// It deals damage equal to the counters it had when it left.
#[test]
fn craig_boone_novac_guard_uses_its_last_quest_counters() {
    let s = combat()
        .battlefield(P0, &[CRAIG_BOONE_NOVAC_GUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let (boone, angel) = (
        bf(&s, P0, &CRAIG_BOONE_NOVAC_GUARD),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = boone_attacks(Some(angel), &s);
    let s = play(&s, P0, &MURDER, vec![obj(boone)]);
    let s = resolve_top(&s);
    let dealt: Vec<(i32, i32)> = (0..2)
        .map(|i| option(&s, P1, i))
        .map(|t| (life(&t, P1), t.object(angel).unwrap().damage))
        .collect();
    assert!(
        dealt.contains(&(18, 0)) && dealt.contains(&(20, 2)),
        "{dealt:?}"
    );
}

/// Twice the counters: the reflexive ability triggers twice.
#[test]
fn craig_boone_novac_guard_triggers_for_every_two_counters() {
    let doubling = CardDefinition::enchantment(OracleId::new("test-d"), "Doubling", "{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::Any),
            instead: Instead::Double,
        }));
    let s = combat()
        .permanent(P0, doubling)
        .battlefield(P0, &[CRAIG_BOONE_NOVAC_GUARD, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let team = [
        bf(&s, P0, &CRAIG_BOONE_NOVAC_GUARD),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = resolve_top(&attack(&s, P0, &team, P1));
    assert_eq!(named_counters(&s, team[0], "quest"), 4);
    let angel = obj(bf(&s, P1, &SERRA_ANGEL));
    let s = choose_targets(&s, P0, vec![angel]);
    let s = choose_targets(&s, P0, vec![angel]);
    assert_eq!(s.stack.len(), 2);
}

// ----- Desdemona, Freedom's Edge ------------------------------------------

#[test]
fn desdemona_freedoms_edge_grants_escape_for_the_turn() {
    let s = combat()
        .battlefield(P0, &[DESDEMONA_FREEDOMS_EDGE])
        .battlefield(P0, &[FOREST, FOREST])
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST, ORNITHOPTER],
        )
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let des = bf(&s, P0, &DESDEMONA_FREEDOMS_EDGE);
    let gy = |s: &GameState, c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let s = attack(&s, P0, &[des], P1);
    let Some(Decision::TriggerTargets { .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    let refused = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(id)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(gy(&s, &HILL_GIANT)), "mana value 4, no artifact");
    assert!(refused(gy(&s, &FOREST)), "no creature card");
    let (bears, giant) = (gy(&s, &GRIZZLY_BEARS), gy(&s, &HILL_GIANT));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let lands: Vec<ObjectId> = main
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
        .map(|o| o.id)
        .collect();
    let paying = |others: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: others.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::tap(&lands)
    };
    assert!(cast_from(&main, P0, bears, vec![], paying(&[giant])).is_err());
    let forest = gy(&main, &FOREST);
    let done = resolve_top(&cast_from(&main, P0, bears, vec![], paying(&[giant, forest])).unwrap());
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(done.player(P0).graveyard.len(), 2);
    // Only this turn.
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&next, P0, bears, vec![], paying(&[giant, forest])).is_err());
}

/// An artifact creature card of any mana value will do.
#[test]
fn desdemona_freedoms_edge_targets_a_big_artifact_creature() {
    let mut golem = creature("test-g", "Golem", "{7}", &["Golem"], 5, 5);
    golem.types.push(CardType::Artifact);
    let s = combat()
        .battlefield(P0, &[DESDEMONA_FREEDOMS_EDGE])
        .card_in_graveyard(P0, golem)
        .graveyard(P0, &[HILL_GIANT])
        .build();
    let golem = s.find_in_graveyard(P0, &OracleId::new("test-g")).unwrap();
    let s = attack(&s, P0, &[bf(&s, P0, &DESDEMONA_FREEDOMS_EDGE)], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(golem)]));
    assert!(s.stack.is_empty());
}

// ----- Dr. Madison Li -----------------------------------------------------

#[test]
fn dr_madison_li_uses_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[DR_MADISON_LI, GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER])
        .graveyard(P0, &[SOL_RING, HILL_GIANT])
        .unknown_library(P0, 2)
        .build();
    let (li, bears) = (bf(&s, P0, &DR_MADISON_LI), bf(&s, P0, &GRIZZLY_BEARS));
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let t = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let t = resolve_top(&t);
    assert_eq!((t.player(P0).energy(), t.stack.len()), (1, 1));
    let go = |energy: u32, text: &str, targets: Vec<Target>| {
        let s = with_energy(s.clone(), P0, energy);
        let i = ability_index(&s, li, text);
        activate(&s, P0, li, i, targets, Payment::from_pool()).map(|s| resolve_top(&s))
    };
    let t = go(1, "+1/+0", vec![obj(bears)]).unwrap();
    assert_eq!(pt(&t, bears), (3, 2));
    assert!(t.has_keyword(bears, Keyword::Trample) && t.has_keyword(bears, Keyword::Haste));
    assert_eq!(t.player(P0).energy(), 0);
    assert!(go(2, "Draw a card", vec![]).is_err());
    let t = go(3, "Draw a card", vec![]).unwrap();
    assert_eq!(hand(&t, P0), 2);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(go(5, "Return target", vec![obj(giant)]).is_err());
    let t = go(5, "Return target", vec![obj(ring)]).unwrap();
    assert!(t.object(bf(&t, P0, &SOL_RING)).unwrap().tapped);
    assert!(t.object(li).unwrap().tapped);
}

// ----- Elder Arthur Maxson ------------------------------------------------

#[test]
fn elder_arthur_maxson_trains_tokens_and_sacrifices_another() {
    let mut token = creature("test-t", "Squire", "", &["Human"], 1, 1);
    token.is_token = true;
    let s = combat()
        .battlefield(P0, &[ELDER_ARTHUR_MAXSON, GRIZZLY_BEARS])
        .permanent(P0, token)
        .build();
    let (elder, bears) = (bf(&s, P0, &ELDER_ARTHUR_MAXSON), bf(&s, P0, &GRIZZLY_BEARS));
    let squire = named_on_bf(&s, P0, "Squire");
    let t = settle(&attack(&s, P0, &[elder, squire, bears], P1));
    assert_eq!((plus(&t, squire), plus(&t, bears)), (1, 0), "tokens only");
    let t = settle(&attack(&s, P0, &[squire], P1));
    assert_eq!(plus(&t, squire), 0, "no greater power");
    let i = ability_index(&t, elder, "Sacrifice another");
    assert!(activate(&t, P0, elder, i, vec![], sacrificing(elder)).is_err());
    let t = resolve_top(&activate(&t, P0, elder, i, vec![], sacrificing(bears)).unwrap());
    assert!(indestructible(&t, elder));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Elder Owyn Lyons ---------------------------------------------------

#[test]
fn elder_owyn_lyons_wards_artifacts_and_returns_them() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELDER_OWYN_LYONS, MURDER])
        .graveyard(P0, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let gy = |s: &GameState, c: &OracleId| obj(s.find_in_graveyard(P0, c).unwrap());
    let s = play(&s, P0, &ELDER_OWYN_LYONS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![gy(&s, &SOL_RING)]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let elder = bf(&s, P0, &ELDER_OWYN_LYONS);
    let s = play(&s, P0, &MURDER, vec![obj(elder)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![gy(&s, &ORNITHOPTER)]));
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELDER_OWYN_LYONS, ORNITHOPTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let elder = bf(&s, P0, &ELDER_OWYN_LYONS);
    let bolt = |t| cast(&s, P1, &LIGHTNING_BOLT, vec![obj(t)], Payment::from_pool());
    assert_eq!(bolt(elder).stack.len(), 1, "it isn't an artifact");
    let t = settle(&bolt(thopter));
    let t = if t.pending.is_some() {
        settle(&pay(&t, P1, None))
    } else {
        t
    };
    assert!(
        t.find_on_battlefield(P0, &ORNITHOPTER).is_some(),
        "countered"
    );
}

// ----- Inventory Management -----------------------------------------------

/// Each Aura and Equipment may be attached; one that can't be attached to a
/// creature isn't offered it.
#[test]
fn inventory_management_moves_auras_and_equipment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INVENTORY_MANAGEMENT, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, BONESPLITTER])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(&s, P0, &INVENTORY_MANAGEMENT, vec![], Payment::from_pool());
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "split second"
    );
    let asked = resolve_top(&s);
    let Some(Decision::EffectChoice { .. }) = &asked.pending else {
        panic!("{:?}", asked.pending)
    };
    let t = choose(&choose(&asked, P0, vec![giant]), P0, vec![giant]);
    assert!(t.pending.is_none());
    assert_eq!(pt(&t, giant), (6, 5));
    // "You may": none stays where it was.
    let t = choose(&choose(&asked, P0, vec![]), P0, vec![]);
    assert_eq!(pt(&t, giant), (3, 3));
    assert_eq!(pt(&t, bf(&t, P0, &GRIZZLY_BEARS)), (3, 4));
    let angel = bf(&asked, P1, &SERRA_ANGEL);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![angel],
    };
    assert!(apply(&asked, refused, &ApplyFlags::NONE).is_err());
}

// ----- Kellogg, Dangerous Mind --------------------------------------------

#[test]
fn kellogg_dangerous_mind_makes_treasure_and_buys_creatures() {
    let s = combat().battlefield(P0, &[KELLOGG_DANGEROUS_MIND]).build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &KELLOGG_DANGEROUS_MIND)], P1));
    assert_eq!(tokens_named(&s, P0, "Treasure").len(), 1);

    let mut sc = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KELLOGG_DANGEROUS_MIND])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[SERRA_ANGEL]);
    for _ in 0..5 {
        sc = sc.permanent(P0, treasure());
    }
    let s = sc.build();
    let (kellogg, angel) = (
        bf(&s, P0, &KELLOGG_DANGEROUS_MIND),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let i = ability_index(&s, kellogg, "Sacrifice five");
    let gold = tokens_named(&s, P0, "Treasure");
    let paying = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let mut four = gold[..4].to_vec();
    four.push(gold[0]);
    for bad in [&gold[..4], &four[..]] {
        assert!(activate(&s, P0, kellogg, i, vec![obj(angel)], paying(bad)).is_err());
    }
    let on_stack = activate(&s, P0, kellogg, i, vec![obj(angel)], paying(&gold)).unwrap();
    assert!(tokens_named(&on_stack, P0, "Treasure").is_empty());
    let s = resolve_top(&on_stack);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    let s = play(&s, P0, &MURDER, vec![obj(kellogg)]);
    assert_eq!(s.object(angel).unwrap().controller, P1, "Kellogg is gone");
    // Gone before it resolves: no control at all.
    let s = play(&on_stack, P0, &MURDER, vec![obj(kellogg)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().controller, P1);
}

// ----- Legate Lanius, Caesar's Ace ----------------------------------------

#[test]
fn legate_lanius_caesars_ace_decimates() {
    for (n, sacrificed) in [(0usize, 0usize), (1, 1), (10, 1), (11, 2)] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[LEGATE_LANIUS_CAESARS_ACE])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &vec![GRIZZLY_BEARS; n])
            .build();
        let theirs: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1)
            .map(|o| o.id)
            .collect();
        let s = resolve_top(&play(&s, P0, &LEGATE_LANIUS_CAESARS_ACE, vec![]));
        let s = if s.pending.is_some() {
            choose(&s, P1, theirs[..sacrificed].to_vec())
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(s.player(P1).graveyard.len(), sacrificed, "of {n}");
        assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
        let lanius = bf(&s, P0, &LEGATE_LANIUS_CAESARS_ACE);
        assert_eq!(plus(&s, lanius), sacrificed as u32, "for each one");
    }
}

// ----- Liberty Prime, Recharged -------------------------------------------

#[test]
fn liberty_prime_recharged_needs_energy_to_fight() {
    let s = combat().battlefield(P0, &[LIBERTY_PRIME_RECHARGED]).build();
    let prime = bf(&s, P0, &LIBERTY_PRIME_RECHARGED);
    let broke = settle(&attack(&with_energy(s.clone(), P0, 1), P0, &[prime], P1));
    let broke = if broke.pending.is_some() {
        option(&broke, P0, 1)
    } else {
        broke
    };
    assert!(
        broke
            .find_in_graveyard(P0, &LIBERTY_PRIME_RECHARGED)
            .is_some()
    );
    let asked = settle(&attack(&with_energy(s, P0, 2), P0, &[prime], P1));
    assert!(asked.pending.is_some());
    let paid = option(&asked, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert!(
        paid.find_on_battlefield(P0, &LIBERTY_PRIME_RECHARGED)
            .is_some()
    );
    let not = option(&asked, P0, 1);
    assert_eq!(not.player(P0).energy(), 2);
    assert!(
        not.find_in_graveyard(P0, &LIBERTY_PRIME_RECHARGED)
            .is_some()
    );
    // Blocking triggers it too.
    let s = combat()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[LIBERTY_PRIME_RECHARGED])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let prime = bf(&s, P0, &LIBERTY_PRIME_RECHARGED);
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = settle(&block(&s, P0, prime, bears));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &LIBERTY_PRIME_RECHARGED).is_some());
}

#[test]
fn liberty_prime_recharged_recharges() {
    let s = Scenario::new()
        .battlefield(P0, &[LIBERTY_PRIME_RECHARGED, SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let prime = bf(&s, P0, &LIBERTY_PRIME_RECHARGED);
    let i = ability_index(&s, prime, "Sacrifice an artifact");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, prime, i, vec![], sacrificing(bears)).is_err());
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&activate(&s, P0, prime, i, vec![], sacrificing(ring)).unwrap());
    assert_eq!((s.player(P0).energy(), hand(&s, P0)), (2, 1));
}

// ----- MacCready, Lamplight Mayor -----------------------------------------

#[test]
fn maccready_lamplight_mayor_gives_skulk_to_the_small() {
    let s = combat()
        .battlefield(P0, &[MACCREADY_LAMPLIGHT_MAYOR, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let (their_giant, their_bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[bears, giant], P1);
    assert_eq!(s.stack.len(), 1, "power 3 doesn't trigger");
    let s = to_declare_blockers(&settle(&s));
    assert!(try_declare_blocks(&s, P1, &[(their_giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(their_giant, giant)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(their_bears, bears)]).is_ok());
}

#[test]
fn maccready_lamplight_mayor_drains_big_attackers() {
    let s = combat()
        .active_player(P1)
        .battlefield(P0, &[MACCREADY_LAMPLIGHT_MAYOR])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let team = [bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT)];
    let s = attack(&s, P1, &team, P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

// ----- Marcus, Mutant Mayor -----------------------------------------------

#[test]
fn marcus_mutant_mayor_grows_then_draws() {
    let s = combat()
        .battlefield(P0, &[MARCUS_MUTANT_MAYOR, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = settle(&advance_until(&s, |s| s.stack.len() == 2));
    assert_eq!((plus(&s, bears), plus(&s, giant)), (1, 1));
    assert_eq!(hand(&s, P0), 1);
}

/// The creature as it last existed, once it's gone (608.2h).
#[test]
fn marcus_mutant_mayor_draws_for_a_creature_that_left() {
    for (counters, cards) in [(1, 1), (0, 0)] {
        let s = combat()
            .battlefield(P0, &[MARCUS_MUTANT_MAYOR, HILL_GIANT])
            .battlefield(P0, &[MOUNTAIN])
            .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, counters)
            .hand(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 3)
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        let mountain = bf(&s, P0, &MOUNTAIN);
        let s = attack(&s, P0, &[giant], P1);
        let mut s = advance_until(&s, |s| s.stack.len() == 1);
        s.object_mut(giant).unwrap().damage = 1;
        let bolt = vec![obj(giant)];
        let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::tap(&[mountain]));
        let s = resolve_top(&s);
        assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
        let s = resolve_top(&s);
        assert_eq!(hand(&s, P0), cards);
    }
}

// ----- Mutational Advantage -----------------------------------------------

/// The permanents are those with counters as it resolves; only those.
#[test]
fn mutational_advantage_protects_what_has_counters_now() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MUTATIONAL_ADVANTAGE, SHOCK, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SERRA_ANGEL));
    let s = play(&s, P0, &MUTATIONAL_ADVANTAGE, vec![]);
    let mut s = choose_targets(&s, P0, vec![obj(bears)]);
    assert_eq!(plus(&s, bears), 2);
    assert!(indestructible(&s, bears) && s.has_keyword(bears, Keyword::Hexproof));
    assert!(!indestructible(&s, angel) && !s.has_keyword(angel, Keyword::Hexproof));
    // Counters gained or lost later change nothing.
    for (id, n) in [(bears, 0), (angel, 1)] {
        let o = s.object_mut(id).unwrap();
        o.counters.clear();
        if n > 0 {
            o.counters.insert(CounterKind::PlusOnePlusOne, n);
        }
    }
    let s = play(&s, P0, &SHOCK, vec![obj(bears)]);
    let s = play(&s, P0, &SHOCK, vec![obj(angel)]);
    assert_eq!(s.object(bears).unwrap().damage, 0, "prevented");
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

// ----- Nightkin Ambusher --------------------------------------------------

#[test]
fn nightkin_ambusher_irradiates_and_sneaks_past() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NIGHTKIN_AMBUSHER])
        .build();
    let s = play(&s, P0, &NIGHTKIN_AMBUSHER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((rad(&s, P0), rad(&s, P1)), (0, 4));
    for (mine, theirs, blockable) in [(0, 0, true), (0, 1, false), (2, 0, true)] {
        let mut s = combat()
            .battlefield(P0, &[NIGHTKIN_AMBUSHER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        s.player_mut(P0).set_counter(CounterKind::rad(), mine);
        s.player_mut(P1).set_counter(CounterKind::rad(), theirs);
        let nk = bf(&s, P0, &NIGHTKIN_AMBUSHER);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[nk], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, nk)]).is_ok(),
            blockable
        );
    }
}

// ----- Paladin Elizabeth Taggerdy -----------------------------------------

#[test]
fn paladin_elizabeth_taggerdy_brings_a_creature_to_the_fight() {
    let s = combat()
        .battlefield(P0, &[PALADIN_ELIZABETH_TAGGERDY, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[HILL_GIANT, SOL_RING, ORNITHOPTER])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let team = [
        bf(&s, P0, &PALADIN_ELIZABETH_TAGGERDY),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
    ];
    assert!(attack(&s, P0, &team[..2], P1).stack.is_empty());
    let asked = resolve_top(&attack(&s, P0, &team, P1));
    assert_eq!(hand(&asked, P0), 4, "drew first");
    let held = |c: &OracleId| asked.find_in_hand(P0, c).unwrap();
    for wrong in [HILL_GIANT, SOL_RING] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![held(&wrong)],
        };
        assert!(apply(&asked, action, &ApplyFlags::NONE).is_err());
    }
    let t = choose(&asked, P0, vec![held(&GRIZZLY_BEARS)]);
    let new = t
        .permanents()
        .find(|o| o.card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS) && o.id != team[1])
        .unwrap();
    assert!(new.tapped && attacking(&t, new.id));
    let t = choose(&asked, P0, vec![]);
    assert_eq!(hand(&t, P0), 4);
}

// ----- Raul, Trouble Shooter ----------------------------------------------

#[test]
fn raul_trouble_shooter_casts_one_milled_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RAUL_TROUBLE_SHOOTER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SOL_RING, FOREST])
        .library(P1, &[ORNITHOPTER, FOREST])
        .build();
    let raul = bf(&s, P0, &RAUL_TROUBLE_SHOOTER);
    let from = |s: &GameState, p: PlayerId, c: &OracleId| {
        let id = s.find_in_graveyard(p, c).unwrap();
        cast_from(s, P0, id, vec![], Payment::from_pool())
    };
    let i = ability_index(&s, raul, "mills a card");
    let s = resolve_top(&activate(&s, P0, raul, i, vec![], Payment::from_pool()).unwrap());
    assert!(from(&s, P0, &GRIZZLY_BEARS).is_err(), "wasn't milled");
    assert!(from(&s, P1, &ORNITHOPTER).is_err(), "your graveyard");
    let t = resolve_top(&from(&s, P0, &SOL_RING).unwrap());
    assert!(t.find_on_battlefield(P0, &SOL_RING).is_some());

    // Once each turn; and only cards milled this turn.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RAUL_TROUBLE_SHOOTER, MILLSTONE])
        .library(P0, &[SOL_RING, ORNITHOPTER, FOREST, FOREST])
        .unknown_library(P1, 4)
        .build();
    let stone = bf(&s, P0, &MILLSTONE);
    let s = activate(
        &s,
        P0,
        stone,
        0,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let t = resolve_top(&from(&s, P0, &SOL_RING).unwrap());
    assert!(from(&t, P0, &ORNITHOPTER).is_err(), "once each turn");
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    assert!(from(&next, P0, &ORNITHOPTER).is_err(), "milled last turn");
}

// ----- Rex, Cyber-Hound ---------------------------------------------------

#[test]
fn rex_cyber_hound_hits_and_uses_brains() {
    let s = combat()
        .battlefield(P0, &[REX_CYBER_HOUND])
        .unknown_library(P1, 5)
        .build();
    let s = settle(&hit_unblocked(&s, bf(&s, P0, &REX_CYBER_HOUND)));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).energy(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[REX_CYBER_HOUND])
        .graveyard(P1, &[PRODIGAL_SORCERER, SOL_RING])
        .build();
    let s = with_energy(s, P0, 2);
    let rex = bf(&s, P0, &REX_CYBER_HOUND);
    let i = ability_index(&s, rex, "Choose target creature card");
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let tim = s.find_in_graveyard(P1, &PRODIGAL_SORCERER).unwrap();
    assert!(activate(&s, P0, rex, i, vec![obj(ring)], Payment::from_pool()).is_err());
    let s = activate(&s, P0, rex, i, vec![obj(tim)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let brain = exiled(&s, &PRODIGAL_SORCERER);
    assert_eq!(named_counters(&s, brain, "brain"), 1);
    let ping = ability_index(&s, rex, "1 damage");
    let hit = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, rex, ping, hit, Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 19);
    assert!(s.object(rex).unwrap().tapped);
}

// ----- Sentinel Sarah Lyons -----------------------------------------------

#[test]
fn sentinel_sarah_lyons_needs_a_new_artifact_and_a_battalion() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINEL_SARAH_LYONS, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ORNITHOPTER])
        .build();
    let (sarah, bears) = (
        bf(&s, P0, &SENTINEL_SARAH_LYONS),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert_eq!(pt(&s, bears), (2, 2));
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!((pt(&s, sarah), pt(&s, bears)), ((6, 6), (4, 4)));
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (2, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));

    let s = combat()
        .battlefield(
            P0,
            &[SENTINEL_SARAH_LYONS, GRIZZLY_BEARS, ORNITHOPTER, SOL_RING],
        )
        .battlefield(P1, &[SOL_RING])
        .build();
    let team = [
        bf(&s, P0, &SENTINEL_SARAH_LYONS),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &ORNITHOPTER),
    ];
    assert!(attack(&s, P0, &team[..2], P1).stack.is_empty());
    let s = attack(&s, P0, &team, P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
}

// ----- Shaun, Father of Synths --------------------------------------------

#[test]
fn shaun_father_of_synths_copies_a_legend_and_exiles_the_synths() {
    let legend = creature("test-l", "Legend", "{G}", &["Bear"], 2, 2).legendary();
    let s = combat()
        .battlefield(P0, &[SHAUN_FATHER_OF_SYNTHS, GRIZZLY_BEARS])
        .permanent(P0, legend)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let shaun = bf(&s, P0, &SHAUN_FATHER_OF_SYNTHS);
    let legend = named_on_bf(&s, P0, "Legend");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Neither Shaun nor a nonlegendary creature.
    let none = attack(&s, P0, &[shaun, bears], P1);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let s = attack(&s, P0, &[legend, bears], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(legend)])
    } else {
        s
    };
    let asked = resolve_top(&s);
    assert!(tokens_named(&option(&asked, P0, 0), P0, "Legend").is_empty());
    let s = option(&asked, P0, 1);
    let synth = tokens_named(&s, P0, "Legend")[0];
    let c = s.characteristics(synth).unwrap();
    assert!(s.object(synth).unwrap().tapped && attacking(&s, synth));
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert!(c.has_subtype("Synth") && c.has_subtype("Bear"));
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert!(s.object(legend).is_some(), "no legend rule");
    let s = settle(&play(&s, P0, &MURDER, vec![obj(shaun)]));
    assert!(tokens_named(&s, P0, "Legend").is_empty());
    assert!(s.object(legend).unwrap().zone == Zone::Battlefield);
}

// ----- The Master, Transcendent -------------------------------------------

#[test]
fn the_master_transcendent_gives_rads_and_mutates_the_milled() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_MASTER_TRANSCENDENT])
        .build();
    let s = play(&s, P0, &THE_MASTER_TRANSCENDENT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!((rad(&s, P0), rad(&s, P1)), (2, 0));

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_MASTER_TRANSCENDENT, MILLSTONE])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let (master, stone) = (bf(&s, P0, &THE_MASTER_TRANSCENDENT), bf(&s, P0, &MILLSTONE));
    let s = activate(
        &s,
        P0,
        stone,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let i = ability_index(&s, master, "milled this turn");
    let up = |c: &OracleId| {
        let id = s.find_in_graveyard(P1, c).unwrap();
        activate(&s, P0, master, i, vec![obj(id)], Payment::from_pool())
    };
    assert!(up(&GRIZZLY_BEARS).is_err(), "not milled this turn");
    assert!(up(&FOREST).is_err(), "not a creature card");
    let s = resolve_top(&up(&SERRA_ANGEL).unwrap());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let c = s.characteristics(angel).unwrap();
    assert_eq!(pt(&s, angel), (3, 3));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.has_subtype("Mutant") && !c.has_subtype("Angel"));
    assert!(s.has_keyword(angel, Keyword::Flying), "keeps its abilities");
}

// ----- The Nipton Lottery -------------------------------------------------

#[test]
fn the_nipton_lottery_spares_one_creature() {
    let mut winners = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = plenty(Scenario::new().seed(seed), P0)
            .hand(P0, &[THE_NIPTON_LOTTERY])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[HILL_GIANT, SERRA_ANGEL])
            .battlefield(P1, &[FOREST])
            .build();
        let s = play(&s, P0, &THE_NIPTON_LOTTERY, vec![]);
        let left: Vec<_> = s
            .permanents()
            .filter(|o| o.card.is_creature())
            .cloned()
            .collect();
        assert_eq!(left.len(), 1);
        let winner = &left[0];
        assert!(winner.controller == P0 && !winner.tapped);
        assert!(s.has_keyword(winner.id, Keyword::Haste));
        winners.insert(winner.card.name.to_string());
        let owner = winner.owner;
        let end = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(end.object(winner.id).unwrap().controller, P0);
        if owner == P1 {
            let s = plenty_library(&end);
            let next = advance_until(&s, |s| s.turn.active_player == P1);
            assert_eq!(next.object(winner.id).unwrap().controller, P1);
        }
    }
    assert!(winners.len() > 1, "at random: {winners:?}");
}

/// The state itself: P1's next turn is stopped at before their draw.
fn plenty_library(s: &GameState) -> GameState {
    s.clone()
}

// ----- The Wise Mothman ---------------------------------------------------

#[test]
fn the_wise_mothman_feeds_on_milled_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_WISE_MOTHMAN])
        .build();
    let s = resolve_top(&play(&s, P0, &THE_WISE_MOTHMAN, vec![]));
    assert_eq!((rad(&s, P0), rad(&s, P1)), (1, 1));

    let s = combat().battlefield(P0, &[THE_WISE_MOTHMAN]).build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &THE_WISE_MOTHMAN)], P1));
    assert_eq!((rad(&s, P0), rad(&s, P1)), (1, 1));

    // Millstone mills two: X is the number of nonland cards.
    for (library, x) in [
        ([SOL_RING, SHOCK], 2),
        ([SOL_RING, FOREST], 1),
        ([FOREST, FOREST], 0),
    ] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[THE_WISE_MOTHMAN, MILLSTONE, GRIZZLY_BEARS])
            .library(P1, &library)
            .build();
        let stone = bf(&s, P0, &MILLSTONE);
        let team = [
            obj(bf(&s, P0, &GRIZZLY_BEARS)),
            obj(bf(&s, P0, &THE_WISE_MOTHMAN)),
        ];
        let s = activate(
            &s,
            P0,
            stone,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        if x == 0 {
            assert!(s.stack.is_empty() && s.pending.is_none());
            continue;
        }
        let pick = |n: usize| GameAction::ChooseTargets {
            player: P0,
            targets: team[..n].to_vec(),
        };
        assert_eq!(apply(&s, pick(2), &ApplyFlags::NONE).is_ok(), x == 2);
        let t = resolve_top(&act(&s, pick(x)));
        for (i, target) in team.iter().enumerate() {
            let Target::Object(id) = target else {
                unreachable!()
            };
            assert_eq!(plus(&t, *id), u32::from(i < x));
        }
        assert!(apply(&s, pick(0), &ApplyFlags::NONE).is_ok(), "up to");
    }
}

// ----- Vault 112: Sadistic Simulation -------------------------------------

#[test]
fn vault_112_sadistic_simulation_stuns_and_plays_a_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VAULT_112_SADISTIC_SIMULATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &VAULT_112_SADISTIC_SIMULATION, vec![]);
    let t = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(t.player(P0).energy(), 2, "up to one target");
    let t = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let o = t.object(bears).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".to_string())), 1);
    assert_eq!(t.player(P0).energy(), 2);
}

/// Chapter III: energy paid is cards exiled, one of which may be played.
#[test]
fn vault_112_sadistic_simulation_third_chapter() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[VAULT_112_SADISTIC_SIMULATION])
        .counters(P0, &VAULT_112_SADISTIC_SIMULATION, CounterKind::lore(), 1)
        .library(P0, &[HILL_GIANT, HILL_GIANT, FOREST, FOREST])
        .build();
    let s = with_energy(s, P0, 4);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let asked = resolve_top(&s);
    let pay_n = |n: u32| {
        (0..5)
            .map(|i| option(&asked, P0, i))
            .find(|t| t.player(P0).energy() == 4 - n)
            .unwrap()
    };
    let t = pay_n(0);
    assert!(t.exile.is_empty() && t.pending.is_none());
    let t = pay_n(4);
    assert_eq!(t.exile.len(), 4);
    let (giant, forest) = (exiled(&t, &HILL_GIANT), exiled(&t, &FOREST));
    let cast = cast_from(&t, P0, giant, vec![], free()).unwrap();
    assert!(cast.pending.is_none(), "only one of them");
    let cast = settle(&cast);
    assert!(cast.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(cast.exile.len(), 3);
    let played = act(&t, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    assert!(played.pending.is_none(), "only one of them");
    let declined = option(&t, P0, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.exile.len(), 4);
    let t = pay_n(1);
    assert_eq!(t.exile.len(), 1);
}

// ----- Vault 87: Forced Evolution -----------------------------------------

#[test]
fn vault_87_forced_evolution_takes_and_evolves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VAULT_87_FORCED_EVOLUTION])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, creature("test-m", "Mutie", "{G}", &["Mutant"], 5, 5))
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let mutie = named_on_bf(&s, P1, "Mutie");
    let s = play(&s, P0, &VAULT_87_FORCED_EVOLUTION, vec![]);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(mutie)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(angel)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    let asks = |s: &GameState| matches!(s.pending, Some(Decision::TriggerTargets { .. }));
    let s = advance_until(&s, |s| asks(s) || !s.stack.is_empty());
    let s = if asks(&s) {
        choose_targets(&s, P0, vec![obj(angel)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus(&s, angel), 1);
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Mutant") && c.has_subtype("Angel"));
    // III: the greatest power among Mutants you control, not theirs.
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.turn.number > 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let before = hand(&s, P0);
    let s = resolve_top(&s);
    if plus(&s, angel) == 1 && hand(&s, P0) == before {
        panic!("chapter III drew nothing");
    }
    assert_eq!(hand(&s, P0) - before, 5);
    // The Saga is sacrificed: the Angel goes back.
    let s = act(&s, GameAction::pass(s.priority.unwrap()));
    assert!(
        s.find_in_graveyard(P0, &VAULT_87_FORCED_EVOLUTION)
            .is_some()
    );
    assert_eq!(s.object(angel).unwrap().controller, P1);
}

// ----- White Glove Gourmand -----------------------------------------------

#[test]
fn white_glove_gourmand_cooks_when_another_human_died() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WHITE_GLOVE_GOURMAND, SHOCK])
        .build();
    let s = resolve_top(&play(&s, P0, &WHITE_GLOVE_GOURMAND, vec![]));
    let soldiers = tokens_named(&s, P0, "Human Soldier");
    assert_eq!(soldiers.len(), 2);
    let quiet = through_end_step(&s);
    assert!(tokens_named(&quiet, P0, "Food").is_empty());
    let s = play(&s, P0, &SHOCK, vec![obj(soldiers[0])]);
    let s = through_end_step(&s);
    assert_eq!(tokens_named(&s, P0, "Food").len(), 1);
    // Not a Human, nor an opponent's.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WHITE_GLOVE_GOURMAND, GRIZZLY_BEARS])
        .permanent(P1, creature("test-h", "Hum", "{W}", &["Human"], 1, 1))
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let s = play(&s, P0, &SHOCK, vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]);
    let s = play(&s, P0, &SHOCK, vec![obj(named_on_bf(&s, P1, "Hum"))]);
    let s = through_end_step(&s);
    assert!(tokens_named(&s, P0, "Food").is_empty());
}

// ----- Young Deathclaws ---------------------------------------------------

#[test]
fn young_deathclaws_lets_creature_cards_scavenge() {
    let sc = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[YOUNG_DEATHCLAWS])
            .graveyard(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    for (mana, ok) in [(3, false), (4, true)] {
        let s = sc(mana);
        let claws = bf(&s, P0, &YOUNG_DEATHCLAWS);
        let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let i = ability_index(&s, giant, "Scavenge");
        let r = activate(&s, P0, giant, i, vec![obj(claws)], Payment::from_pool());
        assert_eq!(r.is_ok(), ok, "its mana cost, {{3}}{{R}}");
        if let Ok(s) = r {
            assert_eq!(plus(&resolve_top(&s), claws), 3);
        }
    }
}

// ----- Boomer Scrapper ----------------------------------------------------

#[test]
fn boomer_scrapper_makes_junk_and_grows_as_tokens_leave() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BOOMER_SCRAPPER])
        .library(P0, &[FOREST, FOREST])
        .permanent(P1, treasure())
        .build();
    let s = resolve_top(&play(&s, P0, &BOOMER_SCRAPPER, vec![]));
    assert_eq!(life(&s, P0), 19);
    let boomer = bf(&s, P0, &BOOMER_SCRAPPER);
    let junk = tokens_named(&s, P0, "Junk")[0];
    let i = ability_index(&s, junk, "Exile the top card");
    let s = activate(&s, P0, junk, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "sacrificed as a cost");
    let s = settle(&s);
    assert_eq!(plus(&s, boomer), 1);
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &FOREST)).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    let s = combat().battlefield(P0, &[BOOMER_SCRAPPER]).build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &BOOMER_SCRAPPER)], P1));
    assert_eq!((life(&s, P0), tokens_named(&s, P0, "Junk").len()), (19, 1));
}

// ----- Caesar, Legion's Emperor -------------------------------------------

#[test]
fn caesar_legions_emperor_sacrifices_for_two_modes() {
    let s = combat()
        .battlefield(P0, &[CAESAR_LEGIONS_EMPEROR, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let (caesar, bears) = (
        bf(&s, P0, &CAESAR_LEGIONS_EMPEROR),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let asked = resolve_top(&attack(&s, P0, &[caesar], P1));
    let no = choose(&asked, P0, vec![]);
    assert!(no.stack.is_empty() && no.pending.is_none());
    let itself = GameAction::ChooseObjects {
        player: P0,
        objects: vec![caesar],
    };
    assert!(apply(&asked, itself, &ApplyFlags::NONE).is_err());
    let s = choose(&asked, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Soldiers and damage: the Soldiers come first.
    let t = option(&option(&s, P0, 0), P0, 2);
    let t = if t.pending.is_some() {
        choose_targets(&t, P0, vec![Target::Player(P1)])
    } else {
        t
    };
    let t = resolve_top(&t);
    let soldiers = tokens_named(&t, P0, "Soldier");
    assert_eq!(soldiers.len(), 2);
    for id in soldiers {
        assert!(t.object(id).unwrap().tapped && attacking(&t, id));
        assert!(t.has_keyword(id, Keyword::Haste));
    }
    assert_eq!((life(&t, P0), life(&t, P1), hand(&t, P0)), (20, 18, 0));
    assert!(t.stack.is_empty(), "the Soldiers weren't declared");
    // Soldiers and a card.
    let t = resolve_top(&option(&option(&s, P0, 0), P0, 1));
    assert_eq!((life(&t, P0), life(&t, P1), hand(&t, P0)), (19, 20, 1));
    // The same mode can't be chosen twice.
    let once = option(&s, P0, 1);
    let again = GameAction::ChooseOption {
        player: P0,
        option: 1,
    };
    assert!(apply(&once, again, &ApplyFlags::NONE).is_err());
}

// ----- Dogmeat, Ever Loyal ------------------------------------------------

#[test]
fn dogmeat_ever_loyal_fetches_and_finds_junk() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DOGMEAT_EVER_LOYAL])
        .graveyard(P0, &[HOLY_STRENGTH])
        .library(
            P0,
            &[FOREST, BONESPLITTER, SOL_RING, FOREST, FOREST, FOREST],
        )
        .build();
    let s = resolve_top(&play(&s, P0, &DOGMEAT_EVER_LOYAL, vec![]));
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let wrong = |objects| GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    assert!(apply(&s, wrong(vec![ring]), &ApplyFlags::NONE).is_err());
    assert!(
        apply(&s, wrong(vec![]), &ApplyFlags::NONE).is_err(),
        "not a may"
    );
    let aura = s.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap();
    let s = choose(&s, P0, vec![aura]);
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
    assert_eq!(s.player(P0).library.len(), 1);

    let s = combat()
        .battlefield(P0, &[DOGMEAT_EVER_LOYAL, HILL_GIANT, SERRA_ANGEL])
        .attached(P0, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .attached(P0, &BONESPLITTER, P0, &HILL_GIANT)
        .attached(P0, &BONESPLITTER, P0, &SERRA_ANGEL)
        .build();
    let team = [
        bf(&s, P0, &DOGMEAT_EVER_LOYAL),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &SERRA_ANGEL),
    ];
    let s = attack(&s, P0, &team, P1);
    assert_eq!(s.stack.len(), 2, "once for the enchanted and equipped one");
    assert_eq!(tokens_named(&settle(&s), P0, "Junk").len(), 2);
}

// ----- Moira Brown, Guide Author ------------------------------------------

#[test]
fn moira_brown_guide_author_writes_a_guide_and_quests() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MOIRA_BROWN_GUIDE_AUTHOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, quest(), 3)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, quest(), 2)
        .build();
    let s = resolve_top(&play(&s, P0, &MOIRA_BROWN_GUIDE_AUTHOR, vec![]));
    let guide = tokens_named(&s, P0, "Wasteland Survival Guide")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, guide, "Equip");
    let s = activate(&s, P0, guide, i, vec![obj(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (5, 5), "your permanents' counters");

    let s = combat()
        .battlefield(P0, &[MOIRA_BROWN_GUIDE_AUTHOR, GRIZZLY_BEARS, FOREST])
        .build();
    let (moira, bears) = (
        bf(&s, P0, &MOIRA_BROWN_GUIDE_AUTHOR),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = attack(&s, P0, &[bears], P1);
    let land = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &FOREST))],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(moira)]));
    assert_eq!(named_counters(&s, moira, "quest"), 1);
}

// ----- Preston Garvey, Minuteman ------------------------------------------

#[test]
fn preston_garvey_minuteman_settles_lands_and_untaps_the_enchanted() {
    let s = Scenario::new()
        .battlefield(P0, &[PRESTON_GARVEY_MINUTEMAN])
        .battlefield_tapped(P0, &[FOREST, SOL_RING])
        .battlefield(P1, &[ISLAND])
        .build();
    let preston = bf(&s, P0, &PRESTON_GARVEY_MINUTEMAN);
    let forest = bf(&s, P0, &FOREST);
    let asked = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(asked.turn.step, Step::BeginningOfCombat);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &ISLAND))],
    };
    assert!(apply(&asked, theirs, &ApplyFlags::NONE).is_err());
    let none = resolve_top(&choose_targets(&asked, P0, vec![]));
    assert!(tokens_named(&none, P0, "Settlement").is_empty());
    let s = resolve_top(&choose_targets(&asked, P0, vec![obj(forest)]));
    let aura = tokens_named(&s, P0, "Settlement")[0];
    assert_eq!(s.object(aura).unwrap().attached_to, Some(forest));
    assert_eq!(s.characteristics(aura).unwrap().colors, vec![Color::Green]);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[preston], P1));
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &SOL_RING)).unwrap().tapped);
    let any = s.abilities_of(forest).len() - 1;
    let s = activate_for_mana(&s, P0, forest, any, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

// ----- Cass, Hand of Vengeance --------------------------------------------

/// Casts a {0} instant with `effect` for `p` and resolves it alone.
fn does(s: &GameState, p: PlayerId, effect: Effect, targets: Vec<Target>) -> GameState {
    let specs = targets
        .iter()
        .map(|_| TargetSpec::object(ObjectFilter::permanent()))
        .collect();
    let now =
        CardDefinition::instant(OracleId::new("test-does"), "Does", "{0}").spell(specs, effect);
    let s = Scenario::new().card_in_hand(p, now).add_to(s);
    let card = s.find_in_hand_named(p, "Does").unwrap();
    resolve_top(&cast_from(&s, p, card, targets, Payment::default()).unwrap())
}

/// Bears with P0's Holy Strength, a blue Aura and P1's Bonesplitter, beside
/// Cass; then P1's Giant and a creature with protection from blue.
fn cass_and_bears() -> GameState {
    let sprint = CardDefinition::aura(
        OracleId::new("test-blue"),
        "Sprint",
        "{U}",
        ObjectFilter::creature(),
    );
    let knight = CardDefinition::creature(
        OracleId::new("test-knight"),
        "Knight",
        "{W}",
        &["Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ));
    let mut s = Scenario::new()
        .battlefield(P0, &[CASS_HAND_OF_VENGEANCE, GRIZZLY_BEARS])
        .permanent(P0, knight)
        .permanent(P0, sprint)
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P1, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[PACIFISM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sprint = s.find_on_battlefield_named(P0, "Sprint").unwrap();
    s.object_mut(sprint).unwrap().attached_to = Some(bears);
    s
}

fn attached_to(s: &GameState, id: ObjectId) -> Option<ObjectId> {
    s.object(id).unwrap().attached_to
}

/// The dead creature's Auras (yours, not another in the graveyard) come back
/// on the target and its Equipment, whoever's it is, moves there; any number
/// of each.
#[test]
fn cass_hand_of_vengeance_hands_on_what_was_attached() {
    let s = cass_and_bears();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let splitter = bf(&s, P1, &BONESPLITTER);
    let died = does(
        &s,
        P0,
        Effect::Destroy(Objects::Target(0)),
        vec![obj(bears)],
    );
    let asked = resolve_top(&choose_targets(&died, P0, vec![obj(giant)]));
    let strength = asked.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap();
    let pacifism = asked.find_in_graveyard(P0, &PACIFISM).unwrap();
    let sprint = asked
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| asked.object(*id).unwrap().card.name == "Sprint")
        .unwrap();
    let pick = |ids: Vec<ObjectId>| {
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![pacifism]).is_err(), "it wasn't attached");
    let g = pick(vec![strength, sprint]).unwrap();
    let g = choose(&g, P0, vec![splitter]);
    assert_eq!(pt(&g, giant), (3 + 1 + 2, 3 + 2));
    let strength_now = bf(&g, P0, &HOLY_STRENGTH);
    assert_eq!(attached_to(&g, strength_now), Some(giant));
    assert_eq!(attached_to(&g, splitter), Some(giant));
    assert_eq!(g.object(splitter).unwrap().controller, P1);
    assert!(g.find_on_battlefield_named(P0, "Sprint").is_some());
    // None of either.
    let g = choose(&pick(vec![]).unwrap(), P0, vec![]);
    assert_eq!(pt(&g, giant), (3, 3));
    assert_eq!(attached_to(&g, splitter), None);
    assert_eq!(
        g.player(P0).graveyard.len(),
        asked.player(P0).graveyard.len()
    );
}

/// Her ruling: an Aura card that can't legally be attached to the target
/// can't be returned; one that can still may.
#[test]
fn cass_hand_of_vengeance_returns_only_auras_that_can_enchant_the_target() {
    let s = cass_and_bears();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let knight = s.find_on_battlefield_named(P0, "Knight").unwrap();
    let died = does(
        &s,
        P0,
        Effect::Destroy(Objects::Target(0)),
        vec![obj(bears)],
    );
    let asked = resolve_top(&choose_targets(&died, P0, vec![obj(knight)]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    let strength = asked.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap();
    assert_eq!(candidates, &vec![strength], "not the blue one");
}

/// Cass herself counts, a creature with nothing on it or an opponent's
/// doesn't, and creatures that die along with their Auras do.
#[test]
fn cass_hand_of_vengeance_triggers_for_your_adorned_creatures() {
    let destroy = |s: &GameState, what: Objects| does(s, P0, Effect::Destroy(what), vec![]);
    let only =
        |id| Objects::Matching(ObjectFilter::permanent().with(Predicate::ObjectIn(vec![id])));
    let asks = |s: &GameState| matches!(s.pending, Some(Decision::TriggerTargets { .. }));
    let s = cass_and_bears();
    let cass = bf(&s, P0, &CASS_HAND_OF_VENGEANCE);
    assert!(!asks(&destroy(&s, only(cass))), "nothing on her");
    let mut on_her = s.clone();
    let splitter = bf(&s, P1, &BONESPLITTER);
    on_her.object_mut(splitter).unwrap().attached_to = Some(cass);
    let g = destroy(&on_her, only(cass));
    let bears = bf(&g, P0, &GRIZZLY_BEARS);
    let g = resolve_top(&choose_targets(&g, P0, vec![obj(bears)]));
    let g = if g.pending.is_some() {
        choose(&g, P0, vec![splitter])
    } else {
        g
    };
    assert_eq!(attached_to(&g, splitter), Some(bears));
    let mut on_theirs = s.clone();
    on_theirs.object_mut(splitter).unwrap().attached_to = Some(bf(&s, P1, &HILL_GIANT));
    assert!(!asks(&destroy(&on_theirs, only(bf(&s, P1, &HILL_GIANT)))));
    // Bears, Auras and Equipment at once; the Knight is left.
    let g = destroy(
        &s,
        Objects::Matching(
            ObjectFilter::permanent().except(ObjectFilter::permanent().named("Knight")),
        ),
    );
    let knight = g.find_on_battlefield_named(P0, "Knight").unwrap();
    let g = resolve_top(&choose_targets(&g, P0, vec![obj(knight)]));
    let strength = g.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap();
    let g = choose(&g, P0, vec![strength]);
    assert_eq!(pt(&g, knight), (3, 4));
    assert!(
        g.pending.is_none(),
        "the Equipment is gone: {:?}",
        g.pending
    );
}

// ----- Red Death, Shipwrecker ---------------------------------------------

/// Goads until your next turn; its controller draws and you add {R}, using
/// the stack; none of it once the target is gone.
#[test]
fn red_death_shipwrecker_goads_for_a_card_and_mana() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[RED_DEATH_SHIPWRECKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let red_death = bf(&s, P0, &RED_DEATH_SHIPWRECKER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, red_death, "Alluring Eyes");
    let eyes = |target| activate(&s, P0, red_death, i, vec![obj(target)], Payment::default());
    assert!(eyes(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let up = eyes(giant).unwrap();
    assert_eq!(up.stack.len(), 1, "not a mana ability");
    let g = resolve_top(&up);
    assert_eq!(g.goaders(giant), vec![P0]);
    assert_eq!((hand(&g, P0), hand(&g, P1)), (0, 1));
    assert_eq!(g.player(P0).mana_pool.total(), 1);
    let g = advance_until(&g, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        try_declare_attack(&g, P1, &[], P0).is_err(),
        "it attacks if able"
    );
    let g = attack(&g, P1, &[giant], P0);
    let g = advance_until(&g, |s| s.turn.active_player == P0);
    assert!(g.goaders(giant).is_empty());
    let gone = does(
        &up,
        P0,
        Effect::Destroy(Objects::Target(0)),
        vec![obj(giant)],
    );
    let gone = resolve_top(&gone);
    assert_eq!((hand(&gone, P1), gone.player(P0).mana_pool.total()), (0, 0));
}

/// A seed whose first six-sided dice show `naturals`, in order.
fn seed_for_d6(naturals: &[u64]) -> u64 {
    (0..10_000_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(6) + 1 == *n)
        })
        .expect("a seed")
}

/// Mr. House rolls one die, and one more for each mana from Treasures spent
/// on the ability, in one roll: each 4 or higher makes a Robot, each 6 a
/// Treasure too, and each such result triggers.
#[test]
fn mr_house_rolls_a_die_for_each_treasure_mana_and_builds_robots() {
    let treasure = || cards::token(&cards::token_ids::TREASURE).unwrap();
    let mut s = Scenario::new()
        .battlefield(
            P0,
            &[MR_HOUSE_PRESIDENT_AND_CEO, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .permanent(P0, treasure())
        .permanent(P0, treasure())
        .build();
    let house = bf(&s, P0, &MR_HOUSE_PRESIDENT_AND_CEO);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let treasures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, house, "Roll a six-sided die");
    s.rng = mtg_engine::rng::Rng::new(seed_for_d6(&[6, 3, 5]));
    let made = |s: &GameState| {
        let named = |name: &str| s.permanents().filter(|o| o.card.name == name).count();
        (named("Robot Token"), named("Treasure Token"))
    };
    let rolls = |s: &GameState| {
        s.history
            .this_turn
            .iter()
            .filter(|e| matches!(e, GameEvent::DieRolled { .. }))
            .count()
    };
    // Lands alone: one die, a 6.
    let one = resolve_top(&activate(&s, P0, house, i, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!((rolls(&one), one.stack.len()), (1, 1));
    assert_eq!(made(&resolve_stack(&one)), (1, 3));
    // Two lands and two Treasures: three dice, 6, 3 and 5.
    let mut payment = Payment::tap(&plains[..2]);
    for t in &treasures {
        payment
            .mana_sources
            .push(ManaSource::new(*t, 0, Some(ManaType::Red)));
    }
    let three = resolve_top(&activate(&s, P0, house, i, vec![], payment).unwrap());
    assert_eq!((rolls(&three), three.stack.len()), (3, 2));
    assert_eq!(made(&resolve_stack(&three)), (2, 1));
}

/// Three Dog trades an Aura on it, and {2}, for a copy on each other
/// attacker; not on one that can't be enchanted, nor on a creature at home.
#[test]
fn three_dog_copies_a_sacrificed_aura_onto_the_other_attackers() {
    let warded = creature("test-warded", "Warded", "{W}", &["Bird"], 1, 1).with_ability(
        Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
        ),
    );
    let s = combat()
        .battlefield(
            P0,
            &[
                THREE_DOG_GALAXY_NEWS_DJ,
                GRIZZLY_BEARS,
                HILL_GIANT,
                SERRA_ANGEL,
                PLAINS,
                PLAINS,
            ],
        )
        .permanent(P0, warded)
        .attached(P0, &HOLY_STRENGTH, P0, &THREE_DOG_GALAXY_NEWS_DJ)
        .attached(P0, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let dog = bf(&s, P0, &THREE_DOG_GALAXY_NEWS_DJ);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bird = named_on_bf(&s, P0, "Warded");
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    let elsewhere = bf(&s, P0, &UNHOLY_STRENGTH);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let asked = settle(&attack(&s, P0, &[dog, bears, giant, bird], P1));
    let declined = pay(&asked, P0, None);
    assert_eq!(tokens_named(&declined, P0, "Holy Strength").len(), 0);
    let paying = |aura| Payment {
        additional: vec![AdditionalCost::Sacrifice(aura)],
        ..Payment::tap(&plains)
    };
    let wrong = GameAction::PayCost {
        player: P0,
        payment: Some(paying(elsewhere)),
    };
    assert!(
        apply(&asked, wrong, &ApplyFlags::NONE).is_err(),
        "an Aura attached to Three Dog"
    );
    let paid = pay(&asked, P0, Some(paying(aura)));
    assert_eq!(paid.stack.len(), 1, "the reflexive trigger");
    let s = settle(&paid);
    assert!(s.find_in_graveyard(P0, &HOLY_STRENGTH).is_some());
    let mut hosts: Vec<_> = tokens_named(&s, P0, "Holy Strength")
        .iter()
        .map(|t| s.object(*t).unwrap().attached_to.unwrap())
        .collect();
    hosts.sort();
    let mut expected = vec![bears, giant];
    expected.sort();
    assert_eq!(hosts, expected);
    assert_eq!(s.power(bears), Some(2 + 2 + 1));
    assert_eq!(s.power(giant), Some(4));
    assert_eq!((s.power(dog), s.power(angel)), (Some(1), Some(4)));
}

/// Vault 11 makes a Soldier, then twice has each player secretly vote: the
/// creatures with the most votes are destroyed, or each player draws.
#[test]
fn vault_11_destroys_the_creatures_voted_for_or_everyone_draws() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_11_VOTERS_DILEMMA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = plenty(s, P0).build();
    let s = settle(&play(&s, P0, &VAULT_11_VOTERS_DILEMMA, vec![]));
    assert_eq!(tokens_named(&s, P0, "Human Soldier").len(), 1);
    // The second chapter, on P0's next turn.
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects {
                    chosen_for: mtg_engine::state::ChosenFor::Vote { secretly: true, .. },
                    ..
                },
                ..
            })
        )
    });
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let (p, q) = match s.pending.as_ref().unwrap().player() {
        P0 => (P0, P1),
        _ => (P1, P0),
    };
    let after =
        |first: Vec<ObjectId>, second: Vec<ObjectId>| choose(&choose(&s, p, first), q, second);
    let tied = after(vec![bears], vec![giant]);
    assert!(tied.object(bears).is_none() && tied.object(giant).is_none());
    assert_eq!(hand(&tied, P1), hand(&s, P1));
    let nobody = after(vec![], vec![]);
    assert!(nobody.object(bears).is_some() && nobody.object(giant).is_some());
    assert_eq!(hand(&nobody, P0), hand(&s, P0) + 1);
    assert_eq!(hand(&nobody, P1), hand(&s, P1) + 1);
}

// ----- What the rulings settle --------------------------------------------

/// Its own token's leaving counts, an opponent's doesn't.
#[test]
fn boomer_scrapper_ignores_the_opponents_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOMER_SCRAPPER])
        .permanent(P0, treasure())
        .permanent(P1, treasure())
        .build();
    let destroy = |id| {
        let s = does(&s, P0, Effect::Destroy(Objects::Target(0)), vec![obj(id)]);
        let s = settle(&s);
        plus(&s, bf(&s, P0, &BOOMER_SCRAPPER))
    };
    assert_eq!(destroy(tokens_named(&s, P0, "Treasure")[0]), 1);
    assert_eq!(destroy(tokens_named(&s, P1, "Treasure")[0]), 0);
}

/// Only creature tokens are counted, and an opponent who can't be targeted
/// leaves the other two modes.
#[test]
fn caesar_legions_emperor_counts_creature_tokens() {
    let mut squire = creature("test-t", "Squire", "", &["Human"], 1, 1);
    squire.is_token = true;
    let sc = || {
        combat()
            .battlefield(P0, &[CAESAR_LEGIONS_EMPEROR, GRIZZLY_BEARS])
            .permanent(P0, squire.clone())
            .permanent(P0, treasure())
            .unknown_library(P0, 3)
    };
    let sacrificed = |s: &GameState| {
        let caesar = bf(s, P0, &CAESAR_LEGIONS_EMPEROR);
        let asked = resolve_top(&attack(s, P0, &[caesar], P1));
        choose(&asked, P0, vec![bf(&asked, P0, &GRIZZLY_BEARS)])
    };
    let s = option(&option(&sacrificed(&sc().build()), P0, 1), P0, 2);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!((life(&s, P0), life(&s, P1), hand(&s, P0)), (19, 19, 1));
    // Leyline of Sanctity: "you have hexproof".
    let s = sacrificed(&sc().battlefield(P1, &[LEYLINE_OF_SANCTITY]).build());
    let third = GameAction::ChooseOption {
        player: P0,
        option: 2,
    };
    assert!(apply(&s, third, &ApplyFlags::NONE).is_err());
}

/// Its ruling: once Colonel Autumn is gone before another creature's exploit
/// ability resolves, its last ability doesn't trigger.
#[test]
fn colonel_autumn_must_be_there_as_exploit_resolves() {
    let legend = creature("test-l", "Legend", "{G}", &["Bear"], 2, 2).legendary();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLONEL_AUTUMN, GRIZZLY_BEARS])
        .card_in_hand(P0, legend)
        .hand(P0, &[MURDER])
        .build();
    let (colonel, bears) = (bf(&s, P0, &COLONEL_AUTUMN), bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &OracleId::new("test-l"), vec![]);
    let legend = named_on_bf(&s, P0, "Legend");
    let t = play(&s, P0, &MURDER, vec![obj(colonel)]);
    let t = settle(&choose(&resolve_top(&t), P0, vec![bears]));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus(&t, legend), 0);
}

/// Each choice is its own: one moved, one left. An Aura that can't enchant
/// a creature and one you don't control aren't asked about.
#[test]
fn inventory_management_asks_for_each_of_yours() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INVENTORY_MANAGEMENT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, BONESPLITTER, FOREST])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .attached(P1, &UNHOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let asked = play(&s, P0, &INVENTORY_MANAGEMENT, vec![]);
    let on_giant = |s: &GameState| {
        s.permanents()
            .filter(|o| o.attached_to == Some(giant))
            .count()
    };
    for (first, second, n) in [
        (vec![giant], vec![], 1),
        (vec![], vec![giant], 1),
        (vec![giant], vec![giant], 2),
    ] {
        let t = choose(&choose(&asked, P0, first), P0, second);
        assert!(t.pending.is_none(), "two asked about: {:?}", t.pending);
        assert_eq!(on_giant(&t), n);
        let growth = bf(&t, P0, &WILD_GROWTH);
        assert_eq!(attached_to(&t, growth), Some(bf(&t, P0, &FOREST)));
    }
}

/// Losing control of Kellogg, not only his leaving, ends it.
#[test]
fn kellogg_dangerous_mind_loses_the_creature_with_control_of_him() {
    let mut sc = Scenario::new()
        .battlefield(P0, &[KELLOGG_DANGEROUS_MIND])
        .battlefield(P1, &[SERRA_ANGEL]);
    for _ in 0..5 {
        sc = sc.permanent(P0, treasure());
    }
    let s = sc.build();
    let kellogg = bf(&s, P0, &KELLOGG_DANGEROUS_MIND);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, kellogg, "Sacrifice five");
    let payment = Payment {
        additional: tokens_named(&s, P0, "Treasure")
            .into_iter()
            .map(AdditionalCost::Sacrifice)
            .collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, kellogg, i, vec![obj(angel)], payment).unwrap());
    assert_eq!(s.object(angel).unwrap().controller, P0);
    let stolen = Effect::GainControl {
        what: Objects::Target(0),
        player: PlayerRef::EachOpponent,
        until_end_of_turn: false,
    };
    let s = does(&s, P0, stolen, vec![obj(kellogg)]);
    assert_eq!(s.object(kellogg).unwrap().controller, P1);
    assert_eq!(s.object(angel).unwrap().controller, P1);
}

/// It's an artifact: it can pay for its own ability.
#[test]
fn liberty_prime_recharged_can_sacrifice_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[LIBERTY_PRIME_RECHARGED])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let prime = bf(&s, P0, &LIBERTY_PRIME_RECHARGED);
    let i = ability_index(&s, prime, "Sacrifice an artifact");
    let s = activate(&s, P0, prime, i, vec![], sacrificing(prime)).unwrap();
    assert!(s.find_in_graveyard(P0, &LIBERTY_PRIME_RECHARGED).is_some());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).energy(), hand(&s, P0)), (2, 1));
}

/// The attacker's power and place are judged only as it attacks; attacking
/// your planeswalker isn't attacking you.
#[test]
fn maccready_lamplight_mayor_judges_attackers_as_they_attack() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-pw"), "Walker", "{3}", "Walker", 5);
    let s = combat()
        .active_player(P1)
        .battlefield(P0, &[MACCREADY_LAMPLIGHT_MAYOR])
        .permanent(P0, walker)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let up = attack(&s, P1, &[angel], P0);
    let gone = does(
        &up,
        P1,
        Effect::Destroy(Objects::Target(0)),
        vec![obj(angel)],
    );
    assert!(gone.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s2 = resolve_top(&gone);
    assert_eq!((life(&s2, P0), life(&s2, P1)), (22, 18));
    let walker = named_on_bf(&s, P0, "Walker");
    let at_walker = GameAction::declare_attackers(
        P1,
        vec![AttackDeclaration {
            attacker: angel,
            target: AttackTarget::Planeswalker(walker),
        }],
    );
    assert!(act(&s, at_walker.build()).stack.is_empty());
}

/// With no counters anywhere nothing is protected.
#[test]
fn mutational_advantage_protects_nothing_without_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MUTATIONAL_ADVANTAGE, SHOCK])
        .battlefield(P0, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = play(&s, P0, &MUTATIONAL_ADVANTAGE, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = play(&s, P0, &SHOCK, vec![obj(angel)]);
    assert!(!indestructible(&s, angel));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// X is her power as she last existed on the battlefield, once she's gone.
#[test]
fn paladin_elizabeth_taggerdy_uses_her_last_power() {
    for (counters, allowed) in [(0, false), (1, true)] {
        let s = combat()
            .battlefield(P0, &[PALADIN_ELIZABETH_TAGGERDY, GRIZZLY_BEARS, HILL_GIANT])
            .counters(
                P0,
                &PALADIN_ELIZABETH_TAGGERDY,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .hand(P0, &[HILL_GIANT, ORNITHOPTER])
            .library(P0, &[FOREST])
            .build();
        let lady = bf(&s, P0, &PALADIN_ELIZABETH_TAGGERDY);
        let team = [lady, bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
        let s = attack(&s, P0, &team, P1);
        let s = does(&s, P0, Effect::Destroy(Objects::Target(0)), vec![obj(lady)]);
        let asked = resolve_top(&s);
        let giant = GameAction::ChooseObjects {
            player: P0,
            objects: vec![asked.find_in_hand(P0, &HILL_GIANT).unwrap()],
        };
        let r = apply(&asked, giant, &ApplyFlags::NONE);
        assert_eq!(r.is_ok(), allowed, "mana value 4");
    }
}

/// A card surveiled into the graveyard wasn't milled: neither Raul nor The
/// Master can use it.
#[test]
fn raul_and_the_master_want_milled_cards_only() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RAUL_TROUBLE_SHOOTER, THE_MASTER_TRANSCENDENT])
        .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = does(&s, P0, Effect::surveil(1), vec![]);
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    let master = bf(&s, P0, &THE_MASTER_TRANSCENDENT);
    let raise = ability_index(&s, master, "milled this turn");
    let cast_it = |s: &GameState, id| cast_from(s, P0, id, vec![], Payment::from_pool()).is_ok();
    let raise_it = |s: &GameState, id| {
        activate(s, P0, master, raise, vec![obj(id)], Payment::default()).is_ok()
    };
    let surveiled = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!cast_it(&s, surveiled) && !raise_it(&s, surveiled));
    let raul = bf(&s, P0, &RAUL_TROUBLE_SHOOTER);
    let i = ability_index(&s, raul, "mills a card");
    let s = resolve_top(&activate(&s, P0, raul, i, vec![], Payment::default()).unwrap());
    let milled = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| {
            **id != surveiled
                && s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS)
        })
        .unwrap();
    assert!(cast_it(&s, milled) && raise_it(&s, milled));
    assert!(!cast_it(&s, surveiled) && !raise_it(&s, surveiled));
}

/// Its ruling: an ability naming the card it's printed on means Rex; and
/// only activated abilities are gained.
#[test]
fn rex_cyber_hound_puts_arcade_gannons_quest_counter_on_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[REX_CYBER_HOUND])
        .graveyard(P0, &[ARCADE_GANNON, ORNITHOPTER])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = with_energy(s, P0, 2);
    let rex = bf(&s, P0, &REX_CYBER_HOUND);
    let i = ability_index(&s, rex, "Choose target creature card");
    let gannon = s.find_in_graveyard(P0, &ARCADE_GANNON).unwrap();
    let s = activate(&s, P0, rex, i, vec![obj(gannon)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let i = ability_index(&s, rex, "quest counter");
    let s = resolve_top(&activate(&s, P0, rex, i, vec![], Payment::default()).unwrap());
    assert_eq!(named_counters(&s, rex, "quest"), 1);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    assert!(cast_from(&s, P0, thopter, vec![], Payment::default()).is_err());
}

/// An artifact that entered before Sarah did, and is gone, still counts; an
/// opponent's doesn't.
#[test]
fn sentinel_sarah_lyons_remembers_the_artifact() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER, SENTINEL_SARAH_LYONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = does(
        &s,
        P0,
        Effect::Destroy(Objects::Target(0)),
        vec![obj(thopter)],
    );
    assert_eq!(pt(&s, bears), (2, 2));
    let s = play(&s, P0, &SENTINEL_SARAH_LYONS, vec![]);
    assert_eq!(pt(&s, bears), (4, 4));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SENTINEL_SARAH_LYONS])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = play(&s, P1, &ORNITHOPTER, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &SENTINEL_SARAH_LYONS)), (4, 4));
}

/// All your Synth tokens go with him, whatever made them; no card and no
/// opponent's token.
#[test]
fn shaun_father_of_synths_takes_every_synth_token_of_yours() {
    let mut token = creature("test-s", "Gen", "", &["Synth"], 1, 1);
    token.is_token = true;
    let s = Scenario::new()
        .battlefield(P0, &[SHAUN_FATHER_OF_SYNTHS])
        .permanent(P0, token.clone())
        .permanent(P1, token)
        .permanent(P0, creature("test-n", "Nick", "{1}", &["Synth"], 1, 1))
        .build();
    let shaun = bf(&s, P0, &SHAUN_FATHER_OF_SYNTHS);
    let s = settle(&does(
        &s,
        P0,
        Effect::ReturnToHand(Objects::Target(0)),
        vec![obj(shaun)],
    ));
    assert!(tokens_named(&s, P0, "Gen").is_empty());
    assert_eq!(tokens_named(&s, P1, "Gen").len(), 1);
    named_on_bf(&s, P0, "Nick");
}

/// Its ruling: base power and toughness 3/3 override a
/// characteristic-defining ability. It's still an artifact as it enters.
#[test]
fn the_master_transcendent_overrides_robobrain_war_minds_power() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MASTER_TRANSCENDENT, RAUL_TROUBLE_SHOOTER])
        .hand(P0, &[FOREST])
        .library(P0, &[ROBOBRAIN_WAR_MIND])
        .build();
    let raul = bf(&s, P0, &RAUL_TROUBLE_SHOOTER);
    let i = ability_index(&s, raul, "mills a card");
    let s = resolve_top(&activate(&s, P0, raul, i, vec![], Payment::default()).unwrap());
    let master = bf(&s, P0, &THE_MASTER_TRANSCENDENT);
    let i = ability_index(&s, master, "milled this turn");
    let brain = s.find_in_graveyard(P0, &ROBOBRAIN_WAR_MIND).unwrap();
    let s = activate(&s, P0, master, i, vec![obj(brain)], Payment::default()).unwrap();
    let s = settle(&s);
    let brain = bf(&s, P0, &ROBOBRAIN_WAR_MIND);
    assert_eq!(pt(&s, brain), (3, 3));
    let c = s.characteristics(brain).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert!(c.has_subtype("Mutant") && !c.has_subtype("Robot"));
    assert_eq!(s.player(P0).energy(), 2, "The Master and itself");
}

/// Its ruling: players milling at the same time make it trigger just once,
/// for all the nonland cards.
#[test]
fn the_wise_mothman_triggers_once_for_both_players_milling() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WISE_MOTHMAN, RAUL_TROUBLE_SHOOTER])
        .library(P0, &[SOL_RING])
        .library(P1, &[SHOCK])
        .build();
    let moth = bf(&s, P0, &THE_WISE_MOTHMAN);
    let raul = bf(&s, P0, &RAUL_TROUBLE_SHOOTER);
    let i = ability_index(&s, raul, "mills a card");
    let s = resolve_top(&activate(&s, P0, raul, i, vec![], Payment::default()).unwrap());
    let s = choose_targets(&s, P0, vec![obj(moth), obj(raul)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!((plus(&s, moth), plus(&s, raul)), (1, 1));
}

/// With its only target gone, the chapter ability gives no energy either.
#[test]
fn vault_112_sadistic_simulation_fizzles_without_its_target() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VAULT_112_SADISTIC_SIMULATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = obj(bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &VAULT_112_SADISTIC_SIMULATION, vec![]);
    let s = choose_targets(&s, P0, vec![bears]);
    let s = does(&s, P0, Effect::Destroy(Objects::Target(0)), vec![bears]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).energy(), 0);
}

/// Two votes for one creature: only it is destroyed, and nobody draws.
#[test]
fn vault_11_destroys_only_the_creature_with_the_most_votes() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[VAULT_11_VOTERS_DILEMMA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| s.stack.len() == 1));
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let hands = (hand(&s, P0), hand(&s, P1));
    let vote = |s: &GameState, on: Vec<ObjectId>| {
        let voter = s.pending.as_ref().unwrap().player();
        choose(s, voter, on)
    };
    for (first, second) in [(vec![giant], vec![giant]), (vec![], vec![giant])] {
        let t = vote(&vote(&s, first), second);
        assert!(t.object(giant).is_none() && t.object(bears).is_some());
        assert_eq!((hand(&t, P0), hand(&t, P1)), hands);
    }
}

/// Its ruling: a Human that died before the Gourmand was cast counts.
#[test]
fn white_glove_gourmand_remembers_earlier_deaths() {
    let s = plenty(Scenario::new(), P0)
        .permanent(P0, creature("test-h", "Hum", "{W}", &["Human"], 1, 1))
        .hand(P0, &[WHITE_GLOVE_GOURMAND])
        .build();
    let hum = named_on_bf(&s, P0, "Hum");
    let s = does(&s, P0, Effect::Destroy(Objects::Target(0)), vec![obj(hum)]);
    let s = resolve_top(&play(&s, P0, &WHITE_GLOVE_GOURMAND, vec![]));
    let s = through_end_step(&s);
    assert_eq!(tokens_named(&s, P0, "Food").len(), 1);
}

/// An Aura token sacrificed has ceased to exist: its copies are of what it
/// last was. Three Dog itself needn't attack.
#[test]
fn three_dog_copies_a_sacrificed_aura_token() {
    let mut glow = CardDefinition::aura(
        OracleId::new("test-glow"),
        "Glow",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }));
    glow.is_token = true;
    let mut s = combat()
        .battlefield(
            P0,
            &[THREE_DOG_GALAXY_NEWS_DJ, GRIZZLY_BEARS, PLAINS, PLAINS],
        )
        .permanent(P0, glow)
        .build();
    let dog = bf(&s, P0, &THREE_DOG_GALAXY_NEWS_DJ);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let aura = named_on_bf(&s, P0, "Glow");
    s.object_mut(aura).unwrap().attached_to = Some(dog);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let asked = settle(&attack(&s, P0, &[bears], P1));
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(aura)],
        ..Payment::tap(&plains)
    };
    let s = settle(&pay(&asked, P0, Some(payment)));
    let copies = tokens_named(&s, P0, "Glow");
    assert_eq!(copies.len(), 1);
    assert_eq!(attached_to(&s, copies[0]), Some(bears));
    assert_eq!((pt(&s, bears), pt(&s, dog)), ((3, 3), (1, 5)));
}

/// Sacrificing Colonel Autumn to another creature's exploit still triggers
/// its last ability; once it's gone before the exploit ability resolves, it
/// doesn't.
#[test]
fn colonel_autumn_sees_itself_exploited() {
    let legend = creature("test-l", "Legend", "{G}", &["Bear"], 2, 2).legendary();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLONEL_AUTUMN, GRIZZLY_BEARS])
        .card_in_hand(P0, legend)
        .hand(P0, &[MURDER])
        .build();
    let (colonel, bears) = (bf(&s, P0, &COLONEL_AUTUMN), bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &OracleId::new("test-l"), vec![]);
    let legend = named_on_bf(&s, P0, "Legend");
    let t = settle(&choose(&resolve_top(&s), P0, vec![colonel]));
    assert_eq!((plus(&t, bears), plus(&t, legend)), (1, 1));
    let t = play(&s, P0, &MURDER, vec![obj(colonel)]);
    let t = settle(&choose(&resolve_top(&t), P0, vec![bears]));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plus(&t, legend), 0);
}

/// A spell's mana value has the X chosen for it (202.3e).
#[test]
fn arcade_gannon_counts_x_in_the_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ARCADE_GANNON])
        .counters(P0, &ARCADE_GANNON, quest(), 2)
        .graveyard(P0, &[WALKING_BALLISTA])
        .build();
    let ballista = s.find_in_graveyard(P0, &WALKING_BALLISTA).unwrap();
    for (x, ok) in [(0, true), (1, true), (2, false)] {
        let cast = GameAction::cast(P0, ballista)
            .x(x)
            .payment(Payment::from_pool())
            .build();
        let r = apply(&s, cast, &ApplyFlags::NONE);
        assert_eq!(r.is_ok(), ok, "{{X}}{{X}} with X = {x}");
    }
}
