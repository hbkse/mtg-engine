//! Tales of Middle-earth Commander: the multicoloured cards, and the other
//! coloured cards that need the most rules.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn pool() -> Payment {
    Payment::from_pool()
}

/// The player's permanents whose name starts with `name` (tokens).
fn named_permanents(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

fn token_of(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    let all = named_permanents(s, p, name);
    assert_eq!(all.len(), 1, "one {name} for {p}");
    all[0]
}

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    counters(s, id, CounterKind::PlusOnePlusOne)
}

/// Whether the player has an emblem named The Ring (the Ring has tempted
/// them).
fn has_the_ring(s: &GameState, p: PlayerId) -> bool {
    s.command
        .iter()
        .filter_map(|id| s.object(*id))
        .any(|o| o.card.name == "The Ring" && o.controller == p)
}

fn ring_bearers(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.objects_matching(
        &ObjectFilter::permanent().ring_bearer(true).you_control(),
        p,
        None,
    )
}

fn flashback(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional,
        ..pool()
    }
}

/// The turn's precombat main phase with `saga`'s chapter `chapter` on the
/// stack, or asking for its targets.
fn at_chapter(sc: Scenario, saga: &OracleId, chapter: u32) -> GameState {
    let mut sc = sc
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga));
    if chapter > 2 {
        sc = sc.counters(P0, saga, CounterKind::lore(), chapter - 2);
    }
    advance_until(&sc.build(), |s| s.turn.step == Step::PrecombatMain)
}

/// "Test Ring" {0}: "{0}: The Ring tempts you."
fn test_ring() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-ring"), "Test Ring", "{0}").with_ability(
        Ability::activated(vec![], vec![], Effect::ring_tempts_you())
            .with_text("{0}: The Ring tempts you."),
    )
}

fn test_wraith() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-wraith"),
        "Test Wraith",
        "{B}",
        &["Wraith"],
        1,
        1,
    )
}

fn attacks(pairs: &[(ObjectId, AttackTarget)], p: PlayerId) -> GameAction {
    let declared = pairs
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    GameAction::declare_attackers(p, declared).build()
}

fn alive(s: &GameState, id: ObjectId) -> bool {
    s.battlefield.contains(&id)
}

// ----- In the Darkness Bind Them -----

/// In the Darkness Bind Them I: a 3/3 Wraith with menace, which can be the
/// Ring-bearer at once (ruling).
#[test]
fn in_the_darkness_bind_them_makes_a_wraith_that_bears_the_ring() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[IN_THE_DARKNESS_BIND_THEM])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &IN_THE_DARKNESS_BIND_THEM, vec![]));
    let wraith = token_of(&s, P0, "Wraith");
    assert_eq!(pt(&s, wraith), (3, 3));
    assert!(s.has_keyword(wraith, Keyword::Menace));
    assert!(s.pending.is_some(), "which creature bears the Ring");
    let s = choose(&s, P0, vec![wraith]);
    assert_eq!(ring_bearers(&s, P0), vec![wraith]);
}

/// In the Darkness Bind Them III: another Wraith and temptation.
#[test]
fn in_the_darkness_bind_them_third_chapter_makes_a_wraith_too() {
    let s = at_chapter(Scenario::new(), &IN_THE_DARKNESS_BIND_THEM, 3);
    let s = resolve_stack(&s);
    assert_eq!(ring_bearers(&s, P0), vec![token_of(&s, P0, "Wraith")]);
}

/// In the Darkness Bind Them IV: takes the creature, untapped and hasty,
/// until end of turn, and the Ring tempts you.
#[test]
fn in_the_darkness_bind_them_final_chapter_borrows_a_creature() {
    let s = at_chapter(
        Scenario::new()
            .battlefield_tapped(P1, &[HILL_GIANT])
            .unknown_library(P1, 5),
        &IN_THE_DARKNESS_BIND_THEM,
        4,
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(bf(&s, P0, &HILL_GIANT), giant);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    assert_eq!(ring_bearers(&s, P0), vec![giant]);
    assert!(
        s.find_on_battlefield(P0, &IN_THE_DARKNESS_BIND_THEM)
            .is_none(),
        "sacrificed after IV"
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(bf(&s, P1, &HILL_GIANT), giant);
}

/// In the Darkness Bind Them IV: with no target the Ring still tempts you;
/// with an illegal one nothing happens (rulings).
#[test]
fn in_the_darkness_bind_them_final_chapter_without_a_legal_target() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[SHOCK]),
        &IN_THE_DARKNESS_BIND_THEM,
        4,
    );
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(has_the_ring(&none, P0));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = choose_targets(&s, P0, vec![obj(lions)]);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(&s, P0, &SHOCK, vec![obj(lions)], Payment::tap(&[mountain]));
    let s = resolve_stack(&s);
    assert!(!has_the_ring(&s, P0));
}

// ----- Lidless Gaze -----

/// Lidless Gaze: exiles the top card of each library; you may play both,
/// with mana of any type, until the end of your next turn.
#[test]
fn lidless_gaze_lets_you_play_both_top_cards() {
    let s = Scenario::new()
        .hand(P0, &[LIDLESS_GAZE])
        .library(P0, &[SAVANNAH_LIONS])
        .unknown_library(P0, 10)
        .library(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 10)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = play(&s, P0, &LIDLESS_GAZE, vec![]);
    let (lions, angel) = (exiled(&s, &SAVANNAH_LIONS), exiled(&s, &SERRA_ANGEL));
    // White cards, with black mana, this turn.
    let now = cast_from(&s, P0, lions, vec![], Payment::tap(&swamps[..1])).unwrap();
    assert!(
        resolve_top(&now)
            .find_on_battlefield(P0, &SAVANNAH_LIONS)
            .is_some()
    );
    // The opponent may not, even in their own turn.
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&theirs, P1, angel, vec![], pool()).is_err());
    let next = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let cast_angel = cast_from(&next, P0, angel, vec![], Payment::tap(&swamps)).unwrap();
    assert!(
        resolve_top(&cast_angel)
            .find_on_battlefield(P0, &SERRA_ANGEL)
            .is_some()
    );
    // Two of your turns later it's over.
    let turn = next.turn.number;
    let late = advance_until(&next, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.turn.number > turn
    });
    assert!(cast_from(&late, P0, angel, vec![], Payment::tap(&swamps)).is_err());
}

/// Lidless Gaze: flashback {2}{B}{R}, then exiled. A land may be played.
#[test]
fn lidless_gaze_flashes_back() {
    let s = Scenario::new()
        .graveyard(P0, &[LIDLESS_GAZE])
        .library(P0, &[FOREST])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_graveyard(P0, &LIDLESS_GAZE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback(vec![])).unwrap());
    exiled(&s, &LIDLESS_GAZE);
    let island = exiled(&s, &ISLAND);
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

// ----- Lord of the Nazgûl -----

/// Lord of the Nazgûl: a Wraith for each instant or sorcery you cast, and
/// none for a creature spell; below nine Wraiths nothing grows.
#[test]
fn lord_of_the_nazgul_makes_a_wraith_for_an_instant() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LORD_OF_THE_NAZGUL])
            .hand(P0, &[SHOCK, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let lord = bf(&s, P0, &LORD_OF_THE_NAZGUL);
    assert!(s.has_keyword(lord, Keyword::Flying));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(named_permanents(&s, P0, "Wraith").is_empty());
    let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool()));
    let wraith = token_of(&s, P0, "Wraith");
    assert_eq!(pt(&s, wraith), (3, 3));
    assert!(s.has_keyword(wraith, Keyword::Menace));
    assert_eq!(pt(&s, lord), (4, 3));
}

/// Lord of the Nazgûl: the token can be the ninth Wraith; then your Wraiths
/// are 9/9 until end of turn. Eight aren't enough.
#[test]
fn lord_of_the_nazgul_makes_nine_wraiths_nine_nine() {
    for (others, size) in [(6, (4, 3)), (7, (9, 9))] {
        let mut sc = plenty(
            Scenario::new()
                .battlefield(P0, &[LORD_OF_THE_NAZGUL, GRIZZLY_BEARS])
                .permanent(P1, test_wraith())
                .hand(P0, &[SHOCK])
                .unknown_library(P1, 3),
            P0,
        );
        for _ in 0..others {
            sc = sc.permanent(P0, test_wraith());
        }
        let s = sc.build();
        let lord = bf(&s, P0, &LORD_OF_THE_NAZGUL);
        let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool()));
        assert_eq!(pt(&s, lord), size);
        assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
        assert_eq!(pt(&s, token_of(&s, P1, "Test Wraith")), (1, 1));
        let s = advance_until(&s, |s| s.turn.active_player == P1);
        assert_eq!(pt(&s, lord), (4, 3));
    }
}

/// Lord of the Nazgûl: your Wraiths have protection from Ring-bearers: they
/// aren't dealt damage by one they block. Another creature hurts them.
#[test]
fn lord_of_the_nazgul_protects_wraiths_from_ring_bearers() {
    for bears_the_ring in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LORD_OF_THE_NAZGUL])
            .battlefield(P1, &[CRAW_WURM])
            .permanent(P1, test_ring())
            .build();
        let lord = bf(&s, P0, &LORD_OF_THE_NAZGUL);
        let wurm = bf(&s, P1, &CRAW_WURM);
        let ring = token_of(&s, P1, "Test Ring");
        let i = ability_index(&s, ring, "The Ring tempts you");
        let s = if bears_the_ring {
            resolve_top(&activate(&s, P1, ring, i, vec![], pool()).unwrap())
        } else {
            s
        };
        assert_eq!(!ring_bearers(&s, P1).is_empty(), bears_the_ring);
        let s = attack(&to_declare_attackers(&s), P1, &[wurm], P0);
        let s = block(&to_declare_blockers(&s), P0, lord, wurm);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert!(!alive(&s, wurm), "4 damage to the 6/4");
        assert_eq!(alive(&s, lord), bears_the_ring);
    }
}

// ----- Mirkwood Trapper -----

/// Mirkwood Trapper: an attack on you shrinks an attacker.
#[test]
fn mirkwood_trapper_weakens_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIRKWOOD_TRAPPER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    assert_eq!(s.stack.len(), 1, "they are attacking you");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, giant), (1, 3));
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Mirkwood Trapper: whoever attacks someone else (you too) chooses an
/// attacking creature, which gets +2/+0.
#[test]
fn mirkwood_trapper_rewards_your_own_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIRKWOOD_TRAPPER, GRIZZLY_BEARS])
        .build();
    let (trapper, bears) = (bf(&s, P0, &MIRKWOOD_TRAPPER), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[trapper, bears], P1);
    let s = resolve_stack(&s);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(pt(&s, bears), (4, 2));
    assert_eq!(pt(&s, trapper), (1, 4));
}

/// Mirkwood Trapper: an attack on your planeswalker alone isn't an attack on
/// you (ruling): the attacking player chooses. With one attacker on you as
/// well, only the first ability triggers.
#[test]
fn mirkwood_trapper_sees_an_attack_on_your_planeswalker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIRKWOOD_TRAPPER])
        .permanent(P0, test_jace())
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let jace = AttackTarget::Planeswalker(token_of(&s, P0, "Test Jace"));
    let walker = act(&s, attacks(&[(giant, jace), (bears, jace)], P1));
    assert_eq!(walker.stack.len(), 1);
    let walker = choose(&resolve_stack(&walker), P1, vec![giant]);
    assert_eq!(pt(&walker, giant), (5, 3));
    let both = act(
        &s,
        attacks(&[(giant, jace), (bears, AttackTarget::Player(P0))], P1),
    );
    let both = choose_targets(&both, P0, vec![obj(giant)]);
    assert_eq!(both.stack.len(), 1);
    assert_eq!(pt(&resolve_stack(&both), giant), (1, 3));
}

// ----- Moria Scavenger -----

/// Moria Scavenger: {T}, discard: draw; amass Orcs 1 only for a creature
/// card.
#[test]
fn moria_scavenger_amasses_for_a_discarded_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MORIA_SCAVENGER])
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let scavenger = bf(&s, P0, &MORIA_SCAVENGER);
    assert!(s.has_keyword(scavenger, Keyword::Haste));
    assert!(s.has_keyword(scavenger, Keyword::Deathtouch));
    let i = ability_index(&s, scavenger, "Discard a card");
    let with = |card: &OracleId| {
        let paid = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
            ..pool()
        };
        resolve_stack(&activate(&s, P0, scavenger, i, vec![], paid).unwrap())
    };
    let creature = with(&GRIZZLY_BEARS);
    assert!(creature.find_in_hand(P0, &ISLAND).is_some());
    assert!(creature.object(scavenger).unwrap().tapped);
    let army = token_of(&creature, P0, "Orc Army");
    assert_eq!(
        (pt(&creature, army), plus_ones(&creature, army)),
        ((1, 1), 1)
    );
    let land = with(&FOREST);
    assert!(land.find_in_hand(P0, &ISLAND).is_some());
    assert!(named_permanents(&land, P0, "Orc Army").is_empty());
}

// ----- Radagast, Wizard of Wilds -----

/// Radagast, Wizard of Wilds: a spell of mana value 5 makes a Beast or a
/// Bird; one of 4 nothing.
#[test]
fn radagast_wizard_of_wilds_makes_a_beast_or_a_bird() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RADAGAST_WIZARD_OF_WILDS])
            .hand(P0, &[SERRA_ANGEL, HILL_GIANT]),
        P0,
    )
    .build();
    let four = cast(&s, P0, &HILL_GIANT, vec![], pool());
    assert_eq!(four.stack.len(), 1);
    let five = cast(&s, P0, &SERRA_ANGEL, vec![], pool());
    let beast = resolve_top(&option(&five, P0, 0));
    assert_eq!(beast.stack.len(), 1, "before the spell");
    assert_eq!(pt(&beast, token_of(&beast, P0, "Beast")), (3, 3));
    let bird = resolve_top(&option(&five, P0, 1));
    let token = token_of(&bird, P0, "Bird");
    assert_eq!(pt(&bird, token), (2, 2));
    assert!(bird.has_keyword(token, Keyword::Flying));
}

/// Radagast, Wizard of Wilds: he, your Beasts and your Birds have ward {1};
/// a Beast Bird only once (ruling), and others not at all.
#[test]
fn radagast_wizard_of_wilds_wards_beasts_and_birds() {
    let griffin = CardDefinition::creature(
        OracleId::new("test-beast-bird"),
        "Test Beast Bird",
        "{G}",
        &["Beast", "Bird"],
        2,
        2,
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RADAGAST_WIZARD_OF_WILDS, GRIZZLY_BEARS])
        .permanent(P0, griffin)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let shocked = |id| cast(&s, P1, &SHOCK, vec![obj(id)], pool());
    assert_eq!(shocked(bf(&s, P0, &GRIZZLY_BEARS)).stack.len(), 1);
    for id in [
        bf(&s, P0, &RADAGAST_WIZARD_OF_WILDS),
        token_of(&s, P0, "Test Beast Bird"),
    ] {
        let t = shocked(id);
        assert_eq!(t.stack.len(), 2, "one ward trigger");
        let t = resolve_top(&t);
        let paid = resolve_stack(&pay(&t, P1, Some(pool())));
        assert!(s.player(P1).hand.len() == 1 && paid.player(P1).graveyard.len() == 1);
        assert!(!alive(&paid, id) || paid.object(id).unwrap().damage == 2);
        let countered = resolve_stack(&pay(&t, P1, None));
        assert_eq!(countered.object(id).unwrap().damage, 0);
    }
}

// ----- Riders of Rohan -----

/// Riders of Rohan: two 2/2 Human Knights with trample and haste; dashed,
/// it has haste and goes back to hand at the end step, its tokens staying.
#[test]
fn riders_of_rohan_dash_and_leave_knights_behind() {
    let s = plenty(Scenario::new().hand(P0, &[RIDERS_OF_ROHAN]), P0).build();
    let hard = resolve_stack(&cast(&s, P0, &RIDERS_OF_ROHAN, vec![], pool()));
    let riders = bf(&hard, P0, &RIDERS_OF_ROHAN);
    assert!(!hard.has_keyword(riders, Keyword::Haste));
    let hard = through_end_step(&hard);
    assert!(alive(&hard, riders));
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..pool()
    };
    let s = resolve_stack(&cast(&s, P0, &RIDERS_OF_ROHAN, vec![], dash));
    let riders = bf(&s, P0, &RIDERS_OF_ROHAN);
    assert!(s.has_keyword(riders, Keyword::Haste));
    let knights = named_permanents(&s, P0, "Human Knight");
    assert_eq!(knights.len(), 2);
    for k in knights {
        assert_eq!(pt(&s, k), (2, 2));
        assert!(s.has_keyword(k, Keyword::Trample) && s.has_keyword(k, Keyword::Haste));
    }
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &RIDERS_OF_ROHAN).is_some());
    assert_eq!(named_permanents(&s, P0, "Human Knight").len(), 2);
}

// ----- Song of Eärendil -----

/// Song of Eärendil I: scry 2, then draw two.
#[test]
fn song_of_earendil_scries_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[SONG_OF_EARENDIL])
        .library(P0, &[FOREST, SHOCK, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &SONG_OF_EARENDIL, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Song of Eärendil II: a Treasure and a flying Bird.
#[test]
fn song_of_earendil_makes_a_treasure_and_a_bird() {
    let s = resolve_stack(&at_chapter(Scenario::new(), &SONG_OF_EARENDIL, 2));
    token_of(&s, P0, "Treasure");
    let bird = token_of(&s, P0, "Bird");
    assert_eq!(pt(&s, bird), (2, 2));
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Song of Eärendil III: a flying counter on each creature you control
/// without flying.
#[test]
fn song_of_earendil_lifts_your_creatures() {
    let s = at_chapter(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT]),
        &SONG_OF_EARENDIL,
        3,
    );
    let s = resolve_stack(&s);
    let flying = |id| counters(&s, id, CounterKind::Named("flying".into()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(flying(bears), 1);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(flying(bf(&s, P0, &SERRA_ANGEL)), 0);
    assert_eq!(flying(bf(&s, P1, &HILL_GIANT)), 0);
    assert!(s.find_on_battlefield(P0, &SONG_OF_EARENDIL).is_none());
}

// ----- Summons of Saruman -----

/// Summons of Saruman: amass Orcs X, mill X, and cast one instant or sorcery
/// of mana value X or less from among them for free.
#[test]
fn summons_of_saruman_casts_one_milled_spell() {
    let s = Scenario::new()
        .hand(P0, &[SUMMONS_OF_SARUMAN])
        .library(P0, &[DIVINATION, SHOCK, TIDINGS, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_stack(&cast_x(&s, P0, &SUMMONS_OF_SARUMAN, vec![], 3, pool()));
    assert_eq!(plus_ones(&s, token_of(&s, P0, "Orc Army")), 3);
    let at = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    assert!(
        cast_from(&s, P0, at(&TIDINGS), vec![], free()).is_err(),
        "mana value 5"
    );
    let shocked = cast_from(&s, P0, at(&SHOCK), vec![Target::Player(P1)], free()).unwrap();
    let shocked = resolve_stack(&shocked);
    assert!(shocked.pending.is_none(), "only one spell");
    assert_eq!(shocked.player(P1).life, 18);
    let drawn = cast_from(&s, P0, at(&DIVINATION), vec![], free()).unwrap();
    assert_eq!(resolve_stack(&drawn).player(P0).hand.len(), 2);
    // "You may".
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
}

/// Summons of Saruman: flashback {3}{U}{R} and X cards exiled from your
/// graveyard: exactly X, and itself isn't one of them.
#[test]
fn summons_of_saruman_flashes_back_for_x_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[SUMMONS_OF_SARUMAN, FOREST, SWAMP, PLAINS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let card = at(&SUMMONS_OF_SARUMAN);
    let go = |x: u32, cards: &[&OracleId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(flashback(
                    cards.iter().map(|c| AdditionalCost::Exile(at(c))).collect(),
                ))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(2, &[&FOREST]).is_err());
    assert!(go(1, &[&FOREST, &SWAMP]).is_err());
    let t = resolve_stack(&go(2, &[&FOREST, &SWAMP]).unwrap());
    assert_eq!(plus_ones(&t, token_of(&t, P0, "Orc Army")), 2);
    assert_eq!(t.exile.len(), 3, "the two cards and the Summons");
    assert_eq!(t.player(P0).graveyard.len(), 3, "Plains and the two milled");
}

// ----- Too Greedily, Too Deep -----

/// Too Greedily, Too Deep: a creature card from any graveyard comes in under
/// your control and hits each other creature for its power.
#[test]
fn too_greedily_too_deep_burns_every_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[TOO_GREEDILY_TOO_DEEP])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(try_cast(&s, P0, &TOO_GREEDILY_TOO_DEEP, vec![obj(shock)], pool()).is_err());
    let s = play(&s, P0, &TOO_GREEDILY_TOO_DEEP, vec![obj(giant)]);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

// ----- Treebeard, Gracious Host -----

/// Treebeard, Gracious Host: two Foods, and as many +1/+1 counters as the
/// life gained on a Halfling or Treefolk.
#[test]
fn treebeard_gracious_host_grows_as_you_gain_life() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[TREEBEARD_GRACIOUS_HOST, ANGELS_MERCY])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = resolve_stack(&cast(&s, P0, &TREEBEARD_GRACIOUS_HOST, vec![], pool()));
    let tree = bf(&s, P0, &TREEBEARD_GRACIOUS_HOST);
    assert!(s.has_keyword(tree, Keyword::Trample));
    assert_eq!(named_permanents(&s, P0, "Food").len(), 2);
    let s = play(&s, P0, &ANGELS_MERCY, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bears)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(tree)]));
    assert_eq!(pt(&s, tree), (7, 12));
}

/// Treebeard, Gracious Host: ward {2}.
#[test]
fn treebeard_gracious_host_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TREEBEARD_GRACIOUS_HOST])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let tree = bf(&s, P0, &TREEBEARD_GRACIOUS_HOST);
    let s = resolve_top(&cast(&s, P1, &SHOCK, vec![obj(tree)], pool()));
    let s = resolve_stack(&if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    });
    assert_eq!(s.object(tree).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

// ----- Wake the Dragon -----

/// Wake the Dragon: a black and red 6/6 Dragon with flying and menace.
#[test]
fn wake_the_dragon_makes_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[WAKE_THE_DRAGON])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &WAKE_THE_DRAGON, vec![]);
    let dragon = token_of(&s, P0, "Dragon");
    assert_eq!(pt(&s, dragon), (6, 6));
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Menace));
}

/// Wake the Dragon: flashback {6}{B}{R}, not its mana cost.
#[test]
fn wake_the_dragon_flashes_back() {
    let sc = |n| {
        Scenario::new()
            .graveyard(P0, &[WAKE_THE_DRAGON])
            .mana(P0, ManaType::Black, n)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let go = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &WAKE_THE_DRAGON).unwrap();
        cast_from(s, P0, card, vec![], flashback(vec![]))
    };
    assert!(go(&sc(5)).is_err());
    let s = resolve_top(&go(&sc(7)).unwrap());
    token_of(&s, P0, "Dragon");
    exiled(&s, &WAKE_THE_DRAGON);
}

/// Answers a trigger's request for targets, if there is one (with one legal
/// choice the engine may not ask).
fn aim(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// A 0/20 creature, to measure damage on.
fn target_dummy() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dummy"),
        "Test Dummy",
        "{1}",
        &["Golem"],
        0,
        20,
    )
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

// ----- Aragorn, Hornburg Hero -----

/// Aragorn, Hornburg Hero: attackers have first strike and renown 1. The
/// first hit only makes the creature renowned (ruling); a later one doubles
/// its +1/+1 counters.
#[test]
fn aragorn_hornburg_hero_doubles_the_counters_of_renowned_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ARAGORN_HORNBURG_HERO, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .life(P1, 40)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(!s.has_keyword(bf(&s, P0, &ARAGORN_HORNBURG_HERO), Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.player(P1).life == 38 && s.priority.is_some());
    assert_eq!(s.stack.len(), 1, "renown alone");
    let s = resolve_stack(&s);
    assert!(is_renowned(&s, bears));
    assert_eq!(plus_ones(&s, bears), 1);
    let mut s = s;
    for (life, counters) in [(35, 2), (31, 4)] {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn
                && matches!(s.pending, Some(Decision::DeclareAttackers { player }) if player == P0)
        });
        s = attack(&s, P0, &[bears], P1);
        s = advance_until(&s, |s| s.player(P1).life == life && s.priority.is_some());
        s = resolve_stack(&s);
        assert_eq!(plus_ones(&s, bears), counters);
    }
}

// ----- Legolas's Quick Reflexes -----

/// Legolas's Quick Reflexes: with split second nobody can answer it; the
/// creature untaps, gains reach and hexproof, and shoots when it's tapped.
#[test]
fn legolass_quick_reflexes_shoots_when_the_creature_taps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, MOUNTAIN])
        .hand(P0, &[LEGOLASS_QUICK_REFLEXES])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 1)
        .build();
    let (giant, angel) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let shock =
        |s: &GameState| try_cast(s, P1, &SHOCK, vec![obj(giant)], Payment::tap(&[mountain]));
    let on_stack = cast(&s, P0, &LEGOLASS_QUICK_REFLEXES, vec![obj(giant)], pool());
    let theirs = act(&on_stack, GameAction::pass(P0));
    assert!(shock(&theirs).is_err(), "split second");
    let s = resolve_top(&on_stack);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Reach) && s.has_keyword(giant, Keyword::Hexproof));
    assert!(shock(&act(&s, GameAction::pass(P0))).is_err(), "hexproof");
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let shot = resolve_stack(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(damage_on(&shot, angel), 3);
    // "Up to one".
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(damage_on(&none, angel), 0);
}

// ----- Gimli's Reckless Might -----

/// Gimli's Reckless Might: haste, and with total power 8 an attacker may
/// fight a creature you don't control.
#[test]
fn gimlis_reckless_might_makes_an_attacker_fight() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GIMLIS_RECKLESS_MIGHT, CRAW_WURM, GRIZZLY_BEARS, MOUNTAIN],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SHOCK])
        .build();
    let (wurm, bears) = (bf(&s, P0, &CRAW_WURM), bf(&s, P0, &GRIZZLY_BEARS));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(lions, Keyword::Haste));
    let s = attack(&to_declare_attackers(&s), P0, &[wurm], P1);
    // The Bears aren't attacking.
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bears), obj(lions)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let alone = resolve_stack(&choose_targets(&s, P0, vec![obj(wurm)]));
    assert_eq!(damage_on(&alone, wurm), 0);
    let s = choose_targets(&s, P0, vec![obj(wurm), obj(lions)]);
    let fought = resolve_stack(&s);
    assert!(!alive(&fought, lions));
    assert_eq!(damage_on(&fought, wurm), 2);
    // Checked again as it resolves (ruling): total power 6 by then.
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::tap(&[mountain]));
    let s = resolve_stack(&s);
    assert!(alive(&s, lions));
    assert_eq!(damage_on(&s, wurm), 0);
}

/// Gimli's Reckless Might: total power 6 doesn't trigger it.
#[test]
fn gimlis_reckless_might_needs_total_power_eight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GIMLIS_RECKLESS_MIGHT, CRAW_WURM])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &CRAW_WURM)], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Isengard Unleashed -----

/// Isengard Unleashed: your sources deal triple damage to opponents and
/// their permanents, not to your own things, and theirs deal the usual. Two
/// of them multiply by nine (ruling).
#[test]
fn isengard_unleashed_triples_your_damage() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ISENGARD_UNLEASHED, SHOCK, SHOCK, SHOCK, SHOCK])
            .hand(P1, &[SHOCK])
            .permanent(P0, target_dummy())
            .permanent(P1, target_dummy())
            .life(P1, 40)
            .mana(P0, ManaType::Red, 9)
            .mana(P1, ManaType::Red, 1),
        P0,
    )
    .build();
    let mine = token_of(&s, P0, "Test Dummy");
    let theirs = token_of(&s, P1, "Test Dummy");
    let s = play(&s, P0, &ISENGARD_UNLEASHED, vec![]);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 34);
    let s = play(&s, P0, &SHOCK, vec![obj(theirs)]);
    assert_eq!(damage_on(&s, theirs), 6);
    let s = play(&s, P0, &SHOCK, vec![obj(mine)]);
    assert_eq!(damage_on(&s, mine), 2);
    let back = act(&s, GameAction::pass(P0));
    let back = cast(&back, P1, &SHOCK, vec![Target::Player(P0)], pool());
    assert_eq!(resolve_top(&back).player(P0).life, 18);
    let card = s.find_in_graveyard(P0, &ISENGARD_UNLEASHED).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback(vec![])).unwrap());
    exiled(&s, &ISENGARD_UNLEASHED);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
}

/// Isengard Unleashed: damage can't be prevented, and only this turn.
#[test]
fn isengard_unleashed_beats_a_fog() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HOLY_DAY, ISENGARD_UNLEASHED])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let fogged = hit_unblocked(&play(&s, P0, &HOLY_DAY, vec![]), bears);
    assert_eq!(fogged.player(P1).life, 20);
    let s = play(&s, P0, &HOLY_DAY, vec![]);
    let s = hit_unblocked(&play(&s, P0, &ISENGARD_UNLEASHED, vec![]), bears);
    assert_eq!(s.player(P1).life, 14);
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(hit_unblocked(&next, bears).player(P1).life, 12);
}

// ----- Rohirrim Chargers -----

/// Rohirrim Chargers: exerted, it finds the next Equipment, which comes in
/// attached; the other revealed cards go to the bottom.
#[test]
fn rohirrim_chargers_ride_into_an_equipment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROHIRRIM_CHARGERS])
        .library(P0, &[FOREST, SHOCK, SHORT_SWORD, ISLAND, SWAMP])
        .build();
    let chargers = bf(&s, P0, &ROHIRRIM_CHARGERS);
    let calm = attack(&s, P0, &[chargers], P1);
    assert!(calm.stack.is_empty());
    let s = resolve_stack(&attack_exerting(&s, P0, &[chargers], &[chargers], P1));
    assert!(s.find_on_battlefield(P0, &SHORT_SWORD).is_some());
    assert_eq!(pt(&s, chargers), (5, 5));
    let library: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .map(|c| s.object(*c).unwrap().card.name.clone())
        .collect();
    assert_eq!(library[..2], ["Island", "Swamp"]);
    assert_eq!(library.len(), 4);
}

/// Rohirrim Chargers: with the exerted creature gone the Equipment enters
/// unattached (ruling); with no Equipment every card goes to the bottom.
#[test]
fn rohirrim_chargers_without_a_rider_or_a_weapon() {
    let sc = |library: &[OracleId]| {
        plenty(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[ROHIRRIM_CHARGERS, GRIZZLY_BEARS])
                .hand(P0, &[MURDER])
                .library(P0, library),
            P0,
        )
        .build()
    };
    let s = sc(&[FOREST, SHORT_SWORD]);
    let chargers = bf(&s, P0, &ROHIRRIM_CHARGERS);
    let s = attack_exerting(&s, P0, &[chargers], &[chargers], P1);
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![obj(chargers)], pool()));
    assert!(!alive(&s, chargers));
    assert!(s.find_on_battlefield(P0, &SHORT_SWORD).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    let s = sc(&[FOREST, ISLAND]);
    let chargers = bf(&s, P0, &ROHIRRIM_CHARGERS);
    let s = resolve_stack(&attack_exerting(&s, P0, &[chargers], &[chargers], P1));
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(pt(&s, chargers), (4, 4));
}

/// Rohirrim Chargers: any creature you exert, and the Equipment goes on that
/// one.
#[test]
fn rohirrim_chargers_arm_another_exerted_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROHIRRIM_CHARGERS, EMBERHORN_MINOTAUR])
        .library(P0, &[SHORT_SWORD])
        .build();
    let minotaur = bf(&s, P0, &EMBERHORN_MINOTAUR);
    let before = pt(&s, minotaur);
    let s = resolve_stack(&attack_exerting(&s, P0, &[minotaur], &[minotaur], P1));
    // Its own +1/+1, and the Short Sword's.
    assert_eq!(pt(&s, minotaur), (before.0 + 2, before.1 + 2));
}

// ----- Arboreal Alliance -----

/// Arboreal Alliance: an X/X Treefolk, copied when an Elf attacks: once,
/// however many Elves, and not for others.
#[test]
fn arboreal_alliance_populates_when_elves_attack() {
    let s = Scenario::new()
        .hand(P0, &[ARBOREAL_ALLIANCE])
        .battlefield(P0, &[LLANOWAR_ELVES, ELVISH_WARRIOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_stack(&cast_x(&s, P0, &ARBOREAL_ALLIANCE, vec![], 4, pool()));
    assert_eq!(pt(&s, token_of(&s, P0, "Treefolk")), (4, 4));
    let s = to_declare_attackers(&s);
    let bears = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(bears.stack.is_empty());
    let elves = [bf(&s, P0, &LLANOWAR_ELVES), bf(&s, P0, &ELVISH_WARRIOR)];
    let s = attack(&s, P0, &elves, P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let s = if s.pending.is_some() {
        let t = token_of(&s, P0, "Treefolk");
        choose(&s, P0, vec![t])
    } else {
        s
    };
    let trees = named_permanents(&s, P0, "Treefolk");
    assert_eq!(trees.len(), 2);
    assert_eq!(pt(&s, trees[1]), (4, 4));
}

/// Arboreal Alliance: with X = 0 the Treefolk dies at once (ruling).
#[test]
fn arboreal_alliance_for_zero_makes_a_treefolk_that_dies() {
    let s = Scenario::new()
        .hand(P0, &[ARBOREAL_ALLIANCE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast_x(&s, P0, &ARBOREAL_ALLIANCE, vec![], 0, pool()));
    assert!(s.find_on_battlefield(P0, &ARBOREAL_ALLIANCE).is_some());
    assert!(named_permanents(&s, P0, "Treefolk").is_empty());
}

// ----- Galadriel, Light of Valinor -----

/// Galadriel, Light of Valinor: each mode once a turn; a fourth creature
/// does nothing.
#[test]
fn galadriel_light_of_valinor_uses_each_mode_once_a_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GALADRIEL_LIGHT_OF_VALINOR])
            .hand(
                P0,
                &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS],
            )
            .library(P0, &[FOREST, ISLAND, SWAMP]),
        P0,
    )
    .build();
    let galadriel = bf(&s, P0, &GALADRIEL_LIGHT_OF_VALINOR);
    let green = |s: &GameState| s.player(P0).mana_pool.get(ManaType::Green);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let before = green(&s);
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(green(&s), before + 3);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let again = GameAction::ChooseOption {
        player: P0,
        option: 0,
    };
    assert!(apply(&s, again, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(plus_ones(&s, galadriel), 1);
    for id in s.find_all_on_battlefield(P0, &GRIZZLY_BEARS) {
        assert_eq!(plus_ones(&s, id), 1);
    }
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    // Only the last mode is left, whether or not it's asked for.
    let s = if s.pending.is_some() {
        option(&s, P0, 2)
    } else {
        s
    };
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert_eq!(plus_ones(&s, galadriel), 1);
}

// ----- Rally the Galadhrim -----

/// Rally the Galadhrim: a token copy of your creature; conspired, a copy of
/// the spell may copy another.
#[test]
fn rally_the_galadhrim_conspires_for_a_second_token() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RALLY_THE_GALADHRIM])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = |c: &OracleId| bf(&s, P0, c);
    let (elves, bears, lions) = (id(&LLANOWAR_ELVES), id(&GRIZZLY_BEARS), id(&SAVANNAH_LIONS));
    let go = |target: ObjectId, tapped: Vec<ObjectId>| {
        let paid = Payment {
            additional: vec![AdditionalCost::Conspire(tapped)],
            ..pool()
        };
        try_cast(&s, P0, &RALLY_THE_GALADHRIM, vec![obj(target)], paid)
    };
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(go(giant, vec![elves, bears]).is_err(), "not yours");
    assert!(go(bears, vec![elves, lions]).is_err(), "a white creature");
    let plain = play(&s, P0, &RALLY_THE_GALADHRIM, vec![obj(bears)]);
    assert_eq!(plain.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    let mut t = go(bears, vec![elves, bears]).unwrap();
    assert!(t.object(elves).unwrap().tapped && t.object(bears).unwrap().tapped);
    while !t.stack.is_empty() || t.pending.is_some() {
        t = if t.pending.is_some() {
            choose_targets(&t, P0, vec![obj(lions)])
        } else {
            resolve_top(&t)
        };
    }
    for card in [&GRIZZLY_BEARS, &SAVANNAH_LIONS] {
        let all = t.find_all_on_battlefield(P0, card);
        assert_eq!(all.len(), 2);
        assert!(!t.object(all[1]).unwrap().tapped);
    }
}

// ----- Galadriel's Dismissal -----

/// Galadriel's Dismissal: a creature phases out with its Equipment, and
/// back in as its controller untaps.
#[test]
fn galadriels_dismissal_phases_out_one_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P1, &SHORT_SWORD, P1, &GRIZZLY_BEARS)
        .hand(P0, &[GALADRIELS_DISMISSAL])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P1, 3)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let sword = bf(&s, P1, &SHORT_SWORD);
    // Unkicked, a player isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &GALADRIELS_DISMISSAL,
            vec![Target::Player(P1)],
            pool()
        )
        .is_err()
    );
    let s = play(&s, P0, &GALADRIELS_DISMISSAL, vec![obj(bears)]);
    assert!(!alive(&s, bears) && !alive(&s, sword) && alive(&s, giant));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(alive(&s, bears));
    assert_eq!(pt(&s, bears), (3, 3), "the Sword still attached");
}

/// Galadriel's Dismissal: kicked, each creature target player controls.
#[test]
fn galadriels_dismissal_kicked_phases_out_a_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .hand(P0, &[GALADRIELS_DISMISSAL])
        .mana(P0, ManaType::White, 4)
        .build();
    let kicking = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &GALADRIELS_DISMISSAL,
        vec![Target::Player(P1)],
        kicking,
    ));
    assert!(s.creatures_controlled_by(P1).is_empty());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

// ----- Mists of Lórien -----

/// Mists of Lórien: the target and every other nonland permanent of its mana
/// value go to their owners' hands.
#[test]
fn mists_of_lorien_returns_everything_of_that_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT, MOX_PEARL, ISLAND])
        .hand(P0, &[MISTS_OF_LORIEN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert!(try_cast(&s, P0, &MISTS_OF_LORIEN, vec![obj(forest)], pool()).is_err());
    let piker = play(
        &s,
        P0,
        &MISTS_OF_LORIEN,
        vec![obj(bf(&s, P1, &GOBLIN_PIKER))],
    );
    assert!(piker.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(piker.find_in_hand(P1, &GOBLIN_PIKER).is_some());
    assert!(piker.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(piker.find_on_battlefield(P1, &MOX_PEARL).is_some());
    let mox = play(&s, P0, &MISTS_OF_LORIEN, vec![obj(bf(&s, P1, &MOX_PEARL))]);
    assert_eq!(mox.player(P1).hand.len(), 1, "lands stay");
}

/// Mists of Lórien: replicated once, the copy may have another target.
#[test]
fn mists_of_lorien_replicates() {
    let s = Scenario::new()
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[MISTS_OF_LORIEN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let paid = Payment {
        additional: vec![AdditionalCost::Replicate {
            instance: 0,
            times: 1,
        }],
        ..pool()
    };
    let giant = bf(&s, P1, &HILL_GIANT);
    let piker = vec![obj(bf(&s, P1, &GOBLIN_PIKER))];
    let mut s = cast(&s, P0, &MISTS_OF_LORIEN, piker, paid);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![obj(giant)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Olórin's Searing Light -----

/// Olórin's Searing Light: the opponent picks among their strongest
/// creatures; with spell mastery they're dealt its last power.
#[test]
fn olorins_searing_light_exiles_the_strongest_creature() {
    for (yard, life) in [(vec![SHOCK, DIVINATION], 15), (vec![SHOCK, FOREST], 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[CRAW_WURM])
            .battlefield(P1, &[SERRA_ANGEL, AIR_ELEMENTAL, GRIZZLY_BEARS])
            .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &AIR_ELEMENTAL, CounterKind::PlusOnePlusOne, 1)
            .graveyard(P0, &yard)
            .hand(P0, &[OLORINS_SEARING_LIGHT])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::White, 1)
            .build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = play(&s, P0, &OLORINS_SEARING_LIGHT, vec![]);
        let weak = GameAction::ChooseObjects {
            player: P1,
            objects: vec![bears],
        };
        assert!(apply(&s, weak, &ApplyFlags::NONE).is_err());
        let s = choose(&s, P1, vec![angel]);
        exiled(&s, &SERRA_ANGEL);
        assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
        assert_eq!((s.player(P0).life, s.player(P1).life), (20, life));
    }
}

/// Olórin's Searing Light: an opponent with no creature exiles nothing and
/// is dealt nothing.
#[test]
fn olorins_searing_light_against_an_empty_board() {
    let s = Scenario::new()
        .graveyard(P0, &[SHOCK, DIVINATION])
        .hand(P0, &[OLORINS_SEARING_LIGHT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = play(&s, P0, &OLORINS_SEARING_LIGHT, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Sorcerous Squall -----

/// Sorcerous Squall: delves, mills nine, and casts one instant or sorcery
/// from the whole graveyard for free, exiled afterwards.
#[test]
fn sorcerous_squall_steals_a_spell_from_their_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SORCEROUS_SQUALL])
        .graveyard(P0, &[FOREST; 6])
        .graveyard(P1, &[DIVINATION, HILL_GIANT])
        .library(P1, &[SHOCK])
        .unknown_library(P1, 9)
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let paid = Payment {
        additional: vec![AdditionalCost::Delve(s.player(P0).graveyard.clone())],
        ..pool()
    };
    let target = vec![Target::Player(P1)];
    assert!(
        try_cast(
            &s,
            P0,
            &SORCEROUS_SQUALL,
            vec![Target::Player(P0)],
            paid.clone()
        )
        .is_err()
    );
    let s = resolve_top(&cast(&s, P0, &SORCEROUS_SQUALL, target, paid));
    assert_eq!(s.player(P1).library.len(), 1);
    let at = |c: &OracleId| s.find_in_graveyard(P1, c).unwrap();
    assert!(cast_from(&s, P0, at(&HILL_GIANT), vec![], free()).is_err());
    // One that was there before.
    let old = resolve_stack(&cast_from(&s, P0, at(&DIVINATION), vec![], free()).unwrap());
    assert_eq!(old.player(P0).hand.len(), 2);
    exiled(&old, &DIVINATION);
    assert!(old.pending.is_none(), "only one");
    let new = cast_from(&s, P0, at(&SHOCK), vec![Target::Player(P1)], free()).unwrap();
    let new = resolve_stack(&new);
    assert_eq!(new.player(P1).life, 18);
    exiled(&new, &SHOCK);
    let none = option(&s, P0, 0);
    assert!(none.exile.len() == 6 && none.stack.is_empty());
}

// ----- Rammas Echor, Ancient Shield -----

/// Rammas Echor, Ancient Shield: your second spell each turn draws a card
/// and makes a Wall; the first and third don't.
#[test]
fn rammas_echor_ancient_shield_rewards_the_second_spell() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[RAMMAS_ECHOR_ANCIENT_SHIELD])
            .hand(P0, &[SHOCK, SHOCK, SHOCK])
            .library(P0, &[FOREST, FOREST]),
        P0,
    )
    .build();
    let mut s = s;
    for (n, walls) in [(1, 0), (2, 1), (3, 1)] {
        s = resolve_stack(&cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool()));
        let made = named_permanents(&s, P0, "Wall");
        assert_eq!(made.len(), walls, "after spell {n}");
        for w in made {
            assert_eq!(pt(&s, w), (0, 3));
            assert!(s.has_keyword(w, Keyword::Defender));
        }
    }
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rammas Echor, Ancient Shield: at your combat, your creatures with
/// defender gain exalted.
#[test]
fn rammas_echor_ancient_shield_exalts_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RAMMAS_ECHOR_ANCIENT_SHIELD,
                WALL_OF_STONE,
                WALL_OF_AIR,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[WALL_OF_AIR])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = to_declare_attackers(&s);
    let alone = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&alone, bears), (4, 4));
    let two = attack(&s, P0, &[bears, giant], P1);
    assert!(two.stack.is_empty());
}

// ----- Courageous Resolve -----

/// Courageous Resolve: protection from your opponents only, and a card. At 6
/// life there's no fateful hour.
#[test]
fn courageous_resolve_protects_from_your_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[COURAGEOUS_RESOLVE, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P0, &[FOREST])
        .life(P0, 6)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &COURAGEOUS_RESOLVE, vec![obj(giant)], pool()).is_err());
    let s = play(&s, P0, &COURAGEOUS_RESOLVE, vec![obj(bears)]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    try_cast(&s, P0, &SHOCK, vec![obj(bears)], pool()).unwrap();
    let theirs = act(&s, GameAction::pass(P0));
    assert!(try_cast(&theirs, P1, &SHOCK, vec![obj(bears)], pool()).is_err());
    let hit = resolve_top(&cast(&theirs, P1, &SHOCK, vec![Target::Player(P0)], pool()));
    assert_eq!(hit.player(P0).life, 4);
}

/// Courageous Resolve: at 5 life you can't lose life, pay life or lose the
/// game this turn, even drawing from an empty library; next turn you can.
#[test]
fn courageous_resolve_keeps_you_alive_in_the_fateful_hour() {
    let sc = |life| {
        Scenario::new()
            .battlefield(P0, &[MANA_CONFLUENCE])
            .hand(P0, &[COURAGEOUS_RESOLVE])
            .hand(P1, &[SHOCK, SHOCK])
            .life(P0, life)
            .mana(P0, ManaType::White, 3)
            .mana(P1, ManaType::Red, 2)
            .unknown_library(P1, 5)
            .build()
    };
    let dead = play(&sc(6), P0, &COURAGEOUS_RESOLVE, vec![]);
    assert!(!dead.player(P0).in_game(), "an empty library");
    let s = play(&sc(5), P0, &COURAGEOUS_RESOLVE, vec![]);
    assert!(s.player(P0).in_game());
    let confluence = bf(&s, P0, &MANA_CONFLUENCE);
    let tap = |s: &GameState| activate_for_mana(s, P0, confluence, 0, pool(), ManaType::White);
    tap(&sc(5)).unwrap();
    assert!(tap(&s).is_err(), "no life can be paid");
    let theirs = act(&s, GameAction::pass(P0));
    let hit = cast(&theirs, P1, &SHOCK, vec![Target::Player(P0)], pool());
    assert_eq!(resolve_top(&hit).player(P0).life, 5);
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    let i = next.turn.number;
    assert!(next.player(P0).in_game() && i > s.turn.number);
    tap(&advance_until(&next, |s| s.priority == Some(P0))).unwrap();
}

/// Courageous Resolve: with its target gone it does nothing at all (ruling).
#[test]
fn courageous_resolve_fizzles_with_its_target() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[COURAGEOUS_RESOLVE, MURDER])
            .library(P0, &[FOREST])
            .life(P0, 3),
        P0,
    )
    .build();
    let bears = vec![obj(bf(&s, P0, &GRIZZLY_BEARS))];
    let s = cast(&s, P0, &COURAGEOUS_RESOLVE, bears.clone(), pool());
    let s = resolve_stack(&cast(&s, P0, &MURDER, bears, pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Courageous Resolve: in the fateful hour an opponent can't win either
/// (ruling: a Triskaidekaphile at upkeep, here an instant).
#[test]
fn courageous_resolve_keeps_an_opponent_from_winning() {
    let win = CardDefinition::instant(OracleId::new("test-win"), "Test Win", "{0}").spell(
        vec![],
        Effect::WinGame {
            player: PlayerRef::Controller,
        },
    );
    let after = |life| {
        let s = Scenario::new()
            .hand(P0, &[COURAGEOUS_RESOLVE])
            .library(P0, &[FOREST])
            .card_in_hand(P1, win.clone())
            .life(P0, life)
            .mana(P0, ManaType::White, 3)
            .build();
        let s = act(
            &play(&s, P0, &COURAGEOUS_RESOLVE, vec![]),
            GameAction::pass(P0),
        );
        let card = s.find_in_hand_named(P1, "Test Win").unwrap();
        resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap())
    };
    assert!(!after(6).player(P0).in_game());
    assert!(after(5).player(P0).in_game());
}

// ----- Gandalf of the Secret Fire -----

/// Gandalf of the Secret Fire: an instant from your hand on the opponent's
/// turn is exiled with three time counters and suspend as it resolves, and
/// comes back at your third upkeep.
#[test]
fn gandalf_of_the_secret_fire_suspends_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GANDALF_OF_THE_SECRET_FIRE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pool());
    assert_eq!(s.stack.len(), 2);
    let mut s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    let time = |s: &GameState| counters(s, exiled(s, &SHOCK), CounterKind::time());
    assert_eq!(time(&s), 3);
    for left in [2, 1, 0] {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        assert_eq!(s.turn.step, Step::Upkeep);
        s = resolve_top(&s);
        assert_eq!(time(&s), left);
    }
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "from exile, on your turn: no trigger");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Gandalf of the Secret Fire: not on your own turn, and not if the spell
/// doesn't resolve.
#[test]
fn gandalf_of_the_secret_fire_needs_an_opponents_turn_and_a_resolution() {
    let sc = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[GANDALF_OF_THE_SECRET_FIRE])
            .hand(P0, &[SHOCK])
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Blue, 2)
            .build()
    };
    let target = || vec![Target::Player(P1)];
    let mine = cast(&sc(P0), P0, &SHOCK, target(), pool());
    assert_eq!(mine.stack.len(), 1);
    let s = act(&sc(P1), GameAction::pass(P1));
    let s = cast(&s, P0, &SHOCK, target(), pool());
    let s = act(&s, GameAction::pass(P0));
    let shock = spell_at(&s, 0);
    let s = resolve_stack(&cast(&s, P1, &COUNTERSPELL, vec![obj(shock)], pool()));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

// ----- Call Forth the Tempest -----

/// Call Forth the Tempest: cascades twice, then deals damage equal to the
/// total mana value of your other spells this turn: resolved, countered or
/// cascaded into, with X as it was on the stack.
#[test]
fn call_forth_the_tempest_counts_the_other_spells_you_cast() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CALL_FORTH_THE_TEMPEST, BLAZE, SHOCK])
            .library(P0, &[FOREST, HILL_GIANT, ISLAND, SHOCK, SWAMP])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P1, target_dummy())
            .hand(P1, &[COUNTERSPELL, SHOCK])
            .mana(P1, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 1),
        P0,
    )
    .build();
    let face = || vec![Target::Player(P1)];
    // Blaze for 2 (mana value 3), countered; and the opponent's own spells
    // don't count.
    let s = cast_x(&s, P0, &BLAZE, face(), 2, pool());
    let s = act(&s, GameAction::pass(P0));
    let blaze = spell_at(&s, 0);
    let s = resolve_stack(&cast(&s, P1, &COUNTERSPELL, vec![obj(blaze)], pool()));
    assert_eq!(s.player(P1).life, 20);
    let s = cast(&s, P0, &CALL_FORTH_THE_TEMPEST, vec![], pool());
    assert_eq!(s.stack.len(), 3, "cascade, cascade");
    let s = resolve_top(&s);
    let giant = exiled(&s, &HILL_GIANT);
    let s = cast_from(&s, P0, giant, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(&s, P0, shock, face(), free()).unwrap();
    let s = resolve_stack(&s);
    // 3 for Blaze, 4 for Hill Giant, 1 for Shock.
    assert_eq!(damage_on(&s, token_of(&s, P1, "Test Dummy")), 8);
    assert_eq!(damage_on(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
    assert_eq!(s.player(P1).life, 18);
}

/// Call Forth the Tempest: as the only spell it deals nothing, cascades
/// declined.
#[test]
fn call_forth_the_tempest_alone_deals_nothing() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CALL_FORTH_THE_TEMPEST])
            .library(P0, &[HILL_GIANT, SHOCK])
            .permanent(P1, target_dummy()),
        P0,
    )
    .build();
    let s = cast(&s, P0, &CALL_FORTH_THE_TEMPEST, vec![], pool());
    let s = option(&resolve_top(&s), P0, 0);
    let s = option(&resolve_top(&s), P0, 0);
    let s = resolve_stack(&s);
    assert_eq!(damage_on(&s, token_of(&s, P1, "Test Dummy")), 0);
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Witch-king, Sky Scourge -----

/// Witch-king, Sky Scourge: attacking Wraiths exile that many cards from
/// your library for their total power, one that has left counting with its
/// last; you may play them this turn.
#[test]
fn witch_king_sky_scourge_plays_cards_from_the_top() {
    let s = plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WITCH_KING_SKY_SCOURGE, GRIZZLY_BEARS])
            .permanent(P0, test_wraith())
            .hand(P0, &[SHOCK])
            .library(P0, &[FOREST, LIGHTNING_BOLT])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
        P0,
    )
    .build();
    let king = bf(&s, P0, &WITCH_KING_SKY_SCOURGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wraith = token_of(&s, P0, "Test Wraith");
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[king, wraith, bears], P1);
    assert_eq!(s.stack.len(), 1);
    let usual = resolve_stack(&s);
    assert_eq!(usual.exile.len(), 6);
    let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![obj(wraith)], pool()));
    assert_eq!(s.exile.len(), 6);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let forest = exiled(&s, &FOREST);
    cast_from(&s, P0, bolt, vec![Target::Player(P1)], pool()).unwrap();
    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    act(&main, GameAction::play_land(P0, forest).build());
    let next = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let late = GameAction::play_land(P0, forest).build();
    assert!(apply(&next, late, &ApplyFlags::NONE).is_err());
}

/// Witch-king, Sky Scourge: undying brings it back once.
#[test]
fn witch_king_sky_scourge_is_undying() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WITCH_KING_SKY_SCOURGE])
            .hand(P0, &[TERMINATE, TERMINATE]),
        P0,
    )
    .build();
    let kill = |s: &GameState| {
        let king = bf(s, P0, &WITCH_KING_SKY_SCOURGE);
        resolve_stack(&cast(s, P0, &TERMINATE, vec![obj(king)], pool()))
    };
    let s = kill(&s);
    let king = bf(&s, P0, &WITCH_KING_SKY_SCOURGE);
    assert_eq!(pt(&s, king), (6, 6));
    let s = kill(&s);
    assert!(s.find_in_graveyard(P0, &WITCH_KING_SKY_SCOURGE).is_some());
}

// ----- Mordor on the March -----

/// Mordor on the March: a hasty token copy of an exiled creature card, gone
/// at the end step; storm copies it for each spell before it.
#[test]
fn mordor_on_the_march_storms_with_token_copies() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHOCK, MORDOR_ON_THE_MARCH])
            .graveyard(P0, &[SERRA_ANGEL, HILL_GIANT, FOREST])
            .graveyard(P1, &[CRAW_WURM]),
        P0,
    )
    .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let wurm = s.find_in_graveyard(P1, &CRAW_WURM).unwrap();
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = resolve_stack(&cast(&s, P0, &MORDOR_ON_THE_MARCH, vec![], pool()));
    let theirs = GameAction::ChooseObjects {
        player: P0,
        objects: vec![wurm],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&choose(&s, P0, vec![angel]));
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![giant]));
    for card in [&SERRA_ANGEL, &HILL_GIANT] {
        exiled(&s, card);
        assert!(s.has_keyword(bf(&s, P0, card), Keyword::Haste));
    }
    let s = through_end_step(&s);
    assert!(s.creatures_controlled_by(P0).is_empty());
    assert_eq!(s.exile.len(), 2, "the cards stay exiled");
}

/// Mordor on the March: with no creature card there's no token.
#[test]
fn mordor_on_the_march_with_an_empty_graveyard() {
    let s = plenty(Scenario::new().hand(P0, &[MORDOR_ON_THE_MARCH]), P0).build();
    let s = resolve_stack(&cast(&s, P0, &MORDOR_ON_THE_MARCH, vec![], pool()));
    assert!(s.pending.is_none() && s.battlefield.is_empty());
}

// ----- Fell Beast of Mordor -----

/// Fell Beast of Mordor: devours two, drains for its counters as it enters
/// and again as it attacks.
#[test]
fn fell_beast_of_mordor_devours_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, TUKTUK_RUBBLEFORT])
        .hand(P0, &[FELL_BEAST_OF_MORDOR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let food = vec![bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS)];
    let s = play(&s, P0, &FELL_BEAST_OF_MORDOR, vec![]);
    let s = choose(&s, P0, food);
    let s = resolve_stack(&aim(&s, P0, vec![Target::Player(P1)]));
    let beast = bf(&s, P0, &FELL_BEAST_OF_MORDOR);
    assert_eq!(pt(&s, beast), (5, 5));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    let s = attack(&to_declare_attackers(&s), P0, &[beast], P1);
    let s = resolve_stack(&aim(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}

/// Fell Beast of Mordor: gone before its ability resolves, the counters it
/// last had count (ruling).
#[test]
fn fell_beast_of_mordor_remembers_its_counters() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[FELL_BEAST_OF_MORDOR, TERMINATE]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &FELL_BEAST_OF_MORDOR, vec![]);
    let s = aim(&choose(&s, P0, vec![bears]), P0, vec![Target::Player(P1)]);
    let beast = bf(&s, P0, &FELL_BEAST_OF_MORDOR);
    let s = resolve_stack(&cast(&s, P0, &TERMINATE, vec![obj(beast)], pool()));
    assert!(!alive(&s, beast));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Wake the Dragon: a 6/6 flying, menacing Dragon that takes an artifact
/// from the player it hits.
#[test]
fn wake_the_dragon_makes_a_dragon_that_steals_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[WAKE_THE_DRAGON])
        .battlefield(P0, &[TUKTUK_RUBBLEFORT, MOX_PEARL])
        .battlefield(P1, &[SOL_RING, FOREST])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &WAKE_THE_DRAGON, vec![]);
    let dragon = token_of(&s, P0, "Dragon");
    assert_eq!(pt(&s, dragon), (6, 6));
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Menace));
    let s = attack(&to_declare_attackers(&s), P0, &[dragon], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || s.priority.is_some())
    });
    assert_eq!(s.player(P1).life, 14);
    let ring = bf(&s, P1, &SOL_RING);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(ring)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(bf(&s, P0, &SOL_RING), ring);
}
