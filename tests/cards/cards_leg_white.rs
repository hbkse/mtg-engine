//! Behaviour tests for the white Legends (LEG) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn intervention() -> CounterKind {
    CounterKind::Named("intervention".into())
}

/// Divine Intervention: it enters with two intervention counters, loses one
/// each upkeep of its controller, and the game is a draw when its
/// controller removes the last one.
#[test]
fn divine_intervention_counts_down_to_a_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[DIVINE_INTERVENTION])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_INTERVENTION,
        vec![],
        Payment::tap(&plains),
    ));
    let di = s.find_on_battlefield(P0, &DIVINE_INTERVENTION).unwrap();
    assert_eq!(s.object(di).unwrap().counter(&intervention()), 2);

    // P1's turn: nothing; P0's next upkeep removes one.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert_eq!(s.object(di).unwrap().counter(&intervention()), 1);
    assert_eq!(s.status, GameStatus::InProgress);

    // The upkeep after that removes the last: the game is a draw.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    let s = advance_until(&s, |s| {
        s.is_finished() || (s.turn.active_player == P0 && s.turn.step == Step::Draw)
    });
    assert_eq!(s.status, GameStatus::Finished { winner: None });
}

/// Divine Intervention's ruling: the last counter removed by an effect an
/// opponent controls doesn't trigger it (and it never will).
#[test]
fn divine_intervention_ignores_an_opponents_removal() {
    let remover = CardDefinition::instant(OracleId::new("test-remover"), "Remover", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::RemoveCounters {
            from: Objects::Target(0),
            counter: intervention(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DIVINE_INTERVENTION])
        .counters(P0, &DIVINE_INTERVENTION, intervention(), 1)
        .card_in_hand(P1, remover)
        .build();
    let di = s.find_on_battlefield(P0, &DIVINE_INTERVENTION).unwrap();
    let card = s.find_in_hand_named(P1, "Remover").unwrap();
    let s = resolve_top(
        &cast_from(&s, P1, card, vec![Target::Object(di)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.object(di).unwrap().counter(&intervention()), 0);
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Rampage 2 only for a creature without rampage; not once the first
/// combat phase's declare blockers step has begun.
#[test]
fn rapid_fire_gives_rampage_once_before_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CRAW_GIANT])
        .hand(P0, &[RAPID_FIRE])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P1, 3)
        .build();
    let rampages = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .filter(|a| KeywordAbility::Rampage.is(a))
            .count()
    };
    for card in [BEAR_CUB, CRAW_GIANT] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RAPID_FIRE,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ));
        assert!(s.has_keyword(id, Keyword::FirstStrike));
        assert_eq!(rampages(&s, id), 1);
    }
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let late = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let late = Scenario::new().mana(P0, ManaType::White, 4).add_to(&late);
    assert!(
        try_cast(
            &late,
            P0,
            &RAPID_FIRE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// A creature with these keywords and no mana cost.
fn plain(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// Whether a creature with these landwalks attacking P1, who controls these
/// lands, can be blocked while P0 controls `card`.
fn blocked_despite(card: &OracleId, keywords: &[Keyword], lands: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .permanent(P0, plain("Walker", 2, 2, keywords))
        .battlefield(P1, lands)
        .permanent(P1, plain("Ox", 2, 2, &[]))
        .build();
    let (walker, ox) = (named(&s, P0, "Walker"), named(&s, P1, "Ox"));
    let s = attack(&to_declare_attackers(&s), P0, &[walker], P1);
    try_declare_blocks(&to_declare_blockers(&s), P1, &[(ox, walker)]).is_ok()
}

/// Great Wall: plainswalk doesn't stop a block; another landwalk the
/// attacker has still does.
#[test]
fn great_wall_ignores_only_plainswalk() {
    use Keyword::{Plainswalk, Swampwalk};
    assert!(
        !blocked_despite(&PLAINS, &[Plainswalk], &[PLAINS]),
        "without it"
    );
    assert!(blocked_despite(&GREAT_WALL, &[Plainswalk], &[PLAINS]));
    assert!(!blocked_despite(&GREAT_WALL, &[Swampwalk], &[SWAMP]));
    assert!(blocked_despite(
        &GREAT_WALL,
        &[Plainswalk, Swampwalk],
        &[PLAINS]
    ));
    assert!(!blocked_despite(
        &GREAT_WALL,
        &[Plainswalk, Swampwalk],
        &[PLAINS, SWAMP]
    ));
}

#[test]
fn clergy_of_the_holy_nimbus_regenerates_until_an_opponent_pays() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MURDER, MURDER])
        .battlefield(P0, &[CLERGY_OF_THE_HOLY_NIMBUS])
        .mana(P1, ManaType::Black, 7)
        .build();
    let clergy = bf(&s, P0, &CLERGY_OF_THE_HOLY_NIMBUS);
    let target = vec![Target::Object(clergy)];
    let s = resolve_top(&cast(&s, P1, &MURDER, target.clone(), Payment::from_pool()));
    assert!(s.object(clergy).unwrap().tapped);
    let i = ability_index(&s, clergy, "can't be regenerated");
    let s = activate(&s, P1, clergy, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&cast(
        &resolve_top(&s),
        P1,
        &MURDER,
        target,
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &CLERGY_OF_THE_HOLY_NIMBUS)
            .is_none()
    );
}

/// The first creature gets the counter in the next end step, only if the
/// other was destroyed this way.
#[test]
fn infinite_authority_destroys_small_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &INFINITE_AUTHORITY, P0, &HILL_GIANT)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, bf(&s, P1, &GRIZZLY_BEARS), giant);
    let s = through_end_step(&s);
    // The Bears died in combat: nothing was destroyed this way.
    assert_eq!(s.power(giant), Some(3));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[WALL_OF_AIR])
        .attached(P0, &INFINITE_AUTHORITY, P1, &WALL_OF_AIR)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let wall = bf(&s, P1, &WALL_OF_AIR);
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[giant], P1)),
        P1,
        wall,
        giant,
    );
    let s = advance_until(&resolve_stack(&s), |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::EndOfCombat);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.power(wall), Some(2));
}

#[test]
fn petra_sphinx_puts_a_guessed_card_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[PETRA_SPHINX])
        .library(P1, &[SHOCK, TERROR])
        .build();
    let s = use_ability(
        &s,
        P0,
        &PETRA_SPHINX,
        "chooses a card name",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let right = name(&s, P1, "Shock");
    assert!(right.find_in_hand(P1, &SHOCK).is_some());
    let wrong = name(&s, P1, "Terror");
    assert!(wrong.find_in_graveyard(P1, &SHOCK).is_some());
}

#[test]
fn remove_enchantments_sorts_the_enchantments_by_owner() {
    let s = Scenario::new()
        .hand(P0, &[REMOVE_ENCHANTMENTS])
        .battlefield(P0, &[CASTLE, GRIZZLY_BEARS])
        .battlefield(P1, &[CRUSADE, HILL_GIANT])
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P0, &HOLY_STRENGTH, P1, &HILL_GIANT)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REMOVE_ENCHANTMENTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &CASTLE).is_some());
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert!(s.find_on_battlefield(P1, &CRUSADE).is_some());
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
}

/// Fortified Area: its controller's Walls get +1/+0 and banding.
#[test]
fn fortified_area_arms_your_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTIFIED_AREA, WALL_OF_SWORDS, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_STONE])
        .build();
    let mine = bf(&s, P0, &WALL_OF_SWORDS);
    assert_eq!(pt(&s, mine), (4, 5));
    assert!(s.has_keyword(mine, Keyword::Banding));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Banding));
    let theirs = bf(&s, P1, &WALL_OF_STONE);
    assert_eq!(pt(&s, theirs), (0, 8));
    assert!(!s.has_keyword(theirs, Keyword::Banding));
}

/// Wall of Caltrops gains banding when it blocks beside another Wall and no
/// other creature, as the trigger resolves in the declare blockers step.
#[test]
fn wall_of_caltrops_blocks_with_walls() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAW_WURM, HILL_GIANT])
        .battlefield(P1, &[WALL_OF_CALTROPS, WALL_OF_STONE, GRIZZLY_BEARS])
        .build();
    let [wurm, giant] = [&CRAW_WURM, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let [caltrops, stone, bears] =
        [&WALL_OF_CALTROPS, &WALL_OF_STONE, &GRIZZLY_BEARS].map(|c| bf(&s, P1, c));
    let s = to_declare_blockers(&attack(&s, P0, &[wurm, giant], P1));
    let gains = |blocks: &[(ObjectId, ObjectId)]| {
        let s = try_declare_blocks(&s, P1, blocks).unwrap();
        let triggers = s.stack.len();
        let s = resolve_stack(&s);
        assert_eq!(s.turn.step, Step::DeclareBlockers);
        (triggers, s.has_keyword(caltrops, Keyword::Banding))
    };
    assert_eq!(gains(&[(caltrops, wurm), (stone, wurm)]), (1, true));
    assert_eq!(gains(&[(caltrops, wurm)]), (0, false));
    assert_eq!(gains(&[(caltrops, wurm), (stone, giant)]), (0, false));
    let with_bears = [(caltrops, wurm), (stone, wurm), (bears, wurm)];
    assert_eq!(gains(&with_bears), (0, false));
    let elsewhere = [(caltrops, wurm), (stone, wurm), (bears, giant)];
    assert_eq!(gains(&elsewhere), (1, true));
}

/// Whether Equinox on P1's Plains counters P0's `spell`, aimed at `targets`
/// (looking at the spell changes nothing and asks nobody).
fn equinox_counters(s: &GameState, spell: &OracleId, targets: &[ObjectId]) -> bool {
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    let s = cast(s, P0, spell, targets, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let plains = bf(&s, P1, &PLAINS);
    let on_stack = Target::Object(s.stack[0].source_object());
    let ability = ability_index(&s, plains, "Counter target spell");
    let s = activate(&s, P1, plains, ability, vec![on_stack], Payment::default()).unwrap();
    let before = s.battlefield.clone();
    let s = resolve_top(&s);
    assert_eq!(s.battlefield, before, "only looking changes nothing");
    assert!(s.pending.is_none(), "and asks nobody");
    let countered = s.stack.is_empty();
    assert_eq!(s.find_in_graveyard(P0, spell).is_some(), countered);
    countered
}

fn equinox(p0: &[OracleId], p1: &[OracleId], spells: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, spells)
        .battlefield(P0, p0)
        .battlefield(P1, &[PLAINS])
        .battlefield(P1, p1)
        .attached(P1, &EQUINOX, P1, &PLAINS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Red, 6)
        .build()
}

/// Equinox counters a spell that would destroy a land you control, targeted
/// or not, and no other: not one that would destroy another player's land,
/// or make you sacrifice yours (its ruling).
#[test]
fn equinox_counters_what_would_destroy_your_land() {
    let s = equinox(
        &[MOUNTAIN],
        &[ISLAND, DARKSTEEL_CITADEL, GRIZZLY_BEARS],
        &[STONE_RAIN, ARMAGEDDON, WILDFIRE, WAKE_OF_DESTRUCTION],
    );
    let [island, citadel] = [&ISLAND, &DARKSTEEL_CITADEL].map(|c| bf(&s, P1, c));
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert!(equinox_counters(&s, &STONE_RAIN, &[island]));
    assert!(equinox_counters(&s, &STONE_RAIN, &[bf(&s, P1, &PLAINS)]));
    assert!(!equinox_counters(&s, &STONE_RAIN, &[mountain]));
    // Indestructible: it wouldn't be destroyed (rule 702.12b).
    assert!(!equinox_counters(&s, &STONE_RAIN, &[citadel]));
    assert!(equinox_counters(&s, &ARMAGEDDON, &[]));
    assert!(!equinox_counters(&s, &WILDFIRE, &[]));
    assert!(equinox_counters(&s, &WAKE_OF_DESTRUCTION, &[island]));
    assert!(!equinox_counters(&s, &WAKE_OF_DESTRUCTION, &[mountain]));
    let s = equinox(&[], &[GRIZZLY_BEARS], &[WRATH_OF_GOD]);
    assert!(!equinox_counters(&s, &WRATH_OF_GOD, &[]));
}

/// Its rulings: not damage that a state-based action answers by destroying
/// an animated land, nor a permanent spell whose trigger destroys one; an
/// animated land does count where the spell destroys it.
#[test]
fn equinox_ignores_destruction_the_spell_doesnt_do_itself() {
    let s = equinox(
        &[],
        &[FOREST, FOREST, TREETOP_VILLAGE],
        &[LIGHTNING_BOLT, AVALANCHE_RIDERS, WRATH_OF_GOD],
    );
    let village = bf(&s, P1, &TREETOP_VILLAGE);
    assert!(!equinox_counters(&s, &AVALANCHE_RIDERS, &[]));
    assert!(!equinox_counters(&s, &WRATH_OF_GOD, &[]));
    let s = act(&s, GameAction::pass(P0));
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let payment = Payment {
        mana_sources: forests
            .iter()
            .map(|f| ManaSource::new(*f, 0, None))
            .collect(),
        ..Payment::default()
    };
    let animate = ability_index(&s, village, "3/3");
    let s = resolve_top(&activate(&s, P1, village, animate, vec![], payment).unwrap());
    assert_eq!(pt(&s, village), (3, 3));
    assert!(!equinox_counters(&s, &LIGHTNING_BOLT, &[village]));
    assert!(equinox_counters(&s, &WRATH_OF_GOD, &[]));
}

/// Its ruling: not a spell that destroys a land only if a choice is made,
/// by anyone; but one that destroys one of yours whatever is chosen.
#[test]
fn equinox_ignores_a_spell_that_leaves_it_to_a_choice() {
    let s = equinox(
        &[],
        &[TREETOP_VILLAGE],
        &[LAVA_BLISTER, CLEANSING, BEND_OR_BREAK, MOLTEN_RAIN],
    );
    let village = bf(&s, P1, &TREETOP_VILLAGE);
    assert!(!equinox_counters(&s, &LAVA_BLISTER, &[village]));
    assert!(!equinox_counters(&s, &CLEANSING, &[]));
    assert!(!equinox_counters(&s, &BEND_OR_BREAK, &[]));
    assert!(equinox_counters(&s, &MOLTEN_RAIN, &[village]));
}

/// Its ruling: not a spell with a random chance of destroying a land; one
/// that destroys one of three lands, all yours, has no chance about it.
#[test]
fn equinox_ignores_chance_but_not_certainty() {
    let s = equinox(&[MOUNTAIN], &[ISLAND, SWAMP], &[WILD_SWING]);
    let yours = [&PLAINS, &ISLAND, &SWAMP].map(|c| bf(&s, P1, c));
    assert!(equinox_counters(&s, &WILD_SWING, &yours));
    let mountain = bf(&s, P0, &MOUNTAIN);
    for i in 0..3 {
        let mut some = yours;
        some[i] = mountain;
        assert!(!equinox_counters(&s, &WILD_SWING, &some));
    }
}
