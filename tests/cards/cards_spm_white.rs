//! Marvel's Spider-Man (SPM) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Flash Thompson, Spider-Fan: "When Flash Thompson enters, choose one or
/// both — Tap target creature. / Untap target creature." (rule 700.2d)
#[test]
fn flash_thompson_taps_and_or_untaps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[FLASH_THOMPSON_SPIDER_FAN])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Flash: cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLASH_THOMPSON_SPIDER_FAN,
        vec![],
        Payment::tap(&plains),
    ));
    let Some(Decision::TriggerMode { choose_none, .. }) = s.pending.clone() else {
        panic!("expected the mode choice, got {:?}", s.pending);
    };
    assert_eq!(choose_none, None, "at least one");
    // Both: tap the Angel, untap the Bear.
    let s = option(&option(&s, P0, 0), P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(angel), Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.object(bear).unwrap().tapped);
}

/// Silver Sable puts a +1/+1 counter on another target creature as she
/// enters; attacking, she gives target modified creature you control
/// lifelink (rule 700.9: a counter makes it modified).
#[test]
fn silver_sable_counters_then_gives_a_modified_creature_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[SILVER_SABLE_MERCENARY_LEADER])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILVER_SABLE_MERCENARY_LEADER,
        vec![],
        Payment::from_pool(),
    ));
    let sable = s
        .find_on_battlefield(P0, &SILVER_SABLE_MERCENARY_LEADER)
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(sable)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another target creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));

    // Next turn she attacks (no longer summoning sick).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[SILVER_SABLE_MERCENARY_LEADER, BEAR_CUB, SAVANNAH_LIONS],
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let sable = s
        .find_on_battlefield(P0, &SILVER_SABLE_MERCENARY_LEADER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[sable], P1);
    let unmodified = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(lions)],
        },
        &ApplyFlags::NONE,
    );
    assert!(unmodified.is_err(), "the Lions aren't modified");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

/// Anti-Venom: cast, he returns a creature card from your graveyard; damage
/// that would be dealt to him is prevented and becomes +1/+1 counters.
#[test]
fn anti_venom_returns_a_creature_and_turns_damage_into_counters() {
    let s = Scenario::new()
        .hand(P0, &[ANTI_VENOM_HORRIFYING_HEALER, LIGHTNING_BOLT])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANTI_VENOM_HORRIFYING_HEALER,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let venom = s
        .find_on_battlefield(P0, &ANTI_VENOM_HORRIFYING_HEALER)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(venom)],
        Payment::from_pool(),
    ));
    let o = s.object(venom).unwrap();
    assert_eq!(o.damage, 0, "prevented");
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 3);
    assert_eq!((s.power(venom), s.toughness(venom)), (Some(8), Some(8)));
}

/// Anti-Venom's enters ability triggers only if he was cast.
#[test]
fn anti_venom_put_onto_the_battlefield_returns_nothing() {
    let reanimate = CardDefinition::sorcery(OracleId::new("test-raise"), "Test Raise", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        );
    let s = Scenario::new()
        .graveyard(P0, &[ANTI_VENOM_HORRIFYING_HEALER, SERRA_ANGEL])
        .card_in_hand(P0, reanimate)
        .build();
    let venom = s
        .find_in_graveyard(P0, &ANTI_VENOM_HORRIFYING_HEALER)
        .unwrap();
    let card = s.find_in_hand_named(P0, "Test Raise").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(venom)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &ANTI_VENOM_HORRIFYING_HEALER)
            .is_some()
    );
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// +1/+1 counters on a permanent (SPM white tests).
fn spm_white_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Web-slinging paid with Plains, returning `returned` (SPM white tests).
fn spm_white_web_slinging(s: &GameState, returned: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Return(returned)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    }
}

/// Arachne: web-slinging {W}; as she enters her controller looks at an
/// opponent's hand and chooses a card type other than creature; spells of
/// that type cost {1} more.
#[test]
fn arachne_web_slings_and_taxes_the_chosen_card_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[ARACHNE_PSIONIC_WEAVER, LIGHTNING_BOLT])
        .hand(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let arachne = s.find_in_hand(P0, &ARACHNE_PSIONIC_WEAVER).unwrap();
    let s = cast_from(&s, P0, arachne, vec![], spm_white_web_slinging(&s, bear)).unwrap();
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some(), "the Bear returned");
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Creature".into()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "other than creature"
    );
    let s = name(&s, P0, "Instant");
    assert!(s.find_on_battlefield(P0, &ARACHNE_PSIONIC_WEAVER).is_some());
    let with_one = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    assert!(
        try_cast(
            &with_one,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "Bolt costs {{1}} more"
    );
    let with_two = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    assert!(
        try_cast(
            &with_two,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Aunt May: another creature entering gains 1 life; a Spider also gets a
/// +1/+1 counter.
#[test]
fn aunt_may_gains_life_and_counters_spiders() {
    let s = Scenario::new()
        .battlefield(P0, &[AUNT_MAY])
        .hand(P0, &[BEAR_CUB, SPIDER_MAN_WEB_SLINGER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let life = s.player(P0).life;
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.player(P0).life, life + 1);
    assert_eq!(spm_white_plus(&s, bear), 0, "not a Spider");
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPIDER_MAN_WEB_SLINGER,
        vec![],
        Payment::from_pool(),
    )));
    let spidey = s.find_on_battlefield(P0, &SPIDER_MAN_WEB_SLINGER).unwrap();
    assert_eq!(s.player(P0).life, life + 2);
    assert_eq!(spm_white_plus(&s, spidey), 1);
    assert_eq!(s.power(spidey), Some(4));
}

/// City Pigeon leaving the battlefield makes a Food.
#[test]
fn city_pigeon_leaves_a_food() {
    let s = Scenario::new()
        .battlefield(P0, &[CITY_PIGEON])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pigeon = s.find_on_battlefield(P0, &CITY_PIGEON).unwrap();
    assert!(s.has_keyword(pigeon, Keyword::Flying));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pigeon)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &CITY_PIGEON).is_some());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Daily Bugle Reporters, first mode: a +1/+1 counter on each of up to two
/// target creatures.
#[test]
fn daily_bugle_reporters_puff_piece() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DAILY_BUGLE_REPORTERS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAILY_BUGLE_REPORTERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(spm_white_plus(&s, bear), 1);
    assert_eq!(spm_white_plus(&s, lions), 1);
}

/// Daily Bugle Reporters, second mode: a creature card with mana value 2 or
/// less comes back from your graveyard; a bigger one can't be chosen.
#[test]
fn daily_bugle_reporters_investigative_journalism() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[DAILY_BUGLE_REPORTERS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAILY_BUGLE_REPORTERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Angel's mana value is 5"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Friendly Neighborhood makes three Citizens; the enchanted land gets
/// "{1}, {T}: Target creature gets +1/+1 for each creature you control".
#[test]
fn friendly_neighborhood_makes_citizens_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, BEAR_CUB])
        .hand(P0, &[FRIENDLY_NEIGHBORHOOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRIENDLY_NEIGHBORHOOD,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let citizens = s
        .permanents()
        .filter(|o| o.card.name == "Human Citizen Token")
        .count();
    assert_eq!(citizens, 3);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let i = ability_index(&s, plains, "Target creature gets +1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            plains,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Four creatures: the Bear and three Citizens.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    assert!(s.object(plains).unwrap().tapped);
}

/// Origin of Spider-Man: I makes a Spider; II a +1/+1 counter and "legendary
/// Spider Hero in addition"; III double strike.
#[test]
fn origin_of_spider_man_chapters() {
    let s = Scenario::new()
        .hand(P0, &[ORIGIN_OF_SPIDER_MAN])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ORIGIN_OF_SPIDER_MAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.find_on_battlefield_named(P0, "Spider Token").is_some(),
        "chapter I"
    );

    let mut g = Game::from(
        Scenario::new()
            .turn(3)
            .battlefield(P0, &[ORIGIN_OF_SPIDER_MAN, BEAR_CUB])
            .unknown_library(P0, 3)
            .step(Step::Draw),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    g.pass();
    g.pass();
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();
    assert_eq!(spm_white_plus(&g.s, bear), 1);
    let chars = g.s.characteristics(bear).unwrap();
    assert!(chars.supertypes.contains(&Supertype::Legendary));
    assert!(chars.has_subtype("Spider") && chars.has_subtype("Hero"));
    assert!(chars.has_subtype("Bear"), "in addition to its other types");

    let mut g = Game::from(
        Scenario::new()
            .turn(3)
            .battlefield(P0, &[ORIGIN_OF_SPIDER_MAN, BEAR_CUB])
            .counters(P0, &ORIGIN_OF_SPIDER_MAN, CounterKind::lore(), 1)
            .unknown_library(P0, 3)
            .step(Step::Draw),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    g.pass();
    g.pass();
    g.s = choose_targets(&g.s, P0, vec![Target::Object(bear)]);
    g.resolve_top();
    assert!(g.s.has_keyword(bear, Keyword::DoubleStrike));
}

/// Peter Parker makes a Spider as he enters and transforms into Amazing
/// Spider-Man, whose legendary colored spells have web-slinging {G}{W}{U}.
#[test]
fn peter_parker_makes_a_spider_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[PETER_PARKER_AMAZING_SPIDER_MAN])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PETER_PARKER_AMAZING_SPIDER_MAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield_named(P0, "Spider Token").is_some());

    let s = Scenario::new()
        .battlefield(P0, &[PETER_PARKER_AMAZING_SPIDER_MAN])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let peter = s
        .find_on_battlefield(P0, &PETER_PARKER_AMAZING_SPIDER_MAN)
        .unwrap();
    let i = ability_index(&s, peter, "Transform Peter Parker");
    let s = resolve_top(&activate(&s, P0, peter, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, peter), "Amazing Spider-Man");
    assert_eq!(s.power(peter), Some(4));
    assert!(s.has_keyword(peter, Keyword::Vigilance) && s.has_keyword(peter, Keyword::Reach));
}

/// Amazing Spider-Man: a legendary spell that's one or more colors has
/// web-slinging {G}{W}{U}; a nonlegendary one doesn't.
#[test]
fn amazing_spider_man_grants_web_slinging_to_legendary_spells() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[PETER_PARKER_AMAZING_SPIDER_MAN])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[STARLING_AERIAL_ALLY, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let web = |_: &GameState| Payment {
        additional: vec![AdditionalCost::Return(bear)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::from_pool()
    };
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(cast_from(&s, P0, angel, vec![], web(&s)).is_err());
    let starling = s.find_in_hand(P0, &STARLING_AERIAL_ALLY).unwrap();
    let s = cast_from(&s, P0, starling, vec![], web(&s)).unwrap();
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.stack.len(), 1);
}

/// Rent Is Due: at your end step, tap two untapped creatures and/or
/// Treasures to draw; otherwise sacrifice it.
#[test]
fn rent_is_due_taps_two_to_draw() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[RENT_IS_DUE, BEAR_CUB, SAVANNAH_LIONS])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .unknown_library(P0, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    // Pay: tap the Bear and the Treasure.
    let paid = option(&s, P0, 0);
    let paid = choose(&paid, P0, vec![bear, treasure]);
    assert!(paid.object(bear).unwrap().tapped && paid.object(treasure).unwrap().tapped);
    assert!(!paid.object(lions).unwrap().tapped);
    assert_eq!(paid.player(P0).hand.len(), hand + 1);
    assert!(paid.find_on_battlefield(P0, &RENT_IS_DUE).is_some());
    // Decline: sacrifice it.
    let declined = option(&s, P0, 1);
    assert!(declined.find_in_graveyard(P0, &RENT_IS_DUE).is_some());
    assert!(!declined.object(bear).unwrap().tapped);
}

/// Rent Is Due with fewer than two untapped creatures or Treasures: it's
/// sacrificed.
#[test]
fn rent_is_due_without_two_to_tap_is_sacrificed() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[RENT_IS_DUE, BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &RENT_IS_DUE).is_some());
}

/// Selfless Police Captain enters with a +1/+1 counter and hands its
/// counters to target creature you control as it leaves.
#[test]
fn selfless_police_captain_passes_its_counters_on() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SELFLESS_POLICE_CAPTAIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELFLESS_POLICE_CAPTAIN,
        vec![],
        Payment::from_pool(),
    ));
    let captain = s.find_on_battlefield(P0, &SELFLESS_POLICE_CAPTAIN).unwrap();
    assert_eq!(spm_white_plus(&s, captain), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(captain)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(spm_white_plus(&s, bear), 1);
}

/// Spectacular Spider-Man: {1} gives him flying; {1} and sacrificing him
/// gives your creatures hexproof and indestructible.
#[test]
fn spectacular_spider_man_flies_and_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTACULAR_SPIDER_MAN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let spidey = s.find_on_battlefield(P0, &SPECTACULAR_SPIDER_MAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(spidey, Keyword::Flash));
    let i = ability_index(&s, spidey, "gains flying");
    let s = resolve_top(&activate(&s, P0, spidey, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(spidey, Keyword::Flying));
    let i = ability_index(&s, spidey, "Sacrifice Spectacular");
    let s = resolve_top(&activate(&s, P0, spidey, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SPECTACULAR_SPIDER_MAN).is_some());
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(lions, Keyword::Indestructible), "yours only");
}

/// Spectacular Tactics: a counter and hexproof, or destroy a creature with
/// power 4 or greater.
#[test]
fn spectacular_tactics_both_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[SPECTACULAR_TACTICS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let first = resolve_top(&cast_mode(
        &s,
        P0,
        &SPECTACULAR_TACTICS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(spm_white_plus(&first, bear), 1);
    assert!(first.has_keyword(bear, Keyword::Hexproof));
    let card = s.find_in_hand(P0, &SPECTACULAR_TACTICS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(lions)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Lions' power is 1"
    );
    let second = resolve_top(&cast_mode(
        &s,
        P0,
        &SPECTACULAR_TACTICS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(second.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Spider-Man, Web-Slinger can be cast for {W} by returning a tapped
/// creature.
#[test]
fn spider_man_web_slinger_web_slings() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SPIDER_MAN_WEB_SLINGER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &SPIDER_MAN_WEB_SLINGER).unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, card, vec![], spm_white_web_slinging(&s, bear)).unwrap());
    assert!(s.find_on_battlefield(P0, &SPIDER_MAN_WEB_SLINGER).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Spider-UK: at your end step, if two or more creatures entered under your
/// control this turn, draw a card and gain 2 life; one isn't enough.
#[test]
fn spider_uk_rewards_two_creatures_entering() {
    let run = |cards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SPIDER_UK])
            .hand(P0, cards)
            .mana(P0, ManaType::Green, 4)
            .unknown_library(P0, 3)
            .build();
        let mut s = s;
        for c in cards {
            s = resolve_top(&cast(&s, P0, c, vec![], Payment::from_pool()));
        }
        let life = s.player(P0).life;
        let hand = s.player(P0).hand.len();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (s.player(P0).life - life, s.player(P0).hand.len() - hand)
    };
    assert_eq!(run(&[BEAR_CUB, BEAR_CUB]), (2, 1));
    assert_eq!(run(&[BEAR_CUB]), (0, 0));
}

/// Spider-UK: creatures "entered the battlefield under your control" by who
/// controlled them as they entered (rule 110.2): one given away afterwards
/// still counts.
#[test]
fn spider_uk_counts_creatures_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_UK])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS, HARMLESS_OFFERING])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = give_away(&s, P0, lions);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Starling: another target creature you control gains flying.
#[test]
fn starling_gives_another_creature_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[STARLING_AERIAL_ALLY])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARLING_AERIAL_ALLY,
        vec![],
        Payment::from_pool(),
    ));
    let starling = s.find_on_battlefield(P0, &STARLING_AERIAL_ALLY).unwrap();
    assert!(s.has_keyword(starling, Keyword::Flying));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(starling)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Sudden Strike destroys an attacking creature; a creature out of combat
/// can't be targeted.
#[test]
fn sudden_strike_destroys_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[SUDDEN_STRIKE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = attack(&s, P1, &[angel], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUDDEN_STRIKE,
            vec![Target::Object(lions)],
            Payment::tap(&plains)
        )
        .is_err(),
        "not in combat"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_STRIKE,
        vec![Target::Object(angel)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Thwip!: +2/+2 and flying; a Spider also gains you 2 life.
#[test]
fn thwip_pumps_and_spiders_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SPIDER_MAN_WEB_SLINGER])
        .hand(P0, &[THWIP])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spidey = s.find_on_battlefield(P0, &SPIDER_MAN_WEB_SLINGER).unwrap();
    let life = s.player(P0).life;
    let on_bear = resolve_top(&cast(
        &s,
        P0,
        &THWIP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(on_bear.power(bear), Some(4));
    assert!(on_bear.has_keyword(bear, Keyword::Flying));
    assert_eq!(on_bear.player(P0).life, life);
    let on_spidey = resolve_top(&cast(
        &s,
        P0,
        &THWIP,
        vec![Target::Object(spidey)],
        Payment::from_pool(),
    ));
    assert_eq!(on_spidey.toughness(spidey), Some(5));
    assert_eq!(on_spidey.player(P0).life, life + 2);
}

/// Web-Shooters: +1/+1 and reach, and attacking taps target creature an
/// opponent controls.
#[test]
fn web_shooters_tap_a_blocker_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WEB_SHOOTERS, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Reach));
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
}

/// Wild Pack Squad: at the beginning of combat on your turn, up to one
/// target creature gains first strike and vigilance.
#[test]
fn wild_pack_squad_gives_first_strike_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_PACK_SQUAD, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

/// Costume Closet: "This artifact enters with two +1/+1 counters on it";
/// "{T}: Move a +1/+1 counter from this artifact onto target creature you
/// control"; "Whenever a modified creature you control leaves the
/// battlefield, put a +1/+1 counter on this artifact" (700.9, judged as it
/// last existed, 603.10a).
#[test]
fn costume_closet_moves_counters_and_gets_them_back() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[COSTUME_CLOSET, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &COSTUME_CLOSET, vec![], Payment::from_pool()));
    let closet = s.find_on_battlefield(P0, &COSTUME_CLOSET).unwrap();
    let counters = |s: &GameState| {
        s.object(closet)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&s), 2);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, closet, "Move a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            closet,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s), 1);
    assert_eq!(s.power(bear), Some(3));

    // The unmodified Lions die: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    // The Bear, with its counter, dies: the counter comes back.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 2);
}

/// With Great Power . . .: "Enchanted creature gets +2/+2 for each Aura and
/// Equipment attached to it"; "All damage that would be dealt to you is
/// dealt to enchanted creature instead."
#[test]
fn with_great_power_grows_per_attachment_and_takes_your_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WITH_GREAT_POWER, P0, &BEAR_CUB)
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(6));
    assert_eq!(s.toughness(bear), Some(6));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(bear).unwrap().damage, 3);
}
