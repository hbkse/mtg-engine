//! Marvel's Spider-Man (SPM) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// +1/+1 counters on a permanent (SPM blue tests).
fn spm_blue_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Passes until player 0 declares attackers, then attacks player 1 with
/// `attackers` (SPM blue tests).
fn spm_blue_attack(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Amazing Acrobatics: "Choose one or both": counter a spell and tap two
/// creatures, or only tap one creature.
#[test]
fn amazing_acrobatics_counters_and_taps() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, AMAZING_ACROBATICS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let card = s.find_in_hand(P0, &AMAZING_ACROBATICS).unwrap();
    let both = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(bolt),
                Target::Object(bear),
                Target::Object(angel),
            ])
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let both = resolve_top(&both);
    assert!(both.stack.is_empty(), "Bolt countered");
    assert_eq!(both.player(P1).life, 20);
    assert!(both.object(bear).unwrap().tapped);
    assert!(both.object(angel).unwrap().tapped);
    let one = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let one = resolve_top(&one);
    assert!(one.object(bear).unwrap().tapped);
    assert!(!one.object(angel).unwrap().tapped);
    assert_eq!(one.stack.len(), 1, "Bolt still on the stack");
}

/// Beetle, Legacy Criminal: exiled from the graveyard at sorcery speed, it
/// puts a +1/+1 counter on a creature, which gains flying.
#[test]
fn beetle_exiles_itself_from_the_graveyard_to_grow_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[BEETLE_LEGACY_CRIMINAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let beetle = s.find_in_graveyard(P0, &BEETLE_LEGACY_CRIMINAL).unwrap();
    let index = ability_index(&s, beetle, "Exile this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            beetle,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(spm_blue_plus(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Doc Ock's Henchmen: attacking, it connives; a nonland card discarded
/// puts a counter on it, a land doesn't.
#[test]
fn doc_ocks_henchmen_connive_when_attacking() {
    for (top, counters) in [(SERRA_ANGEL, 1), (ISLAND, 0)] {
        let s = Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[DOC_OCKS_HENCHMEN])
            .library(P0, std::slice::from_ref(&top))
            .build();
        let henchmen = s.find_on_battlefield(P0, &DOC_OCKS_HENCHMEN).unwrap();
        let s = resolve_top(&spm_blue_attack(&s, &[henchmen]));
        assert!(
            s.find_in_graveyard(P0, &top).is_some(),
            "drew and discarded"
        );
        assert_eq!(spm_blue_plus(&s, henchmen), counters);
    }
}

/// Mysterio's Phantasm: attacking, it mills a card.
#[test]
fn mysterios_phantasm_mills_when_attacking() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[MYSTERIOS_PHANTASM])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let phantasm = s.find_on_battlefield(P0, &MYSTERIOS_PHANTASM).unwrap();
    let s = resolve_top(&spm_blue_attack(&s, &[phantasm]));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(!s.object(phantasm).unwrap().tapped, "vigilance");
}

/// Oscorp Research Team: {6}{U}: draw two cards.
#[test]
fn oscorp_research_team_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[OSCORP_RESEARCH_TEAM])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let team = s.find_on_battlefield(P0, &OSCORP_RESEARCH_TEAM).unwrap();
    let index = ability_index(&s, team, "Draw two");
    let s = resolve_top(&activate(&s, P0, team, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Robotics Mastery: flash; entering, it makes two flying Robots; the
/// enchanted creature gets +2/+2.
#[test]
fn robotics_mastery_makes_robots_and_pumps() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ROBOTICS_MASTERY])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROBOTICS_MASTERY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    let robots: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Robot Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(robots.len(), 2);
    assert!(s.has_keyword(robots[0], Keyword::Flying));
}

/// School Daze: draw three, or counter a spell and draw one.
#[test]
fn school_daze_draws_or_counters() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SCHOOL_DAZE])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let homework = resolve_top(&cast_mode(
        &s,
        P0,
        &SCHOOL_DAZE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(homework.player(P0).hand.len(), 4);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SCHOOL_DAZE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Secret Identity: Conceal makes a creature a 1/1 Citizen with hexproof;
/// Reveal makes it a 3/4 Hero with flying and vigilance.
#[test]
fn secret_identity_conceals_or_reveals() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[SECRET_IDENTITY])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let conceal = resolve_top(&cast_mode(
        &s,
        P0,
        &SECRET_IDENTITY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    let c = conceal.characteristics(angel).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert_eq!(c.subtypes, vec!["Citizen".to_string()]);
    assert!(conceal.has_keyword(angel, Keyword::Hexproof));
    assert!(conceal.has_keyword(angel, Keyword::Flying), "keeps its own");
    let reveal = resolve_top(&cast_mode(
        &s,
        P0,
        &SECRET_IDENTITY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    let c = reveal.characteristics(angel).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(4)));
    assert_eq!(c.subtypes, vec!["Hero".to_string()]);
    assert!(reveal.has_keyword(angel, Keyword::Vigilance));
    assert!(!reveal.has_keyword(angel, Keyword::Hexproof));
}

/// Spider-Byte, Web Warden: entering, it returns up to one nonland
/// permanent to its owner's hand.
#[test]
fn spider_byte_bounces_up_to_one_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SPIDER_BYTE_WEB_WARDEN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_BYTE_WEB_WARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Spider-Man No More: the enchanted creature is a 1/1 Citizen with
/// defender and no other abilities.
#[test]
fn spider_man_no_more_makes_a_citizen() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &SPIDER_MAN_NO_MORE, P1, &SERRA_ANGEL)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(angel).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert_eq!(c.subtypes, vec!["Citizen".to_string()]);
    assert!(s.has_keyword(angel, Keyword::Defender));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Spider-Sense: counters a triggered ability (cast with web-slinging) or
/// an instant spell.
#[test]
fn spider_sense_counters_a_trigger_or_an_instant() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[RAFFINES_INFORMANT, SPIDER_SENSE, LIGHTNING_BOLT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let informant = resolve_top(&cast(
        &s,
        P0,
        &RAFFINES_INFORMANT,
        vec![],
        Payment::from_pool(),
    ));
    let trigger = informant.stack[0].ability_id.unwrap();
    let countered = resolve_top(&cast(
        &informant,
        P0,
        &SPIDER_SENSE,
        vec![Target::Object(trigger)],
        Payment {
            additional: vec![AdditionalCost::Return(bear)],
            alternative: Some(AlternativeCost::WebSlinging),
            ..Payment::from_pool()
        },
    ));
    assert!(countered.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(countered.stack.is_empty(), "trigger countered");
    assert!(countered.find_in_hand(P0, &ISLAND).is_none(), "no connive");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_SENSE,
        vec![Target::Object(bolt)],
        Payment {
            additional: vec![AdditionalCost::Return(bear)],
            alternative: Some(AlternativeCost::WebSlinging),
            ..Payment::from_pool()
        },
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Unstable Experiment: target player draws; up to one creature you
/// control connives (or none).
#[test]
fn unstable_experiment_draws_and_connives() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNSTABLE_EXPERIMENT])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let only_draw = resolve_top(&cast(
        &s,
        P0,
        &UNSTABLE_EXPERIMENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(only_draw.find_in_hand(P1, &ISLAND).is_some());
    assert!(only_draw.find_in_hand(P0, &SERRA_ANGEL).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSTABLE_EXPERIMENT,
        vec![Target::Player(P1), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(spm_blue_plus(&s, bear), 1);
}

/// Whoosh!: bounces a nonland permanent; kicked, it also draws a card.
#[test]
fn whoosh_bounces_and_draws_if_kicked() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WHOOSH])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &WHOOSH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(plain.find_in_hand(P0, &ISLAND).is_none());
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &WHOOSH,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    ));
    assert!(kicked.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(kicked.find_in_hand(P0, &ISLAND).is_some());
}

/// Chameleon, Master of Disguise: may enter as a copy of a creature you
/// control, keeping his name; declined, he's himself.
#[test]
fn chameleon_enters_as_a_copy_named_chameleon() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[CHAMELEON_MASTER_OF_DISGUISE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAMELEON_MASTER_OF_DISGUISE,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected an enter-as-copy decision, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![angel]);
    let copy = choose(&s, P0, vec![angel]);
    let c = copy.characteristics(object).unwrap();
    assert_eq!(c.name, "Chameleon, Master of Disguise");
    assert_eq!(copy.power(object), Some(4));
    assert!(copy.has_keyword(object, Keyword::Flying));
    let itself = choose(&s, P0, vec![]);
    assert_eq!(itself.power(object), Some(2));
    assert_eq!(itself.toughness(object), Some(3));
}

/// Chameleon: mayhem {2}{U} casts him from the graveyard the turn he was
/// discarded.
#[test]
fn chameleon_is_cast_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[CHAMELEON_MASTER_OF_DISGUISE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &CHAMELEON_MASTER_OF_DISGUISE).unwrap();
    let s = discard_for_life(&s, card);
    let card = s
        .find_in_graveyard(P0, &CHAMELEON_MASTER_OF_DISGUISE)
        .unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &CHAMELEON_MASTER_OF_DISGUISE)
            .is_some()
    );
}

/// Doc Ock, Sinister Scientist: base 8/8 with eight or more cards in your
/// graveyard (not seven); hexproof while you control another Villain.
#[test]
fn doc_ock_grows_with_the_graveyard_and_hides_behind_villains() {
    let s = Scenario::new()
        .battlefield(P0, &[DOC_OCK_SINISTER_SCIENTIST])
        .graveyard(P0, &[ISLAND; 7])
        .build();
    let ock = s
        .find_on_battlefield(P0, &DOC_OCK_SINISTER_SCIENTIST)
        .unwrap();
    assert_eq!((s.power(ock), s.toughness(ock)), (Some(4), Some(5)));
    assert!(!s.has_keyword(ock, Keyword::Hexproof));
    let s = Scenario::new()
        .graveyard(P0, &[ISLAND])
        .battlefield(P0, &[DOC_OCKS_HENCHMEN])
        .add_to(&s);
    assert_eq!((s.power(ock), s.toughness(ock)), (Some(8), Some(8)));
    assert!(s.has_keyword(ock, Keyword::Hexproof));
}

/// Flying Octobot: another Villain entering puts a +1/+1 counter on it,
/// only once each turn.
#[test]
fn flying_octobot_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FLYING_OCTOBOT])
        .hand(P0, &[DOC_OCKS_HENCHMEN, DOC_OCKS_HENCHMEN])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let octobot = s.find_on_battlefield(P0, &FLYING_OCTOBOT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOC_OCKS_HENCHMEN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(spm_blue_plus(&s, octobot), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOC_OCKS_HENCHMEN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(spm_blue_plus(&s, octobot), 1);
}

/// Impostor Syndrome: a nontoken creature dealing combat damage to a
/// player makes a nonlegendary token copy of it; a token doesn't.
#[test]
fn impostor_syndrome_copies_a_creature_that_connects() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[IMPOSTOR_SYNDROME, BEETLE_LEGACY_CRIMINAL])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ILLUSION_VILLAIN).unwrap(),
        )
        .build();
    let beetle = s.find_on_battlefield(P0, &BEETLE_LEGACY_CRIMINAL).unwrap();
    let illusion = s
        .find_on_battlefield_named(P0, "Illusion Villain Token")
        .unwrap();
    let s = spm_blue_attack(&s, &[beetle, illusion]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "only the nontoken creature");
    let s = resolve_top(&s);
    let beetles: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Beetle, Legacy Criminal")
        .map(|o| o.id)
        .collect();
    assert_eq!(beetles.len(), 2, "no legend rule: the copy isn't legendary");
    let copy = *beetles.iter().find(|id| **id != beetle).unwrap();
    assert!(!s.characteristics(copy).unwrap().is_legendary());
    assert!(s.has_keyword(copy, Keyword::Flying));
}

/// Mysterio, Master of Illusion: makes a 3/3 Illusion Villain for each
/// nontoken Villain you control (himself included), and exiles them when
/// he leaves.
#[test]
fn mysterio_makes_illusions_that_vanish_with_him() {
    let s = Scenario::new()
        .battlefield(P0, &[DOC_OCKS_HENCHMEN])
        .permanent(
            P0,
            cards::token(&cards::token_ids::ILLUSION_VILLAIN).unwrap(),
        )
        .hand(P0, &[MYSTERIO_MASTER_OF_ILLUSION, WHOOSH])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTERIO_MASTER_OF_ILLUSION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let illusions = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Illusion Villain Token")
            .count()
    };
    assert_eq!(illusions(&s), 3, "two new ones and the old one");
    let mysterio = s
        .find_on_battlefield(P0, &MYSTERIO_MASTER_OF_ILLUSION)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHOOSH,
        vec![Target::Object(mysterio)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MYSTERIO_MASTER_OF_ILLUSION).is_some());
    assert_eq!(illusions(&s), 1, "only the old one stays");
}

/// Norman Osborn: can't be blocked; connives when he deals combat damage
/// to a player.
#[test]
fn norman_osborn_is_unblockable_and_connives() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[NORMAN_OSBORN_GREEN_GOBLIN])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL])
        .build();
    let norman = s
        .find_on_battlefield(P0, &NORMAN_OSBORN_GREEN_GOBLIN)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = spm_blue_attack(&s, &[norman]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: norman
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked"
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(spm_blue_plus(&s, norman), 1);
}

/// Norman Osborn transforms into Green Goblin, whose graveyard cards have
/// mayhem equal to their mana cost, {2} cheaper from the graveyard.
#[test]
fn green_goblin_gives_mayhem_and_discounts_graveyard_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[NORMAN_OSBORN_GREEN_GOBLIN])
        .permanent(P0, discarder())
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let norman = s
        .find_on_battlefield(P0, &NORMAN_OSBORN_GREEN_GOBLIN)
        .unwrap();
    let index = ability_index(&s, norman, "Transform Norman");
    let s = resolve_top(&activate(&s, P0, norman, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, norman), "Green Goblin");
    assert!(s.has_keyword(norman, Keyword::Menace));
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = discard_for_life(&s, angel);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let mayhem = Payment {
        alternative: Some(AlternativeCost::Mayhem),
        ..Payment::from_pool()
    };
    let two_white = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    assert!(
        cast_from(&two_white, P0, angel, vec![], mayhem.clone()).is_err(),
        "{{3}}{{W}}{{W}} less {{2}} is {{1}}{{W}}{{W}}"
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], mayhem).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Hide on the Ceiling: exiles X artifacts and/or creatures, which return
/// under their owners' control at the beginning of the next end step.
#[test]
fn hide_on_the_ceiling_exiles_x_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, GOBLIN_FIREBOMB])
        .hand(P0, &[HIDE_ON_THE_CEILING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bomb = s.find_on_battlefield(P1, &GOBLIN_FIREBOMB).unwrap();
    let targets = vec![
        Target::Object(bear),
        Target::Object(angel),
        Target::Object(bomb),
    ];
    let card = s.find_in_hand(P0, &HIDE_ON_THE_CEILING).unwrap();
    let cast_with = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.clone())
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(2).is_err(), "exactly X targets");
    let s = resolve_top(&cast_with(3).unwrap());
    assert_eq!(s.exile.len(), 3);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &GOBLIN_FIREBOMB).is_some());
}

/// Hydro-Man, Fluid Felon: a blue spell pumps him while he's a creature;
/// at your end step he untaps and is a land tapping for {U} until your
/// next turn, when a blue spell no longer pumps him.
#[test]
fn hydro_man_pumps_then_becomes_a_land_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HYDRO_MAN_FLUID_FELON])
        .hand(P0, &[UNSTABLE_EXPERIMENT, UNSTABLE_EXPERIMENT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let hydro = s.find_on_battlefield(P0, &HYDRO_MAN_FLUID_FELON).unwrap();
    let s = cast(
        &s,
        P0,
        &UNSTABLE_EXPERIMENT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(hydro), Some(3));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let o = s.object(hydro).unwrap();
    assert!(!o.tapped, "untapped");
    let c = s.characteristics(hydro).unwrap();
    assert_eq!(c.types, vec![CardType::Land]);
    assert!(c.subtypes.is_empty());
    assert!(s.power(hydro).is_none(), "not a creature");
    let index = s
        .abilities_of(hydro)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("{T}: Add {U}");
    let tapped = activate(&s, P0, hydro, index, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Blue), 1);
    // Still a land during the opponent's turn: a blue spell cast then
    // doesn't pump him (the intervening if).
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let c = s.characteristics(hydro).unwrap();
    assert_eq!(c.types, vec![CardType::Land]);
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let s = cast(
        &s,
        P0,
        &UNSTABLE_EXPERIMENT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger while he's a land");
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(s.characteristics(hydro).unwrap().is_creature());
    assert_eq!(s.power(hydro), Some(2));
}

/// Lady Octopus: her first and second draws each turn put ingenuity
/// counters on her (not the third); tapping her casts an artifact with
/// mana value up to that many for free.
#[test]
fn lady_octopus_counts_draws_and_casts_artifacts_free() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[LADY_OCTOPUS_INSPIRED_INVENTOR, OSCORP_RESEARCH_TEAM])
        .hand(P0, &[GOBLIN_FIREBOMB, ISOCHRON_SCEPTER])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let lady = s
        .find_on_battlefield(P0, &LADY_OCTOPUS_INSPIRED_INVENTOR)
        .unwrap();
    let ingenuity = |s: &GameState| {
        s.object(lady)
            .unwrap()
            .counter(&CounterKind::Named("ingenuity".into()))
    };
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(ingenuity(&s), 1, "the first draw");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    // The tap ability: only the mana value 1 artifact can be cast.
    let tap = ability_index(&s, lady, "without paying");
    let tapped = resolve_top(&activate(&s, P0, lady, tap, vec![], Payment::default()).unwrap());
    let tapped = match &tapped.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 1, "only Goblin Firebomb");
            let c = candidates[0];
            choose(&tapped, P0, vec![c])
        }
        _ => tapped,
    };
    let bomb = tapped.find_in_hand(P0, &GOBLIN_FIREBOMB).unwrap();
    let cast = resolve_top(&cast_from(&tapped, P0, bomb, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GOBLIN_FIREBOMB).is_some());
    // The second draw counts, the third doesn't.
    let team = s.find_on_battlefield(P0, &OSCORP_RESEARCH_TEAM).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Blue, 7).add_to(&s);
    let draw = ability_index(&s, team, "Draw two");
    let s = resolve_top(&activate(&s, P0, team, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert_eq!(ingenuity(&s), 2);
}

/// Madame Web, Clairvoyant: Spider spells and noncreature spells may be
/// cast from the top of your library (other creatures may not); whenever
/// you attack, you may mill a card.
#[test]
fn madame_web_casts_from_the_top_and_mills_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[MADAME_WEB_CLAIRVOYANT])
        .library(P0, &[SPIDER_BYTE_WEB_WARDEN, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let byte = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, byte, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &SPIDER_BYTE_WEB_WARDEN).is_some());
    let bear = s.player(P0).library[0];
    let s2 = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    assert!(
        cast_from(&s2, P0, bear, vec![], Payment::from_pool()).is_err(),
        "not a Spider"
    );
    let bolt = Scenario::new()
        .library(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let top = bolt.player(P0).library[0];
    let web = Scenario::new()
        .battlefield(P0, &[MADAME_WEB_CLAIRVOYANT])
        .add_to(&bolt);
    assert!(
        cast_from(
            &web,
            P0,
            top,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Attacking: may mill.
    let s = Scenario::new().step(Step::BeginningOfCombat).add_to(&s);
    let madame = s.find_on_battlefield(P0, &MADAME_WEB_CLAIRVOYANT).unwrap();
    let s = resolve_top(&spm_blue_attack(&s, &[madame]));
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).graveyard.is_empty());
    let milled = option(&s, P0, 1);
    assert!(milled.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// The Clone Saga I: surveil 3 as it enters.
#[test]
fn the_clone_saga_surveils_three() {
    let s = Scenario::new()
        .hand(P0, &[THE_CLONE_SAGA])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_CLONE_SAGA,
        vec![],
        Payment::from_pool(),
    )));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked: cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 3);
    let s = choose(&s, P0, cards[..2].to_vec());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// The Clone Saga II: the next creature spell cast this turn is copied,
/// the copy not legendary.
#[test]
fn the_clone_saga_copies_the_next_creature_spell() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_CLONE_SAGA])
        .hand(P0, &[BEETLE_LEGACY_CRIMINAL])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    let s = cast(
        &s,
        P0,
        &BEETLE_LEGACY_CRIMINAL,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and the copy trigger");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let beetles: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Beetle, Legacy Criminal")
        .map(|o| o.id)
        .collect();
    assert_eq!(beetles.len(), 2);
    assert_eq!(
        beetles
            .iter()
            .filter(|b| s.characteristics(**b).unwrap().is_legendary())
            .count(),
        1
    );
}

/// The Clone Saga III: a creature with the chosen name dealing combat
/// damage to a player draws a card, after the Saga is gone; another name
/// doesn't.
#[test]
fn the_clone_saga_draws_for_the_chosen_name() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_CLONE_SAGA, BEAR_CUB, SERRA_ANGEL])
        .counters(P0, &THE_CLONE_SAGA, CounterKind::lore(), 1)
        .library(P0, &[ISLAND, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = name(&s, P0, "Bear Cub");
    assert!(s.find_on_battlefield(P0, &THE_CLONE_SAGA).is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear, angel], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "only the Bear");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}
