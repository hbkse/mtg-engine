//! Gaining another creature's activated abilities (Quicksilver Elemental):
//! linked abilities gained together are linked on the gaining object
//! (rule 607.5); spending mana "as though" it were any color (609.4b); and
//! "blocks this creature if able" (509.1c), with Sisters of Stone Death.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// Rules 607.2d / 201.5a / 702.16b: "Human creatures you control have
/// protection from creatures of the chosen type": the granted protection
/// reads the granter's as-enters choice, not the Human's own (an object
/// that made a choice of its own, here a Bear); a creature of the chosen
/// type can't block the Human, another can.
#[test]
fn a_granted_protection_from_the_granters_chosen_type() {
    let granter = CardDefinition::creature(
        OracleId::new("test-rider"),
        "Test Rider",
        "{0}",
        &["Knight"],
        3,
        3,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control().subtype("Human"),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::creature().chosen_type(),
        )),
    }));
    let human = CardDefinition::creature(
        OracleId::new("test-villager"),
        "Test Villager",
        "{0}",
        &["Human"],
        2,
        2,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType));
    let mut s = Scenario::new()
        .permanent(P0, granter)
        .permanent(P0, human)
        .battlefield(P1, &[RAGING_REDCAP, GRIZZLY_BEARS])
        .build();
    let rider = s.find_on_battlefield_named(P0, "Test Rider").unwrap();
    let villager = s.find_on_battlefield_named(P0, "Test Villager").unwrap();
    s.object_mut(rider).unwrap().chosen_creature_type = Some("Goblin".into());
    s.object_mut(villager).unwrap().chosen_creature_type = Some("Bear".into());
    let redcap = s.find_on_battlefield(P1, &RAGING_REDCAP).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[villager], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: villager,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(redcap).is_err(), "a Goblin can't block it");
    assert!(try_block(bears).is_ok(), "a Bear can");
}

fn blocks_after(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

#[test]
fn sisters_of_stone_death_target_creature_must_block_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SISTERS_OF_STONE_DEATH, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let sisters = s.find_on_battlefield(P0, &SISTERS_OF_STONE_DEATH).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = attack(&s, P0, &[sisters], P1);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sisters,
            0,
            vec![Target::Object(bear)],
            Payment::tap(&[forest]),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(
        none.is_err(),
        "rule 509.1c: it must block Sisters of Stone Death"
    );
}

#[test]
fn quicksilver_elemental_gains_a_linked_pair_linked_to_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[SISTERS_OF_STONE_DEATH, QUICKSILVER_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let sisters = s.find_on_battlefield(P0, &SISTERS_OF_STONE_DEATH).unwrap();
    let qs = s.find_on_battlefield(P0, &QUICKSILVER_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[sisters, qs], P1);
    let s = blocks_after(&s, &[(bear, sisters), (lions, qs)]);
    // Mana empties between steps: add it again for the declare blockers step.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    // Quicksilver gains the Sisters' three activated abilities.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            qs,
            0,
            vec![Target::Object(sisters)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // The Sisters exile the Bear Cub blocking them, with the Sisters.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sisters,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Quicksilver's gained exile ability: "blocking or blocked by" it, paid
    // with blue as though it were black and green (609.4b).
    let s = resolve_top(
        &activate(
            &s,
            P0,
            qs,
            3,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SAVANNAH_LIONS);
    // Rule 607.5: its gained return ability finds only what it exiled.
    let s = resolve_top(&activate(&s, P0, qs, 4, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    exiled(&s, &BEAR_CUB);
}

/// Rules 201.5a / 608.2h: "[granting object]'s controller" in a granted
/// ability is that object's controller, as it last existed once it has left
/// the battlefield: Hold for Ransom destroyed in response still has its
/// controller draw (there's nothing left to sacrifice).
#[test]
fn the_granting_objects_controller_as_it_last_existed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &HOLD_FOR_RANSOM, P1, &BEAR_CUB)
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::Colorless, 7)
        .mana(P1, ManaType::White, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &HOLD_FOR_RANSOM).unwrap();
    let index = ability_index(&s, bear, "Hold for Ransom's controller");
    let s = activate(
        &s,
        P1,
        bear,
        index,
        vec![],
        Payment {
            pool: Some((0..7).collect()),
            ..Payment::default()
        },
    )
    .unwrap();
    let disenchant = s.find_in_hand(P1, &DISENCHANT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            disenchant,
            vec![Target::Object(aura)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &HOLD_FOR_RANSOM).is_some());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Rules 611.2c / 613.1f / 702.16a: "creatures you control gain [flying,
/// landwalk, protection, vigilance] until end of turn if a creature you
/// control has it": the abilities are those the creatures have as the
/// effect begins, every landwalk and protection ability included, and the
/// creatures keep them when the creature that had one leaves (Concerted
/// Effort's rulings); other abilities aren't shared.
#[test]
fn rule_611_2c_gaining_the_abilities_other_objects_have_now() {
    let you = || ObjectFilter::creature().you_control();
    let share = CardDefinition::sorcery(OracleId::new("test-share"), "Share", "{0}").spell(
        vec![],
        Effect::Continuous {
            what: Objects::Matching(you()),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_abilities_of: Some(mtg_engine::effect::AbilitiesOf {
                    from: you(),
                    keywords: vec![Keyword::Flying, Keyword::Vigilance],
                    landwalk: true,
                    protection: true,
                }),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let red = Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red));
    let flier =
        CardDefinition::creature(OracleId::new("test-flier"), "Flier", "{0}", &["Bird"], 1, 1)
            .with_keywords(&[Keyword::Flying])
            .with_ability(red.clone());
    let walker = CardDefinition::creature(
        OracleId::new("test-walker"),
        "Walker",
        "{0}",
        &["Fish"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Islandwalk, Keyword::Deathtouch]);
    let plain =
        CardDefinition::creature(OracleId::new("test-plain"), "Plain", "{0}", &["Bear"], 2, 2);
    let s = Scenario::new()
        .permanent(P0, flier)
        .permanent(P0, walker)
        .permanent(P0, plain)
        .card_in_hand(P0, share)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Share").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let plain = s.find_on_battlefield_named(P0, "Plain").unwrap();
    let flier = s.find_on_battlefield_named(P0, "Flier").unwrap();
    // The flier leaves: the others keep what it gave.
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            kill,
            vec![Target::Object(flier)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(plain, Keyword::Flying));
    assert!(s.has_keyword(plain, Keyword::Islandwalk));
    assert!(!s.has_keyword(plain, Keyword::Deathtouch), "not listed");
    assert!(
        !s.has_keyword(plain, Keyword::Vigilance),
        "no creature had it"
    );
    assert!(s.characteristics(plain).unwrap().abilities.contains(&red));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(plain, Keyword::Flying), "until end of turn");
}

/// Rules 113.10b / 613.1f: "loses '[ability]'" removes every instance of
/// that ability, printed or given by another effect, and nothing else, until
/// the effect ends; one gained later stays (613.7).
#[test]
fn rule_113_10b_losing_a_quoted_ability() {
    let growl = Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(1))
        .with_text("At the beginning of your upkeep, you gain 1 life.");
    let howl = Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(2))
        .with_text("At the beginning of your upkeep, you gain 2 life.");
    let beast = CardDefinition::creature(
        OracleId::new("test-beast"),
        "Beast",
        "{0}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(growl.clone())
    .with_ability(howl.clone());
    let spell = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .permanent(P0, beast)
        .card_in_hand(
            P0,
            spell(
                "Give",
                Effect::gain_ability(Objects::Target(0), growl.clone()),
            ),
        )
        .card_in_hand(
            P0,
            spell(
                "Again",
                Effect::gain_ability(Objects::Target(0), growl.clone()),
            ),
        )
        .card_in_hand(
            P0,
            spell(
                "Hush",
                Effect::lose_ability(Objects::Target(0), growl.clone()),
            ),
        )
        .build();
    let beast = s.find_on_battlefield_named(P0, "Beast").unwrap();
    let has = |s: &GameState, a: &Ability| s.abilities_of(beast).iter().filter(|b| *b == a).count();
    let cast = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(
            &cast_from(s, P0, card, vec![Target::Object(beast)], Payment::default()).unwrap(),
        )
    };
    let s = cast(&s, "Give");
    assert_eq!(has(&s, &growl), 2);
    let s = cast(&s, "Hush");
    assert_eq!((has(&s, &growl), has(&s, &howl)), (0, 1));
    let s = cast(&s, "Again");
    assert_eq!(has(&s, &growl), 1, "gained after the effect began");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!((has(&s, &growl), has(&s, &howl)), (1, 1), "its own is back");
}

/// Rules 113.10b / 702.16h: "loses protection from black" takes every
/// protection from black, one of "protection from each color" included, and
/// leaves its other protections.
#[test]
fn losing_protection_from_a_color() {
    let from = |f: fn(ObjectFilter) -> ObjectFilter| {
        Ability::ProtectionFrom(f(ObjectFilter::in_zone(FilterZone::Any)))
    };
    let each = from(|f| Color::ALL.into_iter().fold(f, ObjectFilter::color));
    let poke = |name: &str, color: &str| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, color).spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let strip = CardDefinition::artifact(OracleId::new("test-strip"), "Strip", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::lose_protection_from(Objects::Target(0), Color::Black),
        ),
    );
    let its_colors = from(|f| f.shares(SharedQuality::Color, ObjectFilter::attached_self()));
    // What it has, and whether black and red spells can target it once it
    // has lost protection from black.
    for (abilities, black, red) in [
        (vec![from(|f| f.color(Color::Black))], true, true),
        (
            vec![
                from(|f| f.color(Color::Black)),
                from(|f| f.color(Color::Red)),
            ],
            true,
            false,
        ),
        (vec![each], true, false),
        (vec![its_colors], true, false),
        (vec![from(|f| f.with_type(CardType::Instant))], false, false),
    ] {
        let mut guarded = CardDefinition::creature(
            OracleId::new("test-guarded"),
            "Guarded",
            "{B}{R}",
            &["Knight"],
            2,
            2,
        );
        for a in abilities {
            guarded = guarded.with_ability(a);
        }
        let s = Scenario::new()
            .permanent(P0, guarded)
            .permanent(P0, strip.clone())
            .card_in_hand(P0, poke("Black", "{B}"))
            .card_in_hand(P0, poke("Red", "{R}"))
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let guarded = s.find_on_battlefield_named(P0, "Guarded").unwrap();
        let to = || vec![Target::Object(guarded)];
        let can = |s: &GameState, name: &str| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            cast_from(s, P0, card, to(), Payment::from_pool()).is_ok()
        };
        assert!(!can(&s, "Black"));
        let strip = s.find_on_battlefield_named(P0, "Strip").unwrap();
        let s = resolve_top(&activate(&s, P0, strip, 0, to(), Payment::default()).unwrap());
        assert_eq!((can(&s, "Black"), can(&s, "Red")), (black, red));
    }
}

/// Rules 702.11e / 613.1f: "hexproof from [quality]" is a hexproof ability,
/// so "creatures you control gain hexproof if a creature card has it" gives
/// that variant, as it is.
#[test]
fn rule_702_11e_a_shared_hexproof_from_a_quality_keeps_its_quality() {
    let from_white =
        || Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::White));
    let has = CardDefinition::creature(OracleId::new("test-has"), "Has", "{0}", &[], 1, 1)
        .with_ability(from_white());
    let share = CardDefinition::sorcery(OracleId::new("test-share"), "Share", "{0}").spell(
        vec![],
        Effect::Continuous {
            what: Objects::Matching(ObjectFilter::creature().you_control()),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_abilities_of: Some(mtg_engine::effect::AbilitiesOf {
                    from: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    keywords: vec![Keyword::Hexproof],
                    landwalk: false,
                    protection: false,
                }),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, has)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, share)
        .build();
    let card = s.find_in_hand_named(P0, "Share").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.abilities_of(bears).contains(&from_white()));
}

/// Rules 113.10b / 702.16 / 702.21: "permanents your opponents control lose
/// ... protection ... and ward": every protection ability, whatever it's
/// from, and ward, whatever it costs; other abilities stay.
#[test]
fn rule_113_10b_losing_protection_and_ward() {
    use mtg_engine::ability::KeywordAbility;
    let red = Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red));
    let guarded =
        CardDefinition::creature(OracleId::new("test-guarded"), "Guarded", "{0}", &[], 1, 1)
            .with_keywords(&[Keyword::Flying])
            .with_ability(red.clone())
            .with_ability(Ability::ward("{2}", 0));
    assert!(KeywordAbility::Ward.is(&Ability::ward("{2}", 0)));
    assert!(KeywordAbility::Protection.is(&red));
    assert!(!KeywordAbility::Ward.is(&red));
    let strip = CardDefinition::sorcery(OracleId::new("test-strip"), "Strip", "{0}").spell(
        vec![],
        Effect::Continuous {
            what: Objects::Matching(ObjectFilter::permanent().opponent_controls()),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_keyword_abilities: vec![KeywordAbility::Protection, KeywordAbility::Ward],
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .permanent(P1, guarded)
        .card_in_hand(P0, strip)
        .build();
    let card = s.find_in_hand_named(P0, "Strip").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let guarded = s.find_on_battlefield_named(P1, "Guarded").unwrap();
    assert_eq!(
        s.abilities_of(guarded),
        vec![Ability::Keyword(Keyword::Flying)]
    );
}

/// `s` after a spell with `effect` that `P0` casts has resolved, and
/// everything it triggered.
fn happens(s: &GameState, effect: Effect) -> GameState {
    let card =
        CardDefinition::instant(OracleId::new("test-now"), "Now", "{0}").spell(vec![], effect);
    let s = Scenario::new().card_in_hand(P0, card).add_to(s);
    let card = s.find_in_hand_named(P0, "Now").unwrap();
    resolve_stack(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
}

/// "[Name]": "Creatures you control have '[ability]'."
fn granting(name: &str, ability: Ability) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(ability),
        }),
    )
}

fn destroy(s: &GameState, name: &str) -> GameState {
    let filter = ObjectFilter::permanent().named(name);
    happens(s, Effect::Destroy(Objects::Matching(filter)))
}

/// Taps and untaps every creature.
fn tapped_again(s: &GameState) -> GameState {
    let all = || Objects::Matching(ObjectFilter::creature());
    happens(&happens(s, Effect::Tap(all())), Effect::Untap(all()))
}

fn gains_when_tapped(life: i32) -> Ability {
    Ability::triggered(
        Trigger::becomes_tapped(ObjectFilter::attached_self()),
        vec![],
        Effect::gain_life(life),
    )
}

/// Rules 603.2h, 613.1f: "this ability triggers only once each turn" (or
/// "only once") is about that ability: another the creature had going away
/// doesn't make it one that hasn't triggered, nor one that hasn't one that
/// has, and a new one, or another copy, is an ability of its own.
#[test]
fn a_granted_trigger_is_limited_by_what_granted_it() {
    let limits: [fn(Ability) -> Ability; 2] = [
        Ability::triggers_only_once_each_turn,
        Ability::triggers_only_once,
    ];
    for limited in limits {
        let grants = |name: &str, life| granting(name, limited(gains_when_tapped(life)));
        let s = Scenario::new()
            .permanent(P0, granting("Plain", Ability::Keyword(Keyword::Flying)))
            .permanent(P0, grants("One", 1))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let life = |s: &GameState| s.player(P0).life;
        let s = tapped_again(&s);
        assert_eq!(life(&s), 21);
        // The one before it in the list goes away: it has still triggered.
        let s = tapped_again(&destroy(&s, "Plain"));
        assert_eq!(life(&s), 21, "it triggered already");
        // One more, granted after it, is another ability; so is one in the
        // place of the first.
        let s = tapped_again(&Scenario::new().permanent(P0, grants("Ten", 10)).add_to(&s));
        assert_eq!(life(&s), 31, "a second one");
        let s = tapped_again(&destroy(&s, "One"));
        assert_eq!(life(&s), 31, "the second one triggered");
        let s = tapped_again(&Scenario::new().permanent(P0, grants("One", 1)).add_to(&s));
        assert_eq!(life(&s), 32, "a new one");
        assert_eq!(life(&tapped_again(&s)), 32);
    }
}

/// Rule 603.2h: abilities one resolving effect gives, each time, are
/// abilities of their own.
#[test]
fn a_trigger_an_effect_gives_again_is_a_new_ability() {
    let gain = || {
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::creature()),
            gains_when_tapped(1).triggers_only_once_each_turn(),
        )
    };
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let s = tapped_again(&happens(&s, gain()));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(tapped_again(&s).player(P0).life, 21);
    let s = tapped_again(&happens(&s, gain()));
    assert_eq!(s.player(P0).life, 22, "only the new one");
}

/// Rule 602.5b: "Activate only once each turn" (and "activate only once",
/// 702.177a) is about that ability too.
#[test]
fn a_granted_activated_ability_is_limited_by_what_granted_it() {
    let kinds: [fn(i32) -> Ability; 2] = [
        |life| {
            Ability::activated(vec![zero_cost()], vec![], Effect::gain_life(life))
                .activate_only_once_each_turn()
        },
        |life| Ability::exhaust(vec![zero_cost()], vec![], Effect::gain_life(life), false),
    ];
    for kind in kinds {
        let s = Scenario::new()
            .permanent(P0, granting("Plain", Ability::Keyword(Keyword::Flying)))
            .permanent(P0, granting("One", kind(1)))
            .permanent(P0, granting("Ten", kind(10)))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        // The abilities that can be activated, by the life each gives.
        let can = |s: &GameState| -> Vec<(usize, i32)> {
            (0..s.ability_list(bears).len())
                .filter_map(|i| {
                    let t = activate(s, P0, bears, i, vec![], Payment::default()).ok()?;
                    Some((i, resolve_stack(&t).player(P0).life - s.player(P0).life))
                })
                .collect()
        };
        let lives = |s: &GameState| can(s).into_iter().map(|(_, l)| l).collect::<Vec<_>>();
        assert_eq!(lives(&s), [1, 10]);
        let first = can(&s)[0].0;
        let s = resolve_stack(&activate(&s, P0, bears, first, vec![], Payment::default()).unwrap());
        assert_eq!(lives(&s), [10]);
        assert_eq!(lives(&destroy(&s, "Plain")), [10]);
        let s = destroy(&s, "One");
        assert_eq!(lives(&s), [10]);
        let s = Scenario::new()
            .permanent(P0, granting("One", kind(1)))
            .add_to(&s);
        assert_eq!(lives(&s), [10, 1], "a new one");
    }
}

/// Rule 603.2h: "do this only once each turn" and counting how often "this
/// ability" has resolved this turn follow the ability as well.
#[test]
fn a_granted_ability_done_once_is_that_ability() {
    let once = |life| {
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::gain_life(life),
                ])),
            },
        )
        .do_only_once_each_turn()
    };
    // Does it if asked: whether it was asked, and the state after.
    let tapped = |s: &GameState| {
        let all = || Objects::Matching(ObjectFilter::creature());
        let card = CardDefinition::instant(OracleId::new("test-twist"), "Twist", "{0}").spell(
            vec![],
            Effect::seq(vec![Effect::Tap(all()), Effect::Untap(all())]),
        );
        let s = Scenario::new().card_in_hand(P0, card).add_to(s);
        let card = s.find_in_hand_named(P0, "Twist").unwrap();
        let mut s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match s.pending {
                Some(_) => option(&s, P0, 1),
                None => resolve_top(&s),
            };
        }
        s
    };
    let s = Scenario::new()
        .permanent(P0, granting("Plain", Ability::Keyword(Keyword::Flying)))
        .permanent(P0, granting("One", once(1)))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = tapped(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = tapped(&destroy(&s, "Plain"));
    assert_eq!(s.player(P0).life, 21, "done already");
    let s = destroy(&s, "One");
    let s = tapped(
        &Scenario::new()
            .permanent(P0, granting("One", once(1)))
            .add_to(&s),
    );
    assert_eq!(s.player(P0).life, 22, "a new ability");
}

fn zero_cost() -> Cost {
    Cost::Mana(ManaCost::parse("{0}").unwrap())
}

/// Rules 603.2h / 602.5b / 400.7: "triggers only twice each turn" and
/// "activate only once each turn" count each granted ability: the one a new
/// object grants is another ability.
#[test]
fn limits_each_turn_count_the_ability_of_each_granter() {
    let grant = |ability: Ability| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(ability),
        })
    };
    let granter = CardDefinition::enchantment(OracleId::new("test-lens"), "Lens", "{0}")
        .with_ability(grant(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::gain_life(1),
            )
            .triggers_only_times_each_turn(2),
        ))
        .with_ability(grant(
            Ability::activated(vec![], vec![], Effect::gain_life(10))
                .activate_only_once_each_turn(),
        ));
    let to_hand = Effect::ReturnToHand(Objects::Target(0));
    let wand = CardDefinition::artifact(OracleId::new("test-wand"), "Wand", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        ))
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::permanent()],
            to_hand,
        ));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, granter)
        .permanent(P0, wand)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wand = s.find_on_battlefield_named(P0, "Wand").unwrap();
    let cast = |s: &GameState, i: usize, target: ObjectId| {
        let target = vec![Target::Object(target)];
        resolve_stack(&activate(s, P0, wand, i, target, Payment::default()).unwrap())
    };
    let gain = |s: &GameState| {
        let abilities = s.characteristics(bears).unwrap().abilities;
        let i = abilities
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        activate(s, P0, bears, i, vec![], Payment::default())
    };
    let s = (0..3).fold(s, |s, _| cast(&s, 0, bears));
    assert_eq!(s.player(P0).life, 22, "twice");
    let s = resolve_stack(&gain(&s).unwrap());
    assert!(gain(&s).is_err(), "once");
    let s = cast(&s, 1, s.find_on_battlefield_named(P0, "Lens").unwrap());
    let lens = s.find_in_hand_named(P0, "Lens").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, lens, vec![], Payment::default()).unwrap());
    let s = (0..3).fold(s, |s, _| cast(&s, 0, bears));
    assert_eq!(s.player(P0).life, 34, "twice more");
    let s = resolve_stack(&gain(&s).unwrap());
    assert_eq!(s.player(P0).life, 44);
}

/// Rules 602.1a / 609.4b: "gains all activated abilities of target creature.
/// You may spend blue mana as though it were mana of any color to activate
/// those abilities": a keyword that's an activated ability (station) is
/// gained too; blue pays for the gained ones, not for its own.
#[test]
fn rule_609_4b_one_color_as_any_color_for_the_gained_abilities() {
    let gadget = |name: &str, id: &'static str| {
        CardDefinition::creature(OracleId::new(id), name, "{0}", &["Horror"], 1, 1)
    };
    let gain = |c: &str, life| {
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(c).unwrap())],
            vec![],
            Effect::gain_life(life),
        )
    };
    let learner = gadget("Learner", "test-learner")
        .with_ability(gain("{R}", 1))
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::GainActivatedAbilities {
                what: Objects::This,
                from: Objects::Target(0),
                any_color_from: Some(Color::Blue),
            },
        ));
    let teacher = gadget("Teacher", "test-teacher")
        .with_ability(gain("{G}", 5))
        .with_ability(Ability::station());
    let s = Scenario::new()
        .permanent(P0, learner)
        .permanent(P1, teacher)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let learner = s.find_on_battlefield_named(P0, "Learner").unwrap();
    let teacher = s.find_on_battlefield_named(P1, "Teacher").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            learner,
            1,
            vec![Target::Object(teacher)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        activate(&s, P0, learner, 0, vec![], Payment::from_pool()).is_err(),
        "its own ability costs red"
    );
    let gained = resolve_top(&activate(&s, P0, learner, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(gained.player(P0).life, 25);
    assert_eq!(s.abilities_of(learner).len(), 4, "station is gained too");
    // Black isn't blue.
    let mut black = s.clone();
    black.player_mut(P0).mana_pool = ManaPool::default();
    let black = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&black);
    assert!(activate(&black, P0, learner, 2, vec![], Payment::from_pool()).is_err());
}
