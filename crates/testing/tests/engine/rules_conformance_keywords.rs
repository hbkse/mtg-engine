//! Rules-conformance suite for the evergreen and common keyword abilities
//! (rule 702), written from the Comprehensive Rules text with test cards
//! built here: what each keyword does in each zone it works from, the
//! interactions the rules spell out (first strike and double strike steps,
//! trample with no blockers left, landwalk and protection against blockers,
//! indestructible against destruction and toughness), and that multiple
//! instances of a keyword are redundant or each trigger, as the rules say.
//! Behaviour already tested elsewhere (`rules_keywords`,
//! `rules_combat_keywords`, `rules_conformance_targets`' hexproof, shroud,
//! protection and ward targeting, `rules_conformance_damage`'s 120.3) isn't
//! repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

// ----- Ad-hoc cards -----------------------------------------------------------

fn id(name: &str) -> OracleId {
    OracleId::new(format!(
        "test-keywords-{}",
        name.to_lowercase().replace(' ', "-")
    ))
}

/// A creature costing `cost` (its colors), with keywords.
fn creature_costing(
    name: &str,
    cost: &str,
    power: i32,
    toughness: i32,
    keywords: &[Keyword],
) -> CardDefinition {
    CardDefinition::creature(id(name), name, cost, &["Beast"], power, toughness)
        .with_keywords(keywords)
}

/// A colorless creature costing {0}, with keywords.
fn creature(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    creature_costing(name, "{0}", power, toughness, keywords)
}

/// An instant costing `cost`: `targets`, `effect`.
fn instant_costing(
    name: &str,
    cost: &str,
    targets: Vec<TargetSpec>,
    effect: Effect,
) -> CardDefinition {
    CardDefinition::instant(id(name), name, cost).spell(targets, effect)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    instant_costing(name, "{0}", targets, effect)
}

/// "[Name] deals N damage to any target", a free instant with keywords.
fn burn(name: &str, n: i32, keywords: &[Keyword]) -> CardDefinition {
    instant(name, vec![TargetSpec::any_target()], Effect::damage(n, 0)).with_keywords(keywords)
}

/// "Target creature gains `keyword` until end of turn."
fn grant(name: &str, keyword: Keyword) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), keyword),
    )
}

/// "Destroy target creature."
fn murder() -> CardDefinition {
    instant(
        "Murder",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Target creature gets -N/-N until end of turn."
fn shrink(n: i32) -> CardDefinition {
    instant(
        "Shrink",
        vec![TargetSpec::creature()],
        Effect::pump(0, -n, -n),
    )
}

/// "Any color" for protection and hexproof: a filter matching any object
/// of one of `colors`.
fn of_colors(colors: &[Color]) -> ObjectFilter {
    colors
        .iter()
        .fold(ObjectFilter::in_zone(FilterZone::Any), |f, c| f.color(*c))
}

// ----- Flow helpers -------------------------------------------------------------

/// Passes until the stack is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player` casts the card named `name` from hand, paying from the pool.
fn try_cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    cast_from(s, player, card, targets, Payment::from_pool())
}

/// `player` casts the card named `name` from hand and it resolves.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    settle(&try_cast_named(s, player, name, targets).unwrap_or_else(|e| panic!("{e}")))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

/// From the declare attackers step: P0 attacks P1 with `attackers`, then
/// P1 tries to declare `blocks` (blocker, attacker).
fn try_blocks(
    s: &GameState,
    attackers: &[ObjectId],
    blocks: &[(ObjectId, ObjectId)],
) -> Result<GameState, InvalidAction> {
    let s = attack(s, P0, attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = blocks
        .iter()
        .map(|&(blocker, attacker)| BlockDeclaration { blocker, attacker })
        .collect();
    apply(
        &s,
        GameAction::declare_blockers(P1, blocks).build(),
        &ApplyFlags::NONE,
    )
}

/// Whether P1's creature named `blocker` may block P0's `attacker` in the
/// position `s` (in the declare attackers step).
fn can_block(s: &GameState, attacker: &str, blocker: &str) -> bool {
    let a = named(s, P0, attacker);
    let b = named(s, P1, blocker);
    match try_blocks(s, &[a], &[(b, a)]) {
        Ok(_) => true,
        Err(InvalidAction::IllegalBlocker { .. }) => false,
        Err(e) => panic!("refused for another reason: {e}"),
    }
}

/// The blocks declared, then play passes to the end of combat.
fn fight(s: &GameState, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) -> GameState {
    let s = try_blocks(s, attackers, blocks).unwrap_or_else(|e| panic!("{e}"));
    advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
}

/// The blocks declared, then play passes to P0's priority in the
/// first-strike combat damage step (after its damage).
fn to_first_strike_damage(
    s: &GameState,
    attackers: &[ObjectId],
    blocks: &[(ObjectId, ObjectId)],
) -> GameState {
    let s = try_blocks(s, attackers, blocks).unwrap_or_else(|e| panic!("{e}"));
    advance_until(&s, |s| {
        s.turn.step == Step::FirstStrikeCombatDamage && s.priority == Some(P0)
    })
}

fn assert_illegal_target(result: Result<GameState, InvalidAction>) {
    match result {
        Err(InvalidAction::IllegalTarget { .. }) => {}
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(_) => panic!("allowed"),
    }
}

fn on_battlefield(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

// ----- 702.2 Deathtouch --------------------------------------------------------

/// Rules 702.2 / 702.2a-b / 702.2d: deathtouch is a static ability that
/// works from any zone: an instant with deathtouch dealing 1 damage from the
/// stack to a 5/5 destroys it as a state-based action (704.5h).
#[test]
fn rule_702_2d_deathtouch_works_from_the_stack() {
    let s = Scenario::new()
        .permanent(P1, creature("Giant", 5, 5, &[]))
        .card_in_hand(P0, burn("Venom Dart", 1, &[Keyword::Deathtouch]))
        .build();
    let giant = named(&s, P1, "Giant");
    let s = cast_named(&s, P0, "Venom Dart", vec![Target::Object(giant)]);
    assert!(!on_battlefield(&s, giant));
}

/// Rule 702.2f: multiple instances of deathtouch are redundant: a 1/1 with
/// two instances destroys its blocker, once, and its trample assignment
/// needs only 1 damage per blocker, not less (702.19c).
#[test]
fn rule_702_2f_two_instances_of_deathtouch_are_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature(
                "Asp",
                3,
                1,
                &[Keyword::Deathtouch, Keyword::Deathtouch, Keyword::Trample],
            ),
        )
        .permanent(P1, creature("Ox", 4, 4, &[]))
        .build();
    let asp = named(&s, P0, "Asp");
    let ox = named(&s, P1, "Ox");
    let s = try_blocks(&s, &[asp], &[(ox, asp)]).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let Some(Decision::AssignCombatDamage { blockers, .. }) = &s.pending else {
        unreachable!()
    };
    assert_eq!(blockers, &vec![(ox, 1)], "1 damage is lethal");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(!on_battlefield(&s, ox));
    assert_eq!(s.player(P1).life, 18, "the rest tramples over");
}

// ----- 702.3 Defender ----------------------------------------------------------

/// Rules 702.3 / 702.3a-c: a creature with defender (one instance or two)
/// can't attack, but can block.
#[test]
fn rule_702_3b_defender_cant_attack_but_can_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Wall", 0, 4, &[Keyword::Defender]))
        .permanent(
            P0,
            creature("Gate", 0, 4, &[Keyword::Defender, Keyword::Defender]),
        )
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .permanent(P1, creature("Moat", 0, 5, &[Keyword::Defender]))
        .build();
    for wall in ["Wall", "Gate"] {
        let wall = named(&s, P0, wall);
        let err = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: wall,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert!(
            matches!(err, Err(InvalidAction::IllegalAttacker { .. })),
            "defender can't attack"
        );
    }
    assert!(can_block(&s, "Bear", "Moat"), "defender can block");
}

// ----- 702.4 Double strike and 702.7 first strike -----------------------------

/// Rules 702.4 / 702.4a-b / 510.4: a double striker blocked by a 2/2 kills
/// it in the first-strike combat damage step, so the blocker deals no
/// damage; unblocked, it deals its damage in both steps.
#[test]
fn rule_702_4b_double_strike_deals_damage_in_both_steps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Duelist", 2, 2, &[Keyword::DoubleStrike]))
        .permanent(P0, creature("Fencer", 2, 2, &[Keyword::DoubleStrike]))
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .build();
    let duelist = named(&s, P0, "Duelist");
    let fencer = named(&s, P0, "Fencer");
    let bear = named(&s, P1, "Bear");
    let s = to_first_strike_damage(&s, &[duelist, fencer], &[(bear, duelist)]);
    assert!(!on_battlefield(&s, bear), "dies to first-strike damage");
    assert_eq!(s.player(P1).life, 18);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(duelist).unwrap().damage, 0, "never hit back");
    assert_eq!(s.player(P1).life, 16, "the unblocked one hit twice");
}

/// Rules 702.4d / 702.4e: double strike given to a first striker after the
/// first-strike damage step makes it deal damage again in the second; and
/// a second instance of double strike adds nothing (no third hit).
#[test]
fn rule_702_4d_double_strike_given_to_a_first_striker_after_its_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Lancer", 2, 2, &[Keyword::FirstStrike]))
        .permanent(
            P0,
            creature(
                "Twinblade",
                1,
                1,
                &[Keyword::DoubleStrike, Keyword::DoubleStrike],
            ),
        )
        .card_in_hand(P0, grant("Second Wind", Keyword::DoubleStrike))
        .build();
    let lancer = named(&s, P0, "Lancer");
    let twin = named(&s, P0, "Twinblade");
    let s = to_first_strike_damage(&s, &[lancer, twin], &[]);
    assert_eq!(s.player(P1).life, 17);
    let s = cast_named(&s, P0, "Second Wind", vec![Target::Object(lancer)]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14, "2 more from the lancer, 1 from twin");
}

/// Rules 702.7 / 702.7a-b / 702.7d: a first striker (with one instance or
/// two) blocked by a 2/2 deals its damage first and takes none.
#[test]
fn rule_702_7b_first_strike_damage_comes_first() {
    for keywords in [
        &[Keyword::FirstStrike][..],
        &[Keyword::FirstStrike, Keyword::FirstStrike],
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Knight", 2, 2, keywords))
            .permanent(P1, creature("Bear", 2, 2, &[]))
            .build();
        let knight = named(&s, P0, "Knight");
        let bear = named(&s, P1, "Bear");
        let s = fight(&s, &[knight], &[(bear, knight)]);
        assert!(!on_battlefield(&s, bear));
        assert_eq!(s.object(knight).unwrap().damage, 0);
    }
}

/// Rule 702.7c: first strike given to a creature without it after the
/// first-strike combat damage step doesn't stop it dealing damage in the
/// regular combat damage step.
#[test]
fn rule_702_7c_first_strike_given_late_still_deals_regular_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Knight", 2, 2, &[Keyword::FirstStrike]))
        .permanent(P0, creature("Brute", 3, 3, &[]))
        .card_in_hand(P0, grant("Quick Reflexes", Keyword::FirstStrike))
        .build();
    let knight = named(&s, P0, "Knight");
    let brute = named(&s, P0, "Brute");
    let s = to_first_strike_damage(&s, &[knight, brute], &[]);
    assert_eq!(s.player(P1).life, 18);
    let s = cast_named(&s, P0, "Quick Reflexes", vec![Target::Object(brute)]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15, "the brute still deals its damage");
}

// ----- 702.5 Enchant ------------------------------------------------------------

/// Rules 702.5 / 702.5a-b / 303.4a: "Enchant creature" restricts what the
/// Aura spell can target: a land can't be its target, a creature can, and
/// the Aura resolves attached to it.
#[test]
fn rule_702_5a_enchant_restricts_the_auras_target() {
    let aura = CardDefinition::aura(id("Halo"), "Halo", "{0}", ObjectFilter::creature());
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .card_in_hand(P0, aura)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = named(&s, P0, "Bear");
    assert_illegal_target(try_cast_named(&s, P0, "Halo", vec![Target::Object(forest)]));
    let s = cast_named(&s, P0, "Halo", vec![Target::Object(bear)]);
    let halo = named(&s, P0, "Halo");
    assert_eq!(s.object(halo).unwrap().attached_to, Some(bear));
}

// ----- 702.6 Equip ----------------------------------------------------------------

/// Rules 702.6 / 702.6a-b / 301.5: equip targets a creature its controller controls,
/// not an opponent's; it attaches the Equipment to it.
#[test]
fn rule_702_6_equip_targets_only_your_creature() {
    let sword = CardDefinition::equipment(id("Blade"), "Blade", "{0}", "{0}");
    let s = Scenario::new()
        .permanent(P0, sword)
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .build();
    let blade = named(&s, P0, "Blade");
    let bear = named(&s, P0, "Bear");
    let ox = named(&s, P1, "Ox");
    assert_illegal_target(activate(
        &s,
        P0,
        blade,
        0,
        vec![Target::Object(ox)],
        Payment::default(),
    ));
    let s = settle(
        &activate(
            &s,
            P0,
            blade,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bear));
}

// ----- 702.8 Flash ----------------------------------------------------------------

/// Rules 702.8 / 702.8a-b: a creature with flash (one instance or two) can be cast
/// any time its controller could cast an instant, in the upkeep; one
/// without it can't.
#[test]
fn rule_702_8b_flash_any_time_you_could_cast_an_instant() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .card_in_hand(P0, creature("Ambusher", 2, 2, &[Keyword::Flash]))
        .card_in_hand(
            P0,
            creature("Lurker", 2, 2, &[Keyword::Flash, Keyword::Flash]),
        )
        .card_in_hand(P0, creature("Plodder", 2, 2, &[]))
        .build();
    let s = cast_named(&s, P0, "Ambusher", vec![]);
    let s = cast_named(&s, P0, "Lurker", vec![]);
    assert!(s.find_on_battlefield_named(P0, "Lurker").is_some());
    assert!(matches!(
        try_cast_named(&s, P0, "Plodder", vec![]),
        Err(InvalidAction::SorceryTiming)
    ));
}

// ----- 702.9 Flying and 702.17 reach -----------------------------------------

/// Rules 702.9 / 702.9a-c / 702.17 / 702.17a-c: a creature with flying
/// (one instance or two) can't be blocked except by creatures with flying
/// and/or reach (one instance or two); a flier can block a creature
/// without flying.
#[test]
fn rule_702_9b_flying_and_reach_against_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Hawk", 1, 1, &[Keyword::Flying]))
        .permanent(
            P0,
            creature("Roc", 1, 1, &[Keyword::Flying, Keyword::Flying]),
        )
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Spider", 1, 3, &[Keyword::Reach]))
        .permanent(
            P1,
            creature("Archer", 1, 3, &[Keyword::Reach, Keyword::Reach]),
        )
        .permanent(P1, creature("Bat", 1, 1, &[Keyword::Flying]))
        .build();
    for flier in ["Hawk", "Roc"] {
        assert!(!can_block(&s, flier, "Ox"), "{flier}: no flying or reach");
        assert!(can_block(&s, flier, "Spider"), "{flier}: reach");
        assert!(can_block(&s, flier, "Archer"), "{flier}: reach twice");
        assert!(can_block(&s, flier, "Bat"), "{flier}: flying");
    }
    assert!(
        can_block(&s, "Bear", "Bat"),
        "a flier blocks a ground creature"
    );
}

// ----- 702.10 Haste --------------------------------------------------------------

/// Rules 702.10 / 702.10a-d / 302.6: a creature with haste (one instance or
/// two) that came under its controller's control this turn can attack and
/// use its {T} abilities; one without haste can't.
#[test]
fn rule_702_10b_10c_haste_ignores_summoning_sickness() {
    let tapper = |name: &str, keywords: &[Keyword]| {
        creature(name, 1, 1, keywords).with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, tapper("Racer", &[Keyword::Haste]))
        .card_in_hand(P0, tapper("Sprinter", &[Keyword::Haste, Keyword::Haste]))
        .card_in_hand(P0, tapper("Sleeper", &[]))
        .build();
    let s = cast_named(&s, P0, "Racer", vec![]);
    let s = cast_named(&s, P0, "Sprinter", vec![]);
    let s = cast_named(&s, P0, "Sleeper", vec![]);
    let racer = named(&s, P0, "Racer");
    let sprinter = named(&s, P0, "Sprinter");
    let sleeper = named(&s, P0, "Sleeper");
    let tap = |s: &GameState, who: ObjectId| {
        let index = ability_index(s, who, "{T}");
        activate(s, P0, who, index, vec![], Payment::default())
    };
    assert!(matches!(
        tap(&s, sleeper),
        Err(InvalidAction::SummoningSick { .. })
    ));
    let s2 = settle(&tap(&s, racer).unwrap());
    assert_eq!(s2.player(P0).life, 21, "{{T}} ability with haste");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declare = |who: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: who,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        matches!(declare(sleeper), Err(InvalidAction::IllegalAttacker { .. })),
        "summoning sick"
    );
    assert!(declare(racer).is_ok());
    assert!(declare(sprinter).is_ok());
}

// ----- 702.11 Hexproof -----------------------------------------------------------

/// Rules 702.11 / 702.11a-b / 702.11h: a permanent with two instances of
/// hexproof can't be the target of an opponent's spell, and can be the
/// target of its controller's.
#[test]
fn rule_702_11h_two_instances_of_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            creature("Wisp", 1, 1, &[Keyword::Hexproof, Keyword::Hexproof]),
        )
        .card_in_hand(P1, burn("Zap", 1, &[]))
        .build();
    let wisp = named(&s, P0, "Wisp");
    assert_illegal_target(try_cast_named(&s, P1, "Zap", vec![Target::Object(wisp)]));
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Wisp", 1, 1, &[Keyword::Hexproof, Keyword::Hexproof]),
        )
        .card_in_hand(P0, burn("Zap", 1, &[]))
        .build();
    let wisp = named(&s, P0, "Wisp");
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(wisp)]);
    assert!(!on_battlefield(&s, wisp), "its controller may target it");
}

/// Rule 702.11g: "hexproof from each color" is hexproof from white, from
/// blue, from black, from red and from green: an opponent's red or green
/// spell can't target it; a colorless one can.
#[test]
fn rule_702_11g_hexproof_from_each_color() {
    let all = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            creature("Prism", 2, 2, &[]).with_ability(Ability::HexproofFrom(of_colors(&all))),
        )
        .card_in_hand(
            P1,
            instant_costing(
                "Red Zap",
                "{R}",
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            ),
        )
        .card_in_hand(
            P1,
            instant_costing(
                "Green Zap",
                "{G}",
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            ),
        )
        .card_in_hand(P1, burn("Gray Zap", 1, &[]))
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let prism = named(&s, P0, "Prism");
    assert_illegal_target(try_cast_named(
        &s,
        P1,
        "Red Zap",
        vec![Target::Object(prism)],
    ));
    assert_illegal_target(try_cast_named(
        &s,
        P1,
        "Green Zap",
        vec![Target::Object(prism)],
    ));
    let s = cast_named(&s, P1, "Gray Zap", vec![Target::Object(prism)]);
    assert_eq!(s.object(prism).unwrap().damage, 1);
}

// ----- 702.12 Indestructible -----------------------------------------------------

/// Rules 702.12 / 702.12a-c / 704.5f-g: a permanent with indestructible
/// (one instance or two) isn't destroyed by a destroy effect or by lethal
/// damage, but dies with 0 toughness, which isn't destruction.
#[test]
fn rule_702_12b_indestructible_against_destroy_damage_and_toughness() {
    for keywords in [
        &[Keyword::Indestructible][..],
        &[Keyword::Indestructible, Keyword::Indestructible],
    ] {
        let s = Scenario::new()
            .permanent(P1, creature("Idol", 2, 2, keywords))
            .card_in_hand(P0, murder())
            .card_in_hand(P0, burn("Blast", 5, &[]))
            .card_in_hand(P0, shrink(2))
            .build();
        let idol = named(&s, P1, "Idol");
        let s = cast_named(&s, P0, "Murder", vec![Target::Object(idol)]);
        assert!(on_battlefield(&s, idol), "not destroyed");
        let s = cast_named(&s, P0, "Blast", vec![Target::Object(idol)]);
        assert!(on_battlefield(&s, idol), "lethal damage doesn't destroy it");
        assert_eq!(s.object(idol).unwrap().damage, 5);
        let s = cast_named(&s, P0, "Shrink", vec![Target::Object(idol)]);
        assert!(!on_battlefield(&s, idol), "0 toughness");
    }
}

/// Rules 702.12b / 701.8 / 704.3: permanents destroyed at the same time, by
/// an effect or as a state-based action, are judged as they were just before
/// any of them left: one that another of them makes indestructible stays, as
/// does one that is while it has the other (Angelic Overseer's ruling, with a
/// Human), and one that would be only once the others are gone goes with them.
#[test]
fn rule_702_12b_permanents_destroyed_together_are_judged_together() {
    let count = |what: ObjectFilter| Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(what.you_control()),
            what: Aggregate::Count,
        },
        n: 1,
    };
    let while_it = |condition: Condition| {
        Ability::as_long_as(
            condition,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        )
    };
    let wall = creature("Wall", 0, 3, &[]).with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().other(),
        Keyword::Indestructible,
    ));
    let ward = creature("Ward", 5, 3, &[])
        .with_ability(while_it(count(ObjectFilter::creature().named("Friend"))));
    let loner = creature("Loner", 5, 3, &[]).with_ability(while_it(Condition::Not(Box::new(
        count(ObjectFilter::creature().other()),
    ))));
    let friend = || creature("Friend", 2, 2, &[]);
    let destroy = || Effect::Destroy(Objects::Matching(ObjectFilter::creature()));
    let burn = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(ObjectFilter::creature()),
        amount: Amount::Fixed(5),
    };
    // What there is with Friend, what happens to both, and who's left.
    for (other, all, left) in [
        (&wall, destroy(), Some("Friend")),
        (&ward, destroy(), Some("Ward")),
        (&loner, destroy(), None),
        (&loner, burn(), None),
    ] {
        for friend_first in [true, false] {
            let mut two = [friend(), other.clone()];
            if !friend_first {
                two.reverse();
            }
            let [first, second] = two;
            let s = Scenario::new()
                .permanent(P0, first)
                .permanent(P0, second)
                .card_in_hand(P0, instant("All", vec![], all.clone()))
                .build();
            let s = cast_named(&s, P0, "All", vec![]);
            let there: Vec<&str> = s.permanents().map(|o| &*o.card.name).collect();
            let case = format!("{} with {all:?}, Friend first: {friend_first}", other.name);
            assert_eq!(there, left.into_iter().collect::<Vec<_>>(), "{case}");
        }
    }
}

// ----- 702.13 Intimidate, 702.36 fear --------------------------------------------

/// Rules 702.13 / 702.13a-c: a creature with two instances of intimidate
/// can be blocked only by artifact creatures and creatures sharing a color
/// with it.
#[test]
fn rule_702_13c_two_instances_of_intimidate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature_costing(
                "Thug",
                "{R}",
                2,
                2,
                &[Keyword::Intimidate, Keyword::Intimidate],
            ),
        )
        .permanent(P1, creature_costing("Elf", "{G}", 1, 1, &[]))
        .permanent(P1, creature_costing("Goblin", "{R}", 1, 1, &[]))
        .battlefield(P1, &[BURNISHED_HART])
        .build();
    assert!(!can_block(&s, "Thug", "Elf"));
    assert!(can_block(&s, "Thug", "Goblin"));
    assert!(can_block(&s, "Thug", "Burnished Hart"));
}

/// Rules 702.36 / 702.36a-c: a creature with two instances of fear can be
/// blocked only by artifact creatures and black creatures.
#[test]
fn rule_702_36c_two_instances_of_fear() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature_costing("Shade", "{B}", 2, 2, &[Keyword::Fear, Keyword::Fear]),
        )
        .permanent(P1, creature_costing("Elf", "{G}", 1, 1, &[]))
        .permanent(P1, creature_costing("Ghoul", "{B}", 1, 1, &[]))
        .battlefield(P1, &[BURNISHED_HART])
        .build();
    assert!(!can_block(&s, "Shade", "Elf"));
    assert!(can_block(&s, "Shade", "Ghoul"));
    assert!(can_block(&s, "Shade", "Burnished Hart"));
}

// ----- 702.14 Landwalk -------------------------------------------------------------

/// Rules 702.14 / 702.14a-c / 702.14e: swampwalk (one instance or two)
/// makes a creature unblockable while the defending player controls a
/// Swamp, a nonbasic land with that subtype included, and not while only
/// the attacking player does.
#[test]
fn rule_702_14c_landwalk_against_a_nonbasic_swamp() {
    let bayou = CardDefinition::land(id("Bayou"), "Bayou").with_subtypes(&["Swamp", "Forest"]);
    let base = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Walker", 2, 2, &[Keyword::Swampwalk]))
            .permanent(
                P0,
                creature("Strider", 2, 2, &[Keyword::Swampwalk, Keyword::Swampwalk]),
            )
            .permanent(P1, creature("Ox", 3, 3, &[]))
    };
    let s = base().permanent(P0, bayou.clone()).build();
    assert!(can_block(&s, "Walker", "Ox"), "the attacker's Swamp");
    let s = base().permanent(P1, bayou).build();
    assert!(!can_block(&s, "Walker", "Ox"), "a nonbasic Swamp");
    assert!(!can_block(&s, "Strider", "Ox"));
}

/// Rule 702.14d: landwalk abilities don't cancel one another: a blocker
/// with swampwalk still can't block a swampwalker while its controller
/// controls a Swamp, whatever the attacking player controls.
#[test]
fn rule_702_14d_landwalk_doesnt_cancel_landwalk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Walker", 2, 2, &[Keyword::Swampwalk]))
        .battlefield(P0, &[SWAMP])
        .permanent(P1, creature("Bog Ox", 3, 3, &[Keyword::Swampwalk]))
        .battlefield(P1, &[SWAMP])
        .build();
    assert!(!can_block(&s, "Walker", "Bog Ox"));
}

/// A creature with "can block creatures with [evasion] as though they
/// didn't have [it]" (rule 509.1b).
fn ignoring(name: &str, evasion: Evasion, keywords: &[Keyword]) -> CardDefinition {
    creature(name, 3, 3, keywords).with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAsThoughAttackersLacked(evasion),
    }))
}

/// Rules 702.14a / 702.14c: nonbasic landwalk is keyed by a land without
/// the basic supertype: a nonbasic land with a basic land type counts, a
/// basic land doesn't, and the attacking player's nonbasic land doesn't.
#[test]
fn rule_702_14c_nonbasic_landwalk() {
    let bayou = CardDefinition::land(id("Bayou"), "Bayou").with_subtypes(&["Swamp", "Forest"]);
    let walker = || {
        creature("Walker", 2, 2, &[]).with_ability(Ability::landwalk(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        ))
    };
    let base = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, walker())
            .permanent(P1, creature("Ox", 3, 3, &[]))
            .battlefield(P1, &[SWAMP])
    };
    let s = base().build();
    assert!(can_block(&s, "Walker", "Ox"), "only a basic land");
    let s = base().permanent(P0, bayou.clone()).build();
    assert!(
        can_block(&s, "Walker", "Ox"),
        "the attacker's nonbasic land"
    );
    let s = base().permanent(P1, bayou).build();
    assert!(!can_block(&s, "Walker", "Ox"), "a nonbasic Swamp");
    assert!(
        s.characteristics(named(&s, P0, "Walker"))
            .unwrap()
            .abilities
            .iter()
            .any(|a| KeywordAbility::Landwalk.is(a))
    );
    let walk = Ability::landwalk(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic),
    );
    assert_eq!(
        queries::describe::describe_ability(&walk),
        "nonbasic landwalk"
    );
}

/// Rules 702.14a / 702.14c: snow landwalk is keyed by a land with the snow
/// supertype.
#[test]
fn rule_702_14c_snow_landwalk() {
    let snow_swamp = CardDefinition::land(id("Snow Swamp"), "Snow Swamp")
        .with_supertype(Supertype::Basic)
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Swamp"]);
    let base = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(
                P0,
                creature("Musher", 2, 3, &[]).with_ability(Ability::landwalk(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Snow),
                )),
            )
            .permanent(P1, creature("Ox", 3, 3, &[]))
            .battlefield(P1, &[SWAMP])
    };
    let s = base().build();
    assert!(can_block(&s, "Musher", "Ox"));
    let s = base().permanent(P1, snow_swamp).build();
    assert!(!can_block(&s, "Musher", "Ox"));
}

/// Rule 509.1b: a creature that "can block creatures with landwalk
/// abilities as though they didn't have those abilities" blocks a basic
/// landwalker and a nonbasic landwalker alike; others still can't.
#[test]
fn rule_509_1b_block_as_though_attackers_had_no_landwalk() {
    let bayou = CardDefinition::land(id("Bayou"), "Bayou").with_subtypes(&["Swamp", "Forest"]);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Walker", 2, 2, &[Keyword::Swampwalk]))
        .permanent(
            P0,
            creature("Strider", 2, 2, &[]).with_ability(Ability::landwalk(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )),
        )
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, ignoring("Savvy Ox", Evasion::Landwalk, &[]))
        .permanent(P1, bayou)
        .build();
    assert!(!can_block(&s, "Walker", "Ox"));
    assert!(!can_block(&s, "Strider", "Ox"));
    assert!(can_block(&s, "Walker", "Savvy Ox"));
    assert!(can_block(&s, "Strider", "Savvy Ox"));
}

// ----- 702.28 Shadow -------------------------------------------------------------

/// Rules 702.28 / 702.28a-c / 509.1b: a creature with shadow (one instance
/// or two) can be blocked only by creatures with shadow, and a creature
/// with shadow can block only creatures with shadow; "as though they
/// didn't have shadow" lifts the first half only for that blocker.
#[test]
fn rule_702_28b_shadow_blocks_and_is_blocked_only_by_shadow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Shade", 2, 2, &[Keyword::Shadow]))
        .permanent(
            P0,
            creature("Double Shade", 2, 2, &[Keyword::Shadow, Keyword::Shadow]),
        )
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .permanent(
            P0,
            creature("Flying Shade", 2, 2, &[Keyword::Shadow, Keyword::Flying]),
        )
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Ghost", 1, 1, &[Keyword::Shadow]))
        .permanent(P1, ignoring("Web Ox", Evasion::Shadow, &[]))
        .permanent(
            P1,
            ignoring("Web Ghost", Evasion::Shadow, &[Keyword::Shadow]),
        )
        .build();
    assert!(!can_block(&s, "Shade", "Ox"));
    assert!(!can_block(&s, "Double Shade", "Ox"));
    assert!(can_block(&s, "Shade", "Ghost"));
    assert!(can_block(&s, "Double Shade", "Ghost"));
    assert!(!can_block(&s, "Bear", "Ghost"));
    assert!(can_block(&s, "Bear", "Ox"));
    // Shadow and flying are independent.
    assert!(!can_block(&s, "Flying Shade", "Ghost"));
    assert!(can_block(&s, "Shade", "Web Ox"));
    assert!(!can_block(&s, "Flying Shade", "Web Ox"));
    assert!(can_block(&s, "Shade", "Web Ghost"));
    assert!(
        !can_block(&s, "Bear", "Web Ghost"),
        "its own shadow still applies"
    );
}

// ----- 702.31 Horsemanship -------------------------------------------------------

/// Rules 702.31 / 702.31a-c / 509.1b: a creature with horsemanship (one
/// instance or two) can be blocked only by creatures with horsemanship, and
/// a creature with horsemanship can block a creature with or without it.
/// Flying and reach have nothing to do with it.
#[test]
fn rule_702_31b_horsemanship_is_blocked_only_by_horsemanship() {
    let horse = Keyword::Horsemanship;
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Rider", 2, 2, &[horse]))
        .permanent(P0, creature("Double Rider", 2, 2, &[horse, horse]))
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .permanent(
            P0,
            creature("Flying Rider", 2, 2, &[horse, Keyword::Flying]),
        )
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Bird", 1, 1, &[Keyword::Flying]))
        .permanent(P1, creature("Spider", 1, 3, &[Keyword::Reach]))
        .permanent(P1, creature("Lancer", 1, 1, &[horse]))
        .permanent(P1, creature("Archer", 1, 1, &[horse, Keyword::Reach]))
        .build();
    for attacker in ["Rider", "Double Rider"] {
        for blocker in ["Ox", "Bird", "Spider"] {
            assert!(!can_block(&s, attacker, blocker), "{attacker}, {blocker}");
        }
        assert!(can_block(&s, attacker, "Lancer"));
    }
    assert!(can_block(&s, "Bear", "Lancer"));
    // Horsemanship and flying are independent.
    assert!(!can_block(&s, "Flying Rider", "Lancer"));
    assert!(!can_block(&s, "Flying Rider", "Bird"));
    assert!(can_block(&s, "Flying Rider", "Archer"));
}

// ----- 702.25 Flanking ------------------------------------------------------------

/// A creature with `n` instances of flanking.
fn flanker(name: &str, n: usize, power: i32, toughness: i32) -> CardDefinition {
    (0..n).fold(creature(name, power, toughness, &[]), |c, _| {
        c.with_ability(Ability::flanking())
    })
}

/// Rules 702.25 / 702.25a: a creature without flanking blocking a
/// flanker gets -1/-1 until end of turn, before combat damage; a blocker
/// with flanking doesn't.
#[test]
fn rule_702_25a_flanking_shrinks_a_blocker_without_flanking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, flanker("Knight", 1, 2, 2))
        .permanent(P1, creature("Ox", 2, 2, &[]))
        .build();
    let knight = named(&s, P0, "Knight");
    let ox = named(&s, P1, "Ox");
    let s = fight(&s, &[knight], &[(ox, knight)]);
    assert!(!on_battlefield(&s, ox), "a 1/1 dealt 2 damage");
    assert!(on_battlefield(&s, knight), "dealt 1 damage");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, flanker("Knight", 1, 2, 2))
        .permanent(P1, flanker("Rider", 1, 2, 2))
        .build();
    let knight = named(&s, P0, "Knight");
    let rider = named(&s, P1, "Rider");
    let s = try_blocks(&s, &[knight], &[(rider, knight)]).unwrap();
    assert!(s.stack.is_empty(), "a blocker with flanking");
    assert_eq!(s.power(rider), Some(2));
}

/// Rule 702.25b: each instance of flanking triggers separately, once for
/// each blocker without flanking.
#[test]
fn rule_702_25b_flanking_instances_trigger_separately() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, flanker("Knight", 2, 2, 2))
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Elk", 3, 3, &[]))
        .build();
    let knight = named(&s, P0, "Knight");
    let ox = named(&s, P1, "Ox");
    let elk = named(&s, P1, "Elk");
    let s = try_blocks(&s, &[knight], &[(ox, knight), (elk, knight)]).unwrap();
    assert_eq!(s.stack.len(), 4, "two instances, two blockers");
    let s = settle(&s);
    assert_eq!(s.power(ox), Some(1));
    assert_eq!(s.toughness(elk), Some(1));
}

// ----- 702.68 Frenzy --------------------------------------------------------------

/// Rules 702.68 / 702.68a-b: frenzy N gives an unblocked attacker +N/+0,
/// each instance separately; a blocked one gets nothing.
#[test]
fn rule_702_68_frenzy() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Frenzied", 1, 1, &[])
                .with_ability(Ability::frenzy(2))
                .with_ability(Ability::frenzy(1)),
        )
        .permanent(
            P0,
            creature("Blocked", 1, 1, &[]).with_ability(Ability::frenzy(2)),
        )
        .permanent(P1, creature("Wall", 0, 5, &[]))
        .build();
    let frenzied = named(&s, P0, "Frenzied");
    let blocked = named(&s, P0, "Blocked");
    let wall = named(&s, P1, "Wall");
    let s = try_blocks(&s, &[frenzied, blocked], &[(wall, blocked)]).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.power(frenzied), Some(4));
    assert_eq!(s.toughness(frenzied), Some(1));
    assert_eq!(s.power(blocked), Some(1));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
}

// ----- 702.70 Poisonous -----------------------------------------------------------

/// Rules 702.70 / 702.70a-b: combat damage to a player from a creature
/// with poisonous N gives that player N poison counters for each
/// instance; poisonous isn't toxic, so damage still costs life.
#[test]
fn rule_702_70_poisonous() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Snake", 1, 1, &[])
                .with_ability(Ability::poisonous(3))
                .with_ability(Ability::poisonous(1)),
        )
        .build();
    let snake = named(&s, P0, "Snake");
    let s = fight(&s, &[snake], &[]);
    let s = settle(&s);
    assert_eq!(s.player(P1).poison(), 4);
    assert_eq!(s.player(P1).life, 19);
}

// ----- 702.64 Absorb --------------------------------------------------------------

/// Rules 702.64 / 702.64a-c: absorb N prevents N of the damage from each
/// source at each time, and each instance applies separately.
#[test]
fn rule_702_64_absorb() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Sliver", 3, 3, &[]).with_ability(Ability::absorb(1)),
        )
        .permanent(
            P0,
            creature("Double Sliver", 3, 3, &[])
                .with_ability(Ability::absorb(1))
                .with_ability(Ability::absorb(1)),
        )
        .permanent(P1, creature("Ox", 2, 2, &[]))
        .permanent(P1, creature("Elk", 2, 2, &[]))
        .permanent(P1, creature("Yak", 3, 3, &[]))
        .build();
    let sliver = named(&s, P0, "Sliver");
    let double = named(&s, P0, "Double Sliver");
    let ox = named(&s, P1, "Ox");
    let elk = named(&s, P1, "Elk");
    let yak = named(&s, P1, "Yak");
    let s = fight(
        &s,
        &[sliver, double],
        &[(ox, sliver), (elk, sliver), (yak, double)],
    );
    // Two sources of 2 each, 1 prevented from each: 2 damage, it survives.
    assert_eq!(s.object(sliver).unwrap().damage, 2);
    assert_eq!(s.object(double).unwrap().damage, 1, "3 less 1 and 1");
    assert!(
        s.characteristics(sliver)
            .unwrap()
            .abilities
            .iter()
            .any(|a| KeywordAbility::Absorb.is(a))
    );
}

// ----- 702.15 Lifelink -----------------------------------------------------------

/// Rules 702.15 / 702.15a-b / 702.15f: damage dealt by a source with two
/// instances of lifelink makes its controller gain that much life, once.
#[test]
fn rule_702_15f_two_instances_of_lifelink_gain_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Leech", 3, 3, &[Keyword::Lifelink, Keyword::Lifelink]),
        )
        .build();
    let leech = named(&s, P0, "Leech");
    let s = fight(&s, &[leech], &[]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 702.15d: the lifelink rules work from any zone: an instant with
/// lifelink dealing damage from the stack gains its controller that life.
#[test]
fn rule_702_15d_lifelink_works_from_the_stack() {
    let s = Scenario::new()
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .card_in_hand(P0, burn("Drain", 2, &[Keyword::Lifelink]))
        .build();
    let ox = named(&s, P1, "Ox");
    let s = cast_named(&s, P0, "Drain", vec![Target::Object(ox)]);
    assert_eq!(s.player(P0).life, 22);
}

// ----- 702.16 Protection ---------------------------------------------------------

/// Rules 702.16a / 702.16f: an attacking creature with protection from
/// green can't be blocked by green creatures; a red one can block it.
#[test]
fn rule_702_16f_protection_against_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Knight", 2, 2, &[])
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Green]))),
        )
        .permanent(P1, creature_costing("Elf", "{G}", 1, 1, &[]))
        .permanent(P1, creature_costing("Goblin", "{R}", 1, 1, &[]))
        .build();
    assert!(!can_block(&s, "Knight", "Elf"));
    assert!(can_block(&s, "Knight", "Goblin"));
}

/// Rules 702.16g / 702.16m: "protection from red and from green" is two
/// protection abilities, each working; a second protection from red adds
/// nothing, and the red damage is prevented.
#[test]
fn rule_702_16g_protection_from_two_qualities_and_duplicates() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Knight", 2, 2, &[])
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Red])))
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Green])))
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Red]))),
        )
        .permanent(P1, creature_costing("Elf", "{G}", 1, 1, &[]))
        .permanent(P1, creature_costing("Goblin", "{R}", 1, 1, &[]))
        .permanent(P1, creature_costing("Merfolk", "{U}", 1, 1, &[]))
        .build();
    assert!(!can_block(&s, "Knight", "Elf"));
    assert!(!can_block(&s, "Knight", "Goblin"));
    assert!(can_block(&s, "Knight", "Merfolk"));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            creature("Knight", 2, 2, &[])
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Red])))
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Red]))),
        )
        .card_in_hand(
            P1,
            CardDefinition::sorcery(id("Red Rain"), "Red Rain", "{R}").spell(
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(2),
                },
            ),
        )
        .mana(P1, ManaType::Red, 1)
        .build();
    let knight = named(&s, P0, "Knight");
    let s = cast_named(&s, P1, "Red Rain", vec![]);
    assert_eq!(s.object(knight).unwrap().damage, 0, "prevented");
}

/// Rule 702.16i: "protection from each color" (one filter) is protection
/// from each of them: no colored creature can block it; a colorless
/// artifact creature can.
#[test]
fn rule_702_16i_protection_from_each_color() {
    let all = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Saint", 2, 2, &[]).with_ability(Ability::ProtectionFrom(of_colors(&all))),
        )
        .permanent(P1, creature_costing("Elf", "{G}", 1, 1, &[]))
        .permanent(P1, creature_costing("Ghoul", "{B}", 1, 1, &[]))
        .battlefield(P1, &[BURNISHED_HART])
        .build();
    assert!(!can_block(&s, "Saint", "Elf"));
    assert!(!can_block(&s, "Saint", "Ghoul"));
    assert!(can_block(&s, "Saint", "Burnished Hart"));
}

/// Rules 702.16i / 702.16k: "[this] gains protection from each of your
/// opponents" (`Effect::gain_protection_from_each_opponent`): from each
/// object an opponent controls, the opponents being those of the ability's
/// controller as it resolves (608.2h), whoever controls the permanent later.
#[test]
fn rule_702_16k_protection_from_each_of_your_opponents() {
    let shield = || {
        instant(
            "Shield",
            vec![TargetSpec::permanent()],
            Effect::gain_protection_from_each_opponent(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .permanent(P0, creature("Knight", 2, 2, &[]))
        .permanent(P1, creature("Wall", 0, 4, &[]))
        .card_in_hand(P0, shield())
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .card_in_hand(P0, burn("Our Bolt", 1, &[]))
        .card_in_hand(P1, burn("Their Bolt", 1, &[]))
        .build();
    let knight = named(&s, P0, "Knight");
    let on = |id| vec![Target::Object(id)];
    let before = act(&s, GameAction::pass(P0));
    assert!(try_cast_named(&before, P1, "Their Bolt", on(knight)).is_ok());
    let s = cast_named(&s, P0, "Shield", on(knight));
    assert_eq!(
        cast_named(&s, P0, "Our Bolt", on(knight))
            .object(knight)
            .unwrap()
            .damage,
        1
    );
    let passed = act(&s, GameAction::pass(P0));
    assert!(try_cast_named(&passed, P1, "Their Bolt", on(knight)).is_err());
    let combat = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    assert!(!can_block(&combat, "Knight", "Wall"));
    // Under the opponent's control it's still protected from them, and only
    // from them.
    let s = give_away(&s, P0, knight);
    let knight = named(&s, P1, "Knight");
    assert_eq!(
        cast_named(&s, P0, "Our Bolt", on(knight))
            .object(knight)
            .unwrap()
            .damage,
        1
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast_named(&s, P1, "Their Bolt", on(knight)).is_err());
}

/// Rule 702.16n: an Aura giving protection from all colors that "doesn't
/// remove" Auras (Spectra Ward) leaves colored Auras attached, itself
/// included, though the creature has protection from their color.
#[test]
fn rule_702_16n_protection_that_doesnt_remove_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SPECTRA_WARD, P0, &BEAR_CUB)
        .attached(P0, &ANGELIC_DESTINY, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P0));
    for aura in [SPECTRA_WARD, ANGELIC_DESTINY] {
        let aura = s.find_on_battlefield(P0, &aura).expect("still attached");
        assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    }
}

// ----- 702.18 Shroud ---------------------------------------------------------------

/// Rules 702.18 / 702.18a: a permanent with shroud can't be the target of
/// spells or abilities, its opponent's included.
#[test]
fn rule_702_18_shroud_stops_opponents_too() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, creature("Veiled", 1, 1, &[Keyword::Shroud]))
        .card_in_hand(P1, burn("Zap", 1, &[]))
        .build();
    let veiled = named(&s, P0, "Veiled");
    assert_illegal_target(try_cast_named(&s, P1, "Zap", vec![Target::Object(veiled)]));
}

// ----- 702.19 Trample ----------------------------------------------------------------

/// Rules 702.19 / 702.19a / 702.19d / 509.1h: a trampler whose only blocker
/// left combat before damage is still blocked, and assigns all its damage
/// to the player it attacks.
#[test]
fn rule_702_19d_trample_with_no_blockers_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Rhino", 4, 4, &[Keyword::Trample]))
        .permanent(P0, creature("Mule", 2, 2, &[]))
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .card_in_hand(P0, murder())
        .card_in_hand(
            P0,
            CardDefinition::instant(id("Murder Two"), "Murder Two", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let rhino = named(&s, P0, "Rhino");
    let mule = named(&s, P0, "Mule");
    let bear = named(&s, P1, "Bear");
    let ox = named(&s, P1, "Ox");
    let s = try_blocks(&s, &[rhino, mule], &[(bear, rhino), (ox, mule)]).unwrap();
    let s = cast_named(&s, P0, "Murder", vec![Target::Object(bear)]);
    let s = cast_named(&s, P0, "Murder Two", vec![Target::Object(ox)]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P1).life,
        16,
        "all 4 trample over; the mule deals none"
    );
}

/// Rule 702.19g: two instances of trample are one: a 4/4 blocked by a 2/2
/// assigns lethal damage to it and the rest to the player.
#[test]
fn rule_702_19g_two_instances_of_trample() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Rhino", 4, 4, &[Keyword::Trample, Keyword::Trample]),
        )
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .build();
    let rhino = named(&s, P0, "Rhino");
    let bear = named(&s, P1, "Bear");
    let s = fight(&s, &[rhino], &[(bear, rhino)]);
    assert!(!on_battlefield(&s, bear));
    assert_eq!(s.player(P1).life, 18);
}

// ----- 702.20 Vigilance --------------------------------------------------------------

/// Rules 702.20 / 702.20a-c / 508.1f: attacking doesn't tap a creature with
/// vigilance (one instance or two); one without it taps.
#[test]
fn rule_702_20b_vigilance_doesnt_tap() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Sentry", 2, 2, &[Keyword::Vigilance]))
        .permanent(
            P0,
            creature("Warden", 2, 2, &[Keyword::Vigilance, Keyword::Vigilance]),
        )
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .build();
    let ids: Vec<ObjectId> = ["Sentry", "Warden", "Bear"]
        .iter()
        .map(|n| named(&s, P0, n))
        .collect();
    let s = attack(&s, P0, &ids, P1);
    let tapped: Vec<bool> = ids.iter().map(|i| s.object(*i).unwrap().tapped).collect();
    assert_eq!(tapped, vec![false, false, true]);
}

// ----- 702.21 Ward --------------------------------------------------------------------

/// Rules 702.21 / 702.21a: ward triggers when the permanent becomes the
/// target of an opponent's spell and counters the spell unless its
/// controller pays; declining, the spell is countered.
#[test]
fn rule_702_21_ward_counters_unless_paid() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            creature("Guarded", 2, 2, &[]).with_ability(Ability::ward("{2}", 0)),
        )
        .card_in_hand(P1, burn("Zap", 3, &[]))
        .build();
    let guarded = named(&s, P0, "Guarded");
    let s = try_cast_named(&s, P1, "Zap", vec![Target::Object(guarded)]).unwrap();
    assert_eq!(s.stack.len(), 2, "ward triggered");
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert!(on_battlefield(&s, guarded), "the spell was countered");
    assert_eq!(s.object(guarded).unwrap().damage, 0);
}

// ----- 702.23 Rampage, 702.108 prowess, 702.101 extort, 702.149 training -------

/// Resolves the stack, answering each "pay [cost]?" with the pool.
fn resolve_paying(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..50 {
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                player,
                ..
            }) => {
                let player = *player;
                s = pay(&s, player, Some(Payment::from_pool()));
            }
            Some(other) => panic!("unexpected decision {other:?}"),
            None if s.stack.is_empty() => return s,
            None => s = resolve_top(&s),
        }
    }
    panic!("never settled");
}

/// Rules 702.23 / 702.23c: each instance of rampage triggers separately: a creature
/// with two instances of rampage 1 blocked by two creatures gets +1/+1
/// from each.
#[test]
fn rule_702_23c_each_rampage_triggers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Rager", 2, 2, &[])
                .with_ability(Ability::rampage(1))
                .with_ability(Ability::rampage(1)),
        )
        .permanent(P1, creature("Pup", 1, 1, &[]))
        .permanent(P1, creature("Cub", 1, 1, &[]))
        .build();
    let rager = named(&s, P0, "Rager");
    let pup = named(&s, P1, "Pup");
    let cub = named(&s, P1, "Cub");
    let s = try_blocks(&s, &[rager], &[(pup, rager), (cub, rager)]).unwrap();
    assert_eq!(s.stack.len(), 2, "one trigger per instance");
    let s = settle(&s);
    assert_eq!((s.power(rager), s.toughness(rager)), (Some(4), Some(4)));
}

/// Rules 702.108 / 702.108a-b: prowess triggers on each noncreature spell
/// its controller casts, each instance separately; a creature spell
/// doesn't trigger it.
#[test]
fn rule_702_108b_each_prowess_triggers() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Monk", 1, 1, &[])
                .with_ability(Ability::prowess())
                .with_ability(Ability::prowess()),
        )
        .card_in_hand(P0, burn("Zap", 1, &[]))
        .card_in_hand(P0, creature("Bear", 2, 2, &[]))
        .build();
    let monk = named(&s, P0, "Monk");
    let s = try_cast_named(&s, P0, "Zap", vec![Target::Player(P1)]).unwrap();
    assert_eq!(s.stack.len(), 3, "the spell and two prowess triggers");
    let s = settle(&s);
    assert_eq!((s.power(monk), s.toughness(monk)), (Some(3), Some(3)));
    let s = try_cast_named(&s, P0, "Bear", vec![]).unwrap();
    assert_eq!(s.stack.len(), 1, "a creature spell: no trigger");
}

/// Rules 702.101 / 702.101a-b: each instance of extort triggers on a spell
/// its controller casts; each paid {W/B} drains each opponent for 1.
#[test]
fn rule_702_101b_each_extort_triggers() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Taxman", 1, 1, &[])
                .with_ability(Ability::extort())
                .with_ability(Ability::extort()),
        )
        .card_in_hand(P0, burn("Zap", 1, &[]))
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = try_cast_named(&s, P0, "Zap", vec![Target::Player(P1)]).unwrap();
    assert_eq!(s.stack.len(), 3, "the spell and two extort triggers");
    let s = resolve_paying(&s);
    assert_eq!(s.player(P1).life, 17, "1 from the spell, 2 extorted");
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 702.149 / 702.149b: each instance of training triggers separately when the
/// creature attacks with a creature with greater power.
#[test]
fn rule_702_149b_each_training_triggers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Squire", 1, 1, &[])
                .with_ability(Ability::training())
                .with_ability(Ability::training()),
        )
        .permanent(P0, creature("Ox", 3, 3, &[]))
        .build();
    let squire = named(&s, P0, "Squire");
    let ox = named(&s, P0, "Ox");
    let s = attack(&s, P0, &[squire, ox], P1);
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(
        s.object(squire)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

// ----- 702.29 Cycling ------------------------------------------------------------

/// Rules 702.29 / 702.29b: a permanent with cycling has that activated
/// ability on the battlefield too, so it is a "creature with an activated
/// ability"; a vanilla creature isn't.
#[test]
fn rule_702_29b_cycling_exists_on_the_battlefield() {
    let s = Scenario::new()
        .permanent(
            P1,
            creature("Cycler", 2, 2, &[]).with_ability(Ability::cycling("{2}")),
        )
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .card_in_hand(
            P0,
            instant(
                "Disable",
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_activated_abilities(1, false),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let cycler = named(&s, P1, "Cycler");
    let bear = named(&s, P1, "Bear");
    assert_illegal_target(try_cast_named(
        &s,
        P0,
        "Disable",
        vec![Target::Object(bear)],
    ));
    let s = cast_named(&s, P0, "Disable", vec![Target::Object(cycler)]);
    assert!(!on_battlefield(&s, cycler));
}

/// Rule 702.29d: "whenever you cycle or discard a card" triggers only once
/// when a card is cycled.
#[test]
fn rule_702_29d_cycle_or_discard_triggers_once() {
    let watcher = CardDefinition::enchantment(id("Archive"), "Archive", "{0}").with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::gain_life(1))
            .with_text("Whenever you cycle or discard a card, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(
            P0,
            creature("Cycler", 2, 2, &[]).with_ability(Ability::cycling("{0}")),
        )
        .library(P0, &[FOREST, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Cycler").unwrap();
    let index = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "cycling and one trigger");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- 702.33 Kicker --------------------------------------------------------------

/// Rules 702.33 / 702.33b / 702.33e-f: "kicker {1} and/or {2}" is two
/// kicker costs; each "if it was kicked with" ability is linked to its own
/// one: paying only the second does only the second's.
#[test]
fn rule_702_33b_33e_two_kicker_costs_each_linked() {
    let spell = || {
        CardDefinition::instant(id("Twin Boon"), "Twin Boon", "{0}")
            .with_ability(Ability::kicker("{1}"))
            .with_ability(Ability::kicker("{2}"))
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::when(Condition::KickedWith(0), Effect::gain_life(1)),
                    Effect::when(Condition::KickedWith(1), Effect::gain_life(10)),
                ]),
            )
    };
    let kick = |at: &[usize]| {
        let s = Scenario::new()
            .card_in_hand(P0, spell())
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let card = s.find_in_hand_named(P0, "Twin Boon").unwrap();
        let payment = Payment {
            additional: at.iter().map(|i| AdditionalCost::KickerAt(*i)).collect(),
            ..Payment::from_pool()
        };
        settle(&cast_from(&s, P0, card, vec![], payment).unwrap())
            .player(P0)
            .life
    };
    assert_eq!(kick(&[]), 20);
    assert_eq!(kick(&[1]), 30);
    assert_eq!(kick(&[0]), 21);
    assert_eq!(kick(&[0, 1]), 31);
}

// ----- 702.40 Storm, 702.41 affinity, 702.85 cascade ---------------------------

/// Rules 702.40 / 702.40b: each instance of storm triggers separately, each
/// copying the spell once for each spell cast before it this turn.
#[test]
fn rule_702_40b_each_storm_triggers() {
    let s = Scenario::new()
        .card_in_hand(P0, burn("Zap", 1, &[]))
        .card_in_hand(
            P0,
            instant("Tempest", vec![], Effect::gain_life(1))
                .with_ability(Ability::storm())
                .with_ability(Ability::storm()),
        )
        .build();
    let s = cast_named(&s, P0, "Zap", vec![Target::Player(P1)]);
    let s = try_cast_named(&s, P0, "Tempest", vec![]).unwrap();
    assert_eq!(s.stack.len(), 3, "the spell and two storm triggers");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23, "the spell and two copies");
}

/// Rules 702.41 / 702.41a-b: each instance of affinity for artifacts
/// applies: with two, each artifact makes the spell cost {2} less.
#[test]
fn rule_702_41b_each_affinity_applies() {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER])
        .card_in_hand(
            P0,
            creature_costing("Golem", "{4}", 4, 4, &[])
                .with_ability(Ability::Affinity(artifacts()))
                .with_ability(Ability::Affinity(artifacts())),
        )
        .card_in_hand(
            P0,
            creature_costing("Drone", "{4}", 4, 4, &[])
                .with_ability(Ability::Affinity(artifacts())),
        )
        .build();
    assert!(matches!(
        try_cast_named(&s, P0, "Drone", vec![]),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = cast_named(&s, P0, "Golem", vec![]);
    assert!(s.find_on_battlefield_named(P0, "Golem").is_some());
}

/// Rules 702.125a-c / 118.7a: undaunted makes the spell cost {1} less for
/// each opponent, generic mana only, and each instance applies.
#[test]
fn rule_702_125_undaunted_costs_one_less_for_each_opponent() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .card_in_hand(
            P0,
            creature_costing("Brave", "{4}", 4, 4, &[]).with_ability(Ability::undaunted()),
        )
        .card_in_hand(
            P0,
            creature_costing("Timid", "{5}", 4, 4, &[]).with_ability(Ability::undaunted()),
        )
        .card_in_hand(
            P0,
            creature_costing("Bravest", "{5}", 4, 4, &[])
                .with_ability(Ability::undaunted())
                .with_ability(Ability::undaunted()),
        )
        .card_in_hand(
            P0,
            creature_costing("Green", "{G}{G}{G}{G}", 4, 4, &[]).with_ability(Ability::undaunted()),
        )
        .build();
    for costly in ["Timid", "Green"] {
        assert!(matches!(
            try_cast_named(&s, P0, costly, vec![]),
            Err(InvalidAction::CannotPayCost { .. })
        ));
    }
    for cheap in ["Brave", "Bravest"] {
        let s = cast_named(&s, P0, cheap, vec![]);
        assert!(s.find_on_battlefield_named(P0, cheap).is_some());
        assert_eq!(s.player(P0).mana_pool.total(), 0, "{cheap} took all three");
    }
}

/// Rules 702.85a / 702.1: "whenever you cast a spell with cascade" sees
/// cascade the card has and cascade an effect gives the spell as it's cast
/// (610.5), and no other spell.
#[test]
fn rule_702_85a_a_spell_with_cascade_printed_or_granted() {
    let watcher = creature_costing("Watcher", "{0}", 1, 1, &[]).with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell().with_keyword_ability(KeywordAbility::Cascade, true),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast a spell with cascade, you gain 1 life."),
    );
    let granter = CardDefinition::enchantment(id("Granter"), "Granter", "{0}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            ability: Box::new(Ability::cascade()),
        }),
    );
    for (granted, printed, triggers) in [(false, false, 0), (false, true, 1), (true, false, 1)] {
        let mut spell = creature_costing("Spell", "{0}", 1, 1, &[]);
        if printed {
            spell = spell.with_ability(Ability::cascade());
        }
        let mut position = Scenario::new()
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, spell)
            .library(P0, &[FOREST]);
        if granted {
            position = position.permanent(P0, granter.clone());
        }
        let s = try_cast_named(&position.build(), P0, "Spell", vec![]).unwrap();
        assert_eq!(s.stack.len(), 1 + 2 * triggers, "cascade and the watcher");
        let s = settle(&s);
        assert_eq!(s.player(P0).life, 20 + triggers as i32);
    }
}

/// Rules 702.85 / 702.85c: each instance of cascade triggers separately.
#[test]
fn rule_702_85c_each_cascade_triggers() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            creature_costing("Cascader", "{3}", 3, 3, &[])
                .with_ability(Ability::cascade())
                .with_ability(Ability::cascade()),
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = try_cast_named(&s, P0, "Cascader", vec![]).unwrap();
    assert_eq!(s.stack.len(), 3, "the spell and two cascade triggers");
}

// ----- 702.51 Convoke, 702.66 delve, 702.126 improvise --------------------------

/// "Spells cost {1} more to cast", on P1's side.
fn tax() -> CardDefinition {
    CardDefinition::enchantment(id("Tax"), "Tax", "{0}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell(),
            amount: 1,
        },
    ))
}

/// Rules 702.51 / 702.51b / 702.51d: convoke applies after the total cost
/// is determined, so the tapped creatures pay a cost increase too; and two
/// instances of convoke don't let a creature pay for more than one mana.
#[test]
fn rule_702_51b_51d_convoke_pays_the_total_cost_once_per_creature() {
    let s = Scenario::new()
        .permanent(P1, tax())
        .permanent(P0, creature("Elf", 1, 1, &[]))
        .permanent(P0, creature("Squire", 1, 1, &[]))
        .card_in_hand(
            P0,
            creature_costing("Choir", "{1}", 2, 2, &[Keyword::Convoke, Keyword::Convoke]),
        )
        .card_in_hand(
            P0,
            creature_costing("Chorus", "{2}", 2, 2, &[Keyword::Convoke, Keyword::Convoke]),
        )
        .build();
    let tapped = vec![named(&s, P0, "Elf"), named(&s, P0, "Squire")];
    let convoke = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Convoke(tapped.clone())],
                ..Payment::from_pool()
            },
        )
    };
    assert!(convoke("Choir").is_ok(), "{{1}} + {{1}} tax: two creatures");
    assert!(
        matches!(convoke("Chorus"), Err(InvalidAction::CannotPayCost { .. })),
        "{{2}} + {{1}}: two creatures pay only two"
    );
}

/// Rules 702.66 / 702.66b-c: delve applies after the total cost is
/// determined, so exiled cards pay a cost increase too; with two instances
/// each card still pays only {1}.
#[test]
fn rule_702_66b_66c_delve_pays_the_total_cost_once_per_card() {
    let s = Scenario::new()
        .permanent(P1, tax())
        .graveyard(P0, &[FOREST, FOREST, FOREST])
        .card_in_hand(
            P0,
            instant_costing("Dig", "{2}", vec![], Effect::gain_life(1))
                .with_keywords(&[Keyword::Delve, Keyword::Delve]),
        )
        .build();
    let yard = s.player(P0).graveyard.clone();
    let delve = |cards: Vec<ObjectId>| {
        let card = s.find_in_hand_named(P0, "Dig").unwrap();
        cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Delve(cards)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(matches!(
        delve(yard[..2].to_vec()),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = settle(&delve(yard.to_vec()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.exile.len(), 3);
}

/// Rules 702.126 / 702.126b-c: improvise applies after the total cost is
/// determined, so tapped artifacts pay a cost increase too; with two
/// instances each artifact still pays only {1}.
#[test]
fn rule_702_126b_126c_improvise_pays_the_total_cost_once_per_artifact() {
    let s = Scenario::new()
        .permanent(P1, tax())
        .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .card_in_hand(
            P0,
            instant_costing("Tinker", "{2}", vec![], Effect::gain_life(1))
                .with_keywords(&[Keyword::Improvise, Keyword::Improvise]),
        )
        .build();
    let thopters = s.find_all_on_battlefield(P0, &ORNITHOPTER);
    let improvise = |tapped: Vec<ObjectId>| {
        let card = s.find_in_hand_named(P0, "Tinker").unwrap();
        cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Improvise(tapped)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(matches!(
        improvise(thopters[..2].to_vec()),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = settle(&improvise(thopters.clone()).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

// ----- 702.80 Wither, 702.90 infect -------------------------------------------------

/// A creature with `keyword` and "When this creature dies, it deals 1
/// damage to any target."
fn martyr(name: &str, keyword: Keyword) -> CardDefinition {
    creature_costing(name, "{B}", 1, 1, &[keyword]).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to any target."),
    )
}

/// Rules 702.80 / 702.80a / 702.80c: damage from an instant with wither,
/// dealt from the stack, puts -1/-1 counters on a creature instead of
/// marking damage.
#[test]
fn rule_702_80c_wither_works_from_the_stack() {
    let s = Scenario::new()
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .card_in_hand(P0, burn("Blight", 2, &[Keyword::Wither]))
        .build();
    let ox = named(&s, P1, "Ox");
    let s = cast_named(&s, P0, "Blight", vec![Target::Object(ox)]);
    let ox = s.object(ox).unwrap();
    assert_eq!(ox.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!(ox.damage, 0);
}

/// Rule 702.80d: two instances of wither are one: a 2/2 with two puts two
/// -1/-1 counters on its blocker, not four (nor marks damage too).
#[test]
fn rule_702_80d_two_instances_of_wither() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Ripper", 2, 2, &[Keyword::Wither, Keyword::Wither]),
        )
        .permanent(P1, creature("Wall", 0, 5, &[]))
        .build();
    let ripper = named(&s, P0, "Ripper");
    let wall = named(&s, P1, "Wall");
    let s = fight(&s, &[ripper], &[(wall, ripper)]);
    let wall = s.object(wall).unwrap();
    assert_eq!(wall.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!(wall.damage, 0);
}

/// Rules 702.80b / 702.90d: a source that left its zone as its ability
/// deals damage uses its last known information: the dead creature had
/// wither (counters on a creature), or infect (poison for a player).
#[test]
fn rule_702_80b_90d_wither_and_infect_use_last_known_information() {
    for (keyword, at_player) in [(Keyword::Wither, false), (Keyword::Infect, true)] {
        let s = Scenario::new()
            .permanent(P0, martyr("Martyr", keyword))
            .permanent(P1, creature("Ox", 3, 3, &[]))
            .card_in_hand(P0, burn("Zap", 1, &[]))
            .build();
        let martyr = named(&s, P0, "Martyr");
        let ox = named(&s, P1, "Ox");
        let s = resolve_top(&try_cast_named(&s, P0, "Zap", vec![Target::Object(martyr)]).unwrap());
        let target = if at_player {
            Target::Player(P1)
        } else {
            Target::Object(ox)
        };
        let s = settle(&choose_targets(&s, P0, vec![target]));
        if at_player {
            assert_eq!(s.player(P1).poison(), 1, "infect");
            assert_eq!(s.player(P1).life, 20);
        } else {
            let ox = s.object(ox).unwrap();
            assert_eq!(ox.counter(&CounterKind::MinusOneMinusOne), 1, "wither");
            assert_eq!(ox.damage, 0);
        }
    }
}

/// Rules 702.90 / 702.90a-c / 702.90e: infect is static and works from the
/// stack: an infect instant gives a player poison counters (no life loss)
/// and puts -1/-1 counters on a creature (no damage marked).
#[test]
fn rule_702_90e_infect_works_from_the_stack() {
    let s = Scenario::new()
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .card_in_hand(P0, burn("Blight", 2, &[Keyword::Infect]))
        .card_in_hand(P0, burn("Blot", 2, &[Keyword::Infect]))
        .build();
    let ox = named(&s, P1, "Ox");
    let s = cast_named(&s, P0, "Blight", vec![Target::Player(P1)]);
    assert_eq!((s.player(P1).life, s.player(P1).poison()), (20, 2));
    let s = cast_named(&s, P0, "Blot", vec![Target::Object(ox)]);
    let ox = s.object(ox).unwrap();
    assert_eq!(ox.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!(ox.damage, 0);
}

/// Rule 702.90f: two instances of infect are one: a 2/2 with two gives the
/// player it hits 2 poison counters.
#[test]
fn rule_702_90f_two_instances_of_infect() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Phyrexian", 2, 2, &[Keyword::Infect, Keyword::Infect]),
        )
        .build();
    let phyrexian = named(&s, P0, "Phyrexian");
    let s = fight(&s, &[phyrexian], &[]);
    assert_eq!((s.player(P1).life, s.player(P1).poison()), (20, 2));
}

// ----- 702.111 Menace, 702.118 skulk, 702.164 toxic ----------------------------

/// Rules 702.111 / 702.111a-c: a creature with menace (one instance or two)
/// can't be blocked except by two or more creatures.
#[test]
fn rule_702_111b_menace_needs_two_blockers() {
    for keywords in [&[Keyword::Menace][..], &[Keyword::Menace, Keyword::Menace]] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, creature("Brute", 3, 3, keywords))
            .permanent(P1, creature("Pup", 1, 1, &[]))
            .permanent(P1, creature("Cub", 1, 1, &[]))
            .build();
        let brute = named(&s, P0, "Brute");
        let pup = named(&s, P1, "Pup");
        let cub = named(&s, P1, "Cub");
        assert!(matches!(
            try_blocks(&s, &[brute], &[(pup, brute)]),
            Err(InvalidAction::IllegalBlocker { .. })
        ));
        assert!(try_blocks(&s, &[brute], &[(pup, brute), (cub, brute)]).is_ok());
    }
}

/// Rules 702.118 / 702.118b-c: a creature with two instances of skulk
/// can't be blocked by creatures with greater power; equal power can.
#[test]
fn rule_702_118c_two_instances_of_skulk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Sneak", 2, 2, &[])
                .with_ability(Ability::skulk())
                .with_ability(Ability::skulk()),
        )
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .build();
    assert!(!can_block(&s, "Sneak", "Ox"));
    assert!(can_block(&s, "Sneak", "Bear"));
}

/// Rules 702.164 / 702.164a-c: toxic is static: combat damage to a player
/// from a creature with toxic 2 gives that player 2 poison counters in
/// addition to the damage's other results.
#[test]
fn rule_702_164a_toxic_adds_poison_with_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Stinger", 1, 1, &[]).with_ability(Ability::toxic(2)),
        )
        .build();
    let stinger = named(&s, P0, "Stinger");
    let s = fight(&s, &[stinger], &[]);
    assert_eq!((s.player(P1).life, s.player(P1).poison()), (19, 2));
}

// ----- 702.54 Bloodthirst, 702.73 changeling, 702.136 riot ---------------------

/// Rules 702.54 / 702.54b: "bloodthirst X" enters with X +1/+1 counters,
/// X being the total damage dealt to opponents this turn.
#[test]
fn rule_702_54b_bloodthirst_x() {
    let s = Scenario::new()
        .card_in_hand(P0, burn("Blast", 3, &[]))
        .card_in_hand(
            P0,
            creature("Hound", 1, 1, &[]).with_ability(Ability::bloodthirst_x()),
        )
        .build();
    let s = cast_named(&s, P0, "Blast", vec![Target::Player(P1)]);
    let s = cast_named(&s, P0, "Hound", vec![]);
    let hound = named(&s, P0, "Hound");
    assert_eq!(
        s.object(hound)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

/// Rules 702.73 / 702.73a: changeling is every creature type: a spell
/// targeting "target Goblin" can target a changeling Beast.
#[test]
fn rule_702_73a_changeling_is_every_creature_type() {
    let s = Scenario::new()
        .permanent(P1, creature("Shifter", 2, 2, &[Keyword::Changeling]))
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .card_in_hand(
            P0,
            instant(
                "Goblin Hunt",
                vec![TargetSpec::object(
                    ObjectFilter::creature().subtype("Goblin"),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let shifter = named(&s, P1, "Shifter");
    let bear = named(&s, P1, "Bear");
    assert_illegal_target(try_cast_named(
        &s,
        P0,
        "Goblin Hunt",
        vec![Target::Object(bear)],
    ));
    let s = cast_named(&s, P0, "Goblin Hunt", vec![Target::Object(shifter)]);
    assert!(!on_battlefield(&s, shifter));
}

/// Rules 702.136 / 702.136a: riot: the permanent enters with a +1/+1
/// counter, or else it gains haste.
#[test]
fn rule_702_136a_riot_counter_or_haste() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            creature("Rioter", 1, 1, &[]).with_ability(Ability::riot()),
        )
        .build();
    let s = resolve_top(&try_cast_named(&s, P0, "Rioter", vec![]).unwrap());
    let rioter = enter_choice_for(&s, &id("Rioter"));
    let counter = option(&s, P0, 1);
    assert_eq!(counter.power(rioter), Some(2));
    assert!(!counter.has_keyword(rioter, Keyword::Haste));
    let haste = option(&s, P0, 0);
    assert_eq!(haste.power(rioter), Some(1));
    assert!(haste.has_keyword(rioter, Keyword::Haste));
}

// ----- Interactions the rules spell out --------------------------------------------

/// Rules 702.2b / 702.2c: only a nonzero amount of deathtouch damage
/// destroys: a 0-power deathtouch blocker deals no damage, and damage
/// prevented in full by a shield is no damage dealt.
#[test]
fn rule_702_2b_deathtouch_needs_nonzero_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Ox", 3, 3, &[]))
        .permanent(P1, creature("Spore", 0, 1, &[Keyword::Deathtouch]))
        .build();
    let ox = named(&s, P0, "Ox");
    let spore = named(&s, P1, "Spore");
    let s = fight(&s, &[ox], &[(spore, ox)]);
    assert!(on_battlefield(&s, ox), "0 damage");

    let s = Scenario::new()
        .permanent(P1, creature("Giant", 5, 5, &[]))
        .card_in_hand(P0, burn("Venom Dart", 1, &[Keyword::Deathtouch]))
        .card_in_hand(
            P1,
            instant(
                "Shield",
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            ),
        )
        .build();
    let giant = named(&s, P1, "Giant");
    let s = try_cast_named(&s, P0, "Venom Dart", vec![Target::Object(giant)]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&try_cast_named(&s, P1, "Shield", vec![Target::Object(giant)]).unwrap());
    assert!(on_battlefield(&s, giant), "the damage was prevented");
}

/// Rules 702.12b / 702.2b: deathtouch damage doesn't destroy an
/// indestructible creature.
#[test]
fn rule_702_12b_deathtouch_vs_indestructible() {
    let s = Scenario::new()
        .permanent(P1, creature("Idol", 2, 2, &[Keyword::Indestructible]))
        .card_in_hand(P0, burn("Venom Dart", 1, &[Keyword::Deathtouch]))
        .build();
    let idol = named(&s, P1, "Idol");
    let s = cast_named(&s, P0, "Venom Dart", vec![Target::Object(idol)]);
    assert!(on_battlefield(&s, idol));
}

/// Rules 702.4b / 702.15b: a double striker with lifelink deals damage in
/// both combat damage steps, and its controller gains life each time.
#[test]
fn rule_702_4b_double_strike_with_lifelink_gains_twice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Paladin", 2, 2, &[Keyword::DoubleStrike, Keyword::Lifelink]),
        )
        .build();
    let paladin = named(&s, P0, "Paladin");
    let s = to_first_strike_damage(&s, &[paladin], &[]);
    assert_eq!(s.player(P0).life, 22);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (24, 16));
}

/// Rules 702.15b / 615.1: lifelink gains only as much life as the damage
/// actually dealt: what a shield prevents gains nothing.
#[test]
fn rule_702_15b_lifelink_gains_only_damage_dealt() {
    let s = Scenario::new()
        .permanent(P1, creature("Ox", 3, 3, &[]))
        .card_in_hand(P0, burn("Drain", 3, &[Keyword::Lifelink]))
        .card_in_hand(
            P1,
            instant(
                "Shield",
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
            ),
        )
        .build();
    let ox = named(&s, P1, "Ox");
    let s = try_cast_named(&s, P0, "Drain", vec![Target::Object(ox)]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&try_cast_named(&s, P1, "Shield", vec![Target::Object(ox)]).unwrap());
    assert_eq!(s.object(ox).unwrap().damage, 1);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 702.7b / 510.4: a creature that had first strike as the first
/// combat damage step began, and lost it before the second, deals no
/// damage in the second.
#[test]
fn rule_702_7b_losing_first_strike_after_dealing_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Knight", 2, 2, &[Keyword::FirstStrike]))
        .hand(P0, &[EATEN_BY_PIRANHAS])
        .build();
    let knight = named(&s, P0, "Knight");
    let s = to_first_strike_damage(&s, &[knight], &[]);
    assert_eq!(s.player(P1).life, 18);
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = cast(
        &s,
        P0,
        &EATEN_BY_PIRANHAS,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(!s.has_keyword(knight, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "no second hit");
}

/// Rules 702.19b / 702.16e: a trampler blocked by a creature with
/// protection from it must still assign lethal damage to the blocker
/// (damage that will be prevented counts), and only the rest to the player.
#[test]
fn rule_702_19b_trample_over_a_protected_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature_costing("Wurm", "{G}", 4, 4, &[Keyword::Trample]),
        )
        .permanent(
            P1,
            creature("Monk", 2, 2, &[])
                .with_ability(Ability::ProtectionFrom(of_colors(&[Color::Green]))),
        )
        .build();
    let wurm = named(&s, P0, "Wurm");
    let monk = named(&s, P1, "Monk");
    let s = try_blocks(&s, &[wurm], &[(monk, wurm)]).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let all_over = GameAction::AssignCombatDamage {
        player: P0,
        assignment: vec![
            DamageAssignment {
                target: Target::Object(monk),
                amount: 0,
            },
            DamageAssignment {
                target: Target::Player(P1),
                amount: 4,
            },
        ],
    };
    assert!(apply(&s, all_over, &ApplyFlags::NONE).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(on_battlefield(&s, monk), "its damage was prevented");
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 702.4b / 702.19b / 702.19d: a double striker with trample: in the
/// second step lethal damage counts the damage already marked on its
/// blocker, and once the blocker is gone all of it goes to the player.
#[test]
fn rule_702_19b_double_strike_trample_in_the_second_step() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            creature("Lancer", 3, 3, &[Keyword::DoubleStrike, Keyword::Trample]),
        )
        .permanent(
            P0,
            creature("Hussar", 3, 3, &[Keyword::DoubleStrike, Keyword::Trample]),
        )
        .permanent(P1, creature("Wall", 0, 4, &[]))
        .permanent(P1, creature("Bear", 2, 2, &[]))
        .build();
    let lancer = named(&s, P0, "Lancer");
    let hussar = named(&s, P0, "Hussar");
    let wall = named(&s, P1, "Wall");
    let bear = named(&s, P1, "Bear");
    let s = to_first_strike_damage(&s, &[lancer, hussar], &[(wall, lancer), (bear, hussar)]);
    // Lancer: 3 to the wall (lethal is 4); hussar: 2 to the bear, 1 over.
    assert_eq!(s.object(wall).unwrap().damage, 3);
    assert!(!on_battlefield(&s, bear));
    assert_eq!(s.player(P1).life, 19);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // Lancer: 1 more is lethal for the wall, 2 over; hussar: all 3 over.
    assert!(!on_battlefield(&s, wall));
    assert_eq!(s.player(P1).life, 14);
}

/// Rule 702.29a: cycling can be activated only while the card is in its
/// owner's hand: not from the battlefield, where the ability still exists
/// (702.29b).
#[test]
fn rule_702_29a_cycling_only_from_the_hand() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Cycler", 2, 2, &[]).with_ability(Ability::cycling("{0}")),
        )
        .library(P0, &[FOREST])
        .build();
    let cycler = named(&s, P0, "Cycler");
    let index = ability_index(&s, cycler, "Cycling");
    assert!(activate(&s, P0, cycler, index, vec![], Payment::default()).is_err());
}

// ----- Variants and multiple instances of newer keywords --------------------------

/// A free instant with "Gift [gift]" and "You gain 1 life."
fn gift_spell(name: &str, gift: mtg_engine::mechanics::gift::Gift) -> CardDefinition {
    instant(name, vec![], Effect::gain_life(1)).gift(gift)
}

/// P0 casts `card` from hand promising its gift to P1, and it resolves.
fn cast_promising(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Gift(P1)],
        ..Payment::default()
    };
    settle(&cast_from(s, P0, card, vec![], payment).unwrap())
}

/// Rules 702.174d / 702.174f / 702.174k: with the gift promised (its
/// controller declared paying the gift cost), "gift a Food" has the chosen
/// player create a Food token, and "gift a tapped Fish" a tapped 1/1 blue
/// Fish creature token.
#[test]
fn rule_702_174d_174f_gift_a_food_and_a_tapped_fish() {
    use mtg_engine::mechanics::gift::Gift;
    let s = Scenario::new()
        .card_in_hand(P0, gift_spell("Picnic", Gift::Food))
        .card_in_hand(P0, gift_spell("Catch", Gift::TappedFish))
        .build();
    let s = cast_promising(&s, "Picnic");
    let food = named(&s, P1, "Food Token");
    assert!(s.object(food).unwrap().card.is_token);
    let s = cast_promising(&s, "Catch");
    let fish = named(&s, P1, "Fish Token");
    let fish_obj = s.object(fish).unwrap();
    assert!(fish_obj.tapped);
    assert_eq!((s.power(fish), s.toughness(fish)), (Some(1), Some(1)));
    assert!(
        s.characteristics(fish)
            .unwrap()
            .colors
            .contains(&Color::Blue)
    );
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 702.174g / 702.174k: "gift an extra turn" promised: the chosen
/// player takes an extra turn after this one.
#[test]
fn rule_702_174g_gift_an_extra_turn() {
    use mtg_engine::mechanics::gift::Gift;
    let s = Scenario::new()
        .card_in_hand(P0, gift_spell("Timely Gift", Gift::ExtraTurn))
        .build();
    let s = cast_promising(&s, "Timely Gift");
    let turns: Vec<PlayerId> = s.turn.extra_turns.iter().map(|t| t.player).collect();
    assert_eq!(turns, vec![P1]);
}

/// Rules 702.191b / 603.4: each instance of increment triggers separately:
/// a 1/1 with two puts two +1/+1 counters on itself when its controller
/// casts a spell spending three mana; spending two, the second trigger's
/// condition fails as it resolves (the creature is 2/2 by then).
#[test]
fn rule_702_191b_each_increment_triggers() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Grower", 1, 1, &[])
                .with_ability(Ability::increment())
                .with_ability(Ability::increment()),
        )
        .card_in_hand(
            P0,
            instant_costing("Study", "{3}", vec![], Effect::gain_life(1)),
        )
        .card_in_hand(
            P0,
            instant_costing("Lesson", "{2}", vec![], Effect::gain_life(1)),
        )
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let grower = named(&s, P0, "Grower");
    let counters = |s: &GameState| {
        s.object(grower)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let s2 = try_cast_named(&s, P0, "Study", vec![]).unwrap();
    assert_eq!(s2.stack.len(), 3, "the spell and two increment triggers");
    assert_eq!(counters(&settle(&s2)), 2);
    let s2 = try_cast_named(&s, P0, "Lesson", vec![]).unwrap();
    assert_eq!(s2.stack.len(), 3, "both trigger");
    assert_eq!(counters(&settle(&s2)), 1, "the second no longer applies");
}

/// Rule 702.155c: two instances of read ahead are one: the Saga's
/// controller chooses a chapter number once.
#[test]
fn rule_702_155c_two_instances_of_read_ahead() {
    let saga = CardDefinition::saga(id("Twice Told"), "Twice Told", "{0}")
        .with_ability(Ability::read_ahead())
        .with_ability(Ability::read_ahead())
        .with_ability(Ability::chapter(&[1], vec![], Effect::gain_life(1)))
        .with_ability(Ability::chapter(&[2], vec![], Effect::gain_life(10)))
        .with_ability(Ability::chapter(&[3], vec![], Effect::gain_life(100)));
    let s = Scenario::new().card_in_hand(P0, saga).build();
    let s = resolve_top(&try_cast_named(&s, P0, "Twice Told", vec![]).unwrap());
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = act(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 2,
        },
    );
    assert!(s.pending.is_none(), "asked once");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 30, "only chapter II");
}

/// Rule 702.82c: "devour [quality] N": only permanents of that quality may
/// be sacrificed as it enters, N +1/+1 counters for each.
#[test]
fn rule_702_82c_devour_a_quality() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Goblin Runt", 1, 1, &[]).with_subtypes(&["Goblin"]),
        )
        .permanent(P0, creature("Bear", 2, 2, &[]))
        .card_in_hand(
            P0,
            creature("Glutton", 1, 1, &[]).with_ability(Ability::devour_quality(
                ObjectFilter::permanent().subtype("Goblin"),
                2,
            )),
        )
        .build();
    let runt = named(&s, P0, "Goblin Runt");
    let s = resolve_top(&try_cast_named(&s, P0, "Glutton", vec![]).unwrap());
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![runt], "Goblins only");
    let s = choose(&s, P0, candidates);
    assert_eq!(s.power(object), Some(3));
}

/// Rule 702.189b: "whenever you firebend" triggers as a firebending ability
/// its controller controls resolves, not as it triggers.
#[test]
fn rule_702_189b_whenever_you_firebend() {
    let watcher = CardDefinition::enchantment(id("Ember Shrine"), "Ember Shrine", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::bent(Who::You, Bending::Fire)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you firebend, you gain 1 life."),
        );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, watcher)
        .permanent(
            P0,
            creature("Bender", 2, 2, &[]).with_ability(Ability::firebending(1)),
        )
        .build();
    let bender = named(&s, P0, "Bender");
    let s = attack(&s, P0, &[bender], P1);
    assert_eq!(s.stack.len(), 1, "only the firebending trigger");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "now the firebend trigger");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 702.66a, 400.7d: the permanent a delve spell becomes remembers the
/// cards its delve exiled ("as long as a card exiled with this creature's
/// delve ability has flying, it has flying"); once that card leaves exile
/// it no longer counts (400.7).
#[test]
fn rule_702_66a_cards_exiled_with_delve_are_remembered() {
    let flayer = CardDefinition::creature(
        OracleId::new("test-flayer"),
        "Test Flayer",
        "{3}{B}",
        &["Demon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Delve])
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::exiled_with_delve().with_keyword(Keyword::Flying),
                ),
                what: Aggregate::Count,
            },
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ));
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .card_in_hand(P0, flayer)
        .mana(P0, ManaType::Black, 2)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let card = s.find_in_hand_named(P0, "Test Flayer").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Delve(yard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let id = s.find_on_battlefield_named(P0, "Test Flayer").unwrap();
    assert_eq!(s.object(id).unwrap().delved.len(), 2);
    assert!(s.has_keyword(id, Keyword::Flying));
    // An exiled flier that wasn't delved doesn't count.
    let s = Scenario::new()
        .exile(P0, &[SERRA_ANGEL])
        .graveyard(P0, &[FOREST, FOREST])
        .card_in_hand(P0, s.object(id).unwrap().card.as_ref().clone())
        .mana(P0, ManaType::Black, 2)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let card = s.find_in_hand_named(P0, "Test Flayer").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Delve(yard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let id = s.find_on_battlefield_named(P0, "Test Flayer").unwrap();
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Rules 613.1f, 702.1, 702.11d: "if a creature card with [keyword] was
/// exiled with its delve ability, it has [keyword]": each listed keyword
/// ability of those cards, a variant included (hexproof from white is a
/// hexproof ability); a keyword not listed isn't gained.
#[test]
fn rule_702_11d_keyword_abilities_of_cards_variants_included() {
    let flayer = CardDefinition::creature(
        OracleId::new("test-soul-eater"),
        "Test Soul Eater",
        "{3}{B}",
        &["Demon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Delve])
    .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
        ObjectFilter::exiled_with_delve().with_type(CardType::Creature),
        &[Keyword::Flying, Keyword::Hexproof],
    )));
    let knight = CardDefinition::creature(
        OracleId::new("test-white-ward-knight"),
        "Test Knight",
        "{1}{W}",
        &["Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ));
    let s = Scenario::new()
        .card_in_graveyard(P0, knight)
        .graveyard(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, flayer)
        .mana(P0, ManaType::Black, 2)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let card = s.find_in_hand_named(P0, "Test Soul Eater").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Delve(yard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let id = s.find_on_battlefield_named(P0, "Test Soul Eater").unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(
        !s.has_keyword(id, Keyword::Vigilance),
        "Serra Angel's vigilance isn't listed"
    );
    assert!(!s.has_keyword(id, Keyword::FirstStrike), "not listed");
    assert!(!s.has_keyword(id, Keyword::Hexproof), "only the variant");
    assert!(
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_))),
        "hexproof from white"
    );
}

/// Rules 702.16a / 109.2a: protection from red spells stops them, not a red
/// creature's ability or its block; protection from red creatures the other
/// way round.
#[test]
fn rule_702_16a_protection_from_spells() {
    let from =
        |step: Step, filter: ObjectFilter| {
            let goblin = creature_costing("Goblin", "{R}", 1, 1, &[]).with_ability(
                Ability::activated(vec![], vec![TargetSpec::creature()], Effect::damage(1, 0)),
            );
            let bolt = vec![TargetSpec::any_target()];
            Scenario::new()
                .step(step)
                .permanent(
                    P0,
                    creature("Knight", 2, 2, &[])
                        .with_ability(Ability::ProtectionFrom(filter.color(Color::Red))),
                )
                .permanent(P1, goblin)
                .card_in_hand(
                    P1,
                    instant_costing("Bolt", "{R}", bolt, Effect::damage(1, 0)),
                )
                .mana(P1, ManaType::Red, 1)
                .build()
        };
    let stops = |filter: fn() -> ObjectFilter| {
        let block = can_block(&from(Step::DeclareAttackers, filter()), "Knight", "Goblin");
        let s = act(&from(Step::PrecombatMain, filter()), GameAction::pass(P0));
        let knight = named(&s, P0, "Knight");
        let on_it = || vec![Target::Object(knight)];
        let bolt = s.find_in_hand_named(P1, "Bolt").unwrap();
        let bolt = cast_from(&s, P1, bolt, on_it(), Payment::from_pool());
        let goblin = named(&s, P1, "Goblin");
        let ping = activate(&s, P1, goblin, 0, on_it(), Payment::default());
        if let Ok(ping) = &ping {
            assert_eq!(resolve_top(ping).object(knight).unwrap().damage, 1);
        }
        (!block, bolt.is_err(), ping.is_err())
    };
    assert_eq!(stops(ObjectFilter::spell), (false, true, false));
    assert_eq!(stops(ObjectFilter::creature), (true, false, true));
}

/// Rule 113.7a: protection from red creatures judges the source of a "when
/// this dies" ability as it last existed: a red creature, though its card
/// in the graveyard is blue.
#[test]
fn rule_113_7a_protection_from_a_source_that_died() {
    let after = |filter: ObjectFilter| {
        let imp = creature_costing("Imp", "{U}", 1, 1, &[]).with_ability(Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        ));
        let red = CharacteristicChanges {
            set_colors: Some(vec![Color::Red]),
            ..Default::default()
        };
        let paint = instant(
            "Paint",
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(red),
            ),
        );
        let s = Scenario::new()
            .permanent(
                P0,
                creature("Knight", 2, 2, &[]).with_ability(Ability::ProtectionFrom(filter)),
            )
            .permanent(P1, imp)
            .card_in_hand(P0, paint)
            .card_in_hand(P0, murder())
            .build();
        let imp = vec![Target::Object(named(&s, P1, "Imp"))];
        let s = cast_named(&s, P0, "Paint", imp.clone());
        let s = cast_named(&s, P0, "Murder", imp);
        let knight = named(&s, P0, "Knight");
        let Some(Decision::TriggerTargets { .. }) = &s.pending else {
            return 0;
        };
        let s = settle(&choose_targets(&s, P1, vec![Target::Object(knight)]));
        s.object(knight).unwrap().damage
    };
    let color = |c: Color| ObjectFilter::creature().color(c);
    assert_eq!(after(color(Color::Red)), 0);
    assert_eq!(after(color(Color::Blue)), 1);
}
