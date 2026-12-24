//! Behaviour tests for the green Return to Ravnica (RTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Activates the ability of `card` whose text contains `text`, paying from
/// the pool, and resolves the stack.
fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

// ----- Spells ------------------------------------------------------------------

/// Aerial Predation: destroys a creature with flying and gains 2 life; a
/// creature without flying isn't a legal target.
#[test]
fn aerial_predation_destroys_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_PREDATION])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_PREDATION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_settled(&s, P0, &AERIAL_PREDATION, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Chorus of Might: +1/+1 for each creature you control, and trample, until
/// end of turn.
#[test]
fn chorus_of_might_pumps_by_creature_count() {
    let s = Scenario::new()
        .hand(P0, &[CHORUS_OF_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, BRUSHSTRIDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &CHORUS_OF_MIGHT, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    // It counts only creatures its caster controls, whoever it targets.
    let s = Scenario::new()
        .hand(P0, &[CHORUS_OF_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &CHORUS_OF_MIGHT, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (Some(4), Some(4)));
}

/// Druid's Deliverance: prevents combat damage to you this turn (not noncombat),
/// and populates.
#[test]
fn druids_deliverance_prevents_combat_damage_and_populates() {
    let s = Scenario::new()
        .hand(P0, &[DRUIDS_DELIVERANCE, LIGHTNING_BOLT])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = cast_settled(&s, P0, &DRUIDS_DELIVERANCE, vec![]);
    assert_eq!(named(&s, P0, "Centaur Token"), 2);
    // Noncombat damage still hurts.
    let hurt = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(hurt.player(P0).life, 17);
}

/// Horncaller's Chant: a 4/4 Rhino with trample, then populate (copying the
/// Rhino or another token).
#[test]
fn horncallers_chant_makes_a_rhino_and_populates() {
    let s = Scenario::new()
        .hand(P0, &[HORNCALLERS_CHANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = cast_settled(&s, P0, &HORNCALLERS_CHANT, vec![]);
    assert_eq!(named(&s, P0, "Rhino Token"), 2);
    let rhino = s.find_on_battlefield_named(P0, "Rhino Token").unwrap();
    assert_eq!(pt(&s, rhino), (Some(4), Some(4)));
    assert!(s.has_keyword(rhino, Keyword::Trample));
}

/// Slime Molding: an X/X Ooze.
#[test]
fn slime_molding_makes_an_x_x_ooze() {
    let s = Scenario::new()
        .hand(P0, &[SLIME_MOLDING])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &SLIME_MOLDING).unwrap();
    let _ = card;
    let s = settle(&cast_x(
        &s,
        P0,
        &SLIME_MOLDING,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    assert_eq!(pt(&s, ooze), (Some(3), Some(3)));
}

// ----- Creatures ---------------------------------------------------------------

/// The vanilla and keyword bodies.
#[test]
fn green_bodies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ARCHWEAVER,
                AXEBANE_STAG,
                BRUSHSTRIDER,
                TOWERING_INDRIK,
                RUBBLEBACK_RHINO,
            ],
        )
        .build();
    let get = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    assert_eq!(pt(&s, get(&ARCHWEAVER)), (Some(5), Some(5)));
    assert!(s.has_keyword(get(&ARCHWEAVER), Keyword::Reach));
    assert!(s.has_keyword(get(&ARCHWEAVER), Keyword::Trample));
    assert_eq!(pt(&s, get(&AXEBANE_STAG)), (Some(6), Some(7)));
    assert_eq!(pt(&s, get(&BRUSHSTRIDER)), (Some(3), Some(1)));
    assert!(s.has_keyword(get(&BRUSHSTRIDER), Keyword::Vigilance));
    assert_eq!(pt(&s, get(&TOWERING_INDRIK)), (Some(2), Some(4)));
    assert!(s.has_keyword(get(&TOWERING_INDRIK), Keyword::Reach));
    assert_eq!(pt(&s, get(&RUBBLEBACK_RHINO)), (Some(3), Some(4)));
    assert!(s.has_keyword(get(&RUBBLEBACK_RHINO), Keyword::Hexproof));
}

/// Axebane Guardian: adds X mana in any combination, X being the creatures
/// you control with defender (itself included); a different number is refused.
#[test]
fn axebane_guardian_adds_mana_for_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[AXEBANE_GUARDIAN, DOORKEEPER, GRIZZLY_BEARS])
        .battlefield(P1, &[DOORKEEPER])
        .build();
    let guardian = s.find_on_battlefield(P0, &AXEBANE_GUARDIAN).unwrap();
    let ability = s
        .abilities_of(guardian)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let with = |mana: Vec<ManaType>| {
        activate(
            &s,
            P0,
            guardian,
            ability,
            vec![],
            Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: guardian,
                    ability,
                    mana,
                }],
                ..Payment::default()
            },
        )
    };
    assert!(with(vec![ManaType::Green; 3]).is_err());
    assert!(with(vec![ManaType::Green]).is_err());
    let ok = with(vec![ManaType::Green, ManaType::White]).unwrap();
    assert_eq!(ok.player(P0).mana_pool.total(), 2);
}

/// Centaur's Herald: sacrifice it for a 3/3 Centaur.
#[test]
fn centaurs_herald_sacrifices_for_a_centaur() {
    let s = Scenario::new()
        .battlefield(P0, &[CENTAURS_HERALD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = use_ability(&s, &CENTAURS_HERALD, "Centaur", vec![]);
    assert!(s.find_on_battlefield(P0, &CENTAURS_HERALD).is_none());
    let centaur = s.find_on_battlefield_named(P0, "Centaur Token").unwrap();
    assert_eq!(pt(&s, centaur), (Some(3), Some(3)));
}

/// Death's Presence: when a creature you control dies, X counters on
/// target creature you control, X its power as it last existed; an opposing
/// creature dying does nothing.
#[test]
fn deaths_presence_counters_by_the_dead_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHS_PRESENCE, HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(theirs)]);
    assert!(
        s.pending.is_none(),
        "an opposing creature dying: no trigger"
    );
    assert_eq!(counters(&s, bears), 0);
    let s = resolve_top_or_target(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 3, "the Hill Giant's power");
}

fn resolve_top_or_target(s: &GameState) -> GameState {
    let mut s = resolve_top(s);
    while s.pending.is_none()
        && !s.stack.is_empty()
        && !matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    {
        s = resolve_top(&s);
    }
    s
}

/// Gatecreeper Vine: defender; may fetch a basic land or a Gate; or
/// nothing.
#[test]
fn gatecreeper_vine_fetches_a_basic_land_or_gate() {
    let base = || {
        Scenario::new()
            .hand(P0, &[GATECREEPER_VINE])
            .library(P0, &[FOREST, SELESNYA_GUILDGATE, LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &base(),
        P0,
        &GATECREEPER_VINE,
        vec![],
        Payment::from_pool(),
    ));
    let vine = s.find_on_battlefield(P0, &GATECREEPER_VINE).unwrap();
    assert!(s.has_keyword(vine, Keyword::Defender));
    // The trigger asks whether to search, then which card.
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the Forest and the Gate, not the Bolt");
    let gate = find_in_library(&s, P0, &SELESNYA_GUILDGATE).unwrap();
    let s = settle(&choose(&s, P0, vec![gate]));
    assert!(s.find_in_hand(P0, &SELESNYA_GUILDGATE).is_some());

    let s = resolve_top(&cast(
        &base(),
        P0,
        &GATECREEPER_VINE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Gobbling Ooze: sacrifice another creature for a +1/+1 counter; it can't
/// sacrifice itself.
#[test]
fn gobbling_ooze_eats_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBBLING_OOZE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ooze = s.find_on_battlefield(P0, &GOBBLING_OOZE).unwrap();
    let i = ability_index(&s, ooze, "Sacrifice another creature");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = activate(
        &s,
        P0,
        ooze,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let paid = settle(&paid);
    assert_eq!(counters(&paid, ooze), 1);
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let itself = activate(
        &s,
        P0,
        ooze,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(ooze)],
            ..Payment::from_pool()
        },
    );
    assert!(itself.is_err());
}

/// Oak Street Innkeeper: during other players' turns, your tapped creatures
/// have hexproof; untapped ones, and your own turn, don't.
#[test]
fn oak_street_innkeeper_hexproof_on_their_turn() {
    let build = |active: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[OAK_STREET_INNKEEPER, GRIZZLY_BEARS])
            .battlefield_tapped(P0, &[BRUSHSTRIDER])
            .active_player(active)
            .build()
    };
    let s = build(P1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let striding = s.find_on_battlefield(P0, &BRUSHSTRIDER).unwrap();
    assert!(s.has_keyword(striding, Keyword::Hexproof));
    assert!(!s.has_keyword(bears, Keyword::Hexproof), "untapped");
    let s = build(P0);
    let striding = s.find_on_battlefield(P0, &BRUSHSTRIDER).unwrap();
    assert!(!s.has_keyword(striding, Keyword::Hexproof), "my own turn");
}

/// Stonefare Crocodile: {2}{B}: lifelink until end of turn.
#[test]
fn stonefare_crocodile_gains_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEFARE_CROCODILE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let croc = s.find_on_battlefield(P0, &STONEFARE_CROCODILE).unwrap();
    assert!(!s.has_keyword(croc, Keyword::Lifelink));
    let s = use_ability(&s, &STONEFARE_CROCODILE, "lifelink", vec![]);
    assert!(s.has_keyword(croc, Keyword::Lifelink));
}

/// Wild Beastmaster: when it attacks, each other creature you control gets
/// +X/+X, X being its power.
#[test]
fn wild_beastmaster_pumps_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_BEASTMASTER, GRIZZLY_BEARS, BRUSHSTRIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let master = s.find_on_battlefield(P0, &WILD_BEASTMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&s, P0, &[master], P1));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert_eq!(pt(&s, master), (Some(1), Some(1)));
    assert_eq!(pt(&s, theirs), (Some(2), Some(2)));
}

/// Worldspine Wurm: dies, three 5/5 Wurms; and it's shuffled into its owner's
/// library rather than staying in the graveyard.
#[test]
fn worldspine_wurm_makes_wurms_and_shuffles_back() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P1, &[WORLDSPINE_WURM])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wurm = s.find_on_battlefield(P1, &WORLDSPINE_WURM).unwrap();
    let s = cast_settled(&s, P0, &DOOM_BLADE, vec![Target::Object(wurm)]);
    assert_eq!(named(&s, P1, "Wurm Token"), 3);
    let token = s.find_on_battlefield_named(P1, "Wurm Token").unwrap();
    assert_eq!(pt(&s, token), (Some(5), Some(5)));
    assert!(s.has_keyword(token, Keyword::Trample));
    assert!(find_in_library(&s, P1, &WORLDSPINE_WURM).is_some());
    assert!(s.find_in_graveyard(P1, &WORLDSPINE_WURM).is_none());
}

// ----- Enchantments ------------------------------------------------------------

/// Mana Bloom: enters with X charge counters; remove one for a mana of any
/// color once each turn; returns to hand at your upkeep with none left.
#[test]
fn mana_bloom_charges_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[MANA_BLOOM])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &MANA_BLOOM,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let bloom = s.find_on_battlefield(P0, &MANA_BLOOM).unwrap();
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(bloom).unwrap().counter(&charge), 2);
    let ability = s
        .abilities_of(bloom)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let once =
        activate_for_mana(&s, P0, bloom, ability, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(once.object(bloom).unwrap().counter(&charge), 1);
    assert!(
        activate_for_mana(
            &once,
            P0,
            bloom,
            ability,
            Payment::default(),
            ManaType::Blue
        )
        .is_err(),
        "only once each turn"
    );
    // Next turn it has one counter: no return; use it, and the turn after
    // it has none and returns.
    let next = advance_until(&once, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.turn.number > 3
    });
    assert!(next.find_on_battlefield(P0, &MANA_BLOOM).is_some());
    let bloom = next.find_on_battlefield(P0, &MANA_BLOOM).unwrap();
    let used =
        activate_for_mana(&next, P0, bloom, ability, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(used.object(bloom).unwrap().counter(&charge), 0);
    let gone = advance_until(&used, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.turn.number > 5
    });
    assert!(gone.find_on_battlefield(P0, &MANA_BLOOM).is_none());
    assert!(gone.find_in_hand(P0, &MANA_BLOOM).is_some());
}

/// Urban Burgeoning: the enchanted land untaps during each other player's
/// untap step too.
#[test]
fn urban_burgeoning_untaps_on_other_untap_steps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREST])
        .battlefield_tapped(P0, &[SWAMP])
        .attached(P0, &URBAN_BURGEONING, P0, &FOREST)
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(forest).unwrap().tapped, "enchanted land untapped");
    assert!(s.object(swamp).unwrap().tapped, "the other land didn't");
}

// ----- Scavenge (rule 702.97) -----

/// `card` in P0's graveyard scavenges onto P0's Grizzly Bears with exactly
/// `mana`; unpaid, the ability is refused. The card is exiled as a cost.
fn scavenge_onto_bears(card: &OracleId, mana: &[(ManaType, u32)]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS]);
    for (kind, n) in mana {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "Scavenge");
    let unpaid = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let id2 = unpaid.find_in_graveyard(P0, card).unwrap();
    let bears2 = unpaid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        *card == SLITHERHEAD
            || activate(
                &unpaid,
                P0,
                id2,
                i,
                vec![Target::Object(bears2)],
                Payment::from_pool()
            )
            .is_err(),
        "the cost isn't paid"
    );
    let s = activate(
        &s,
        P0,
        id,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, card).is_none(), "exiled as a cost");
    (resolve_top(&s), bears)
}

fn scavenged_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn deadbridge_goliath_scavenges_five_counters() {
    let (s, bears) = scavenge_onto_bears(&DEADBRIDGE_GOLIATH, &[(ManaType::Green, 6)]);
    assert_eq!(scavenged_counters(&s, bears), 5);
}

#[test]
fn drudge_beetle_scavenges_two_counters() {
    let (s, bears) = scavenge_onto_bears(&DRUDGE_BEETLE, &[(ManaType::Green, 6)]);
    assert_eq!(scavenged_counters(&s, bears), 2);
}

#[test]
fn golgari_decoy_forces_blockers_and_scavenges() {
    let (s, bears) = scavenge_onto_bears(&GOLGARI_DECOY, &[(ManaType::Green, 5)]);
    assert_eq!(scavenged_counters(&s, bears), 2);
    let s = Scenario::new()
        .battlefield(P0, &[GOLGARI_DECOY])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let me = s.find_on_battlefield(P0, &GOLGARI_DECOY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |list: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                list.iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: me,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&[]).is_err());
    assert!(blocks(&[bears]).is_err());
    assert!(blocks(&[bears, elves]).is_ok());
}

#[test]
fn korozda_monitor_has_trample_and_scavenges_three_counters() {
    let (s, bears) = scavenge_onto_bears(&KOROZDA_MONITOR, &[(ManaType::Green, 7)]);
    assert_eq!(scavenged_counters(&s, bears), 3);
    let me = Scenario::new().battlefield(P0, &[KOROZDA_MONITOR]).build();
    let id = me.find_on_battlefield(P0, &KOROZDA_MONITOR).unwrap();
    assert!(me.has_keyword(id, Keyword::Trample));
}

// ----- Populate (rule 701.36) -----

/// A 2/2 green Bear creature token.
fn bear_token() -> CardDefinition {
    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
}

/// The creature tokens `p` controls, by name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Answers a pending populate choice by picking the token named `name`.
fn populate_choice(s: &GameState, name: &str) -> GameState {
    if let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    {
        let pick = candidates
            .iter()
            .copied()
            .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
            .expect("the token is a candidate");
        return choose(s, *player, vec![pick]);
    }
    s.clone()
}

#[test]
fn druids_deliverance_prevents_combat_damage_to_you_and_populates() {
    // P1's Bears attacks; with priority in the declare attackers step, P0
    // taps two Forests and casts Druid's Deliverance (or doesn't).
    for cast_it in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::BeginningOfCombat)
            .permanent(P0, bear_token())
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[DRUIDS_DELIVERANCE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8])
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let mut s = attack(&s, P1, &[bears], P0);
        if cast_it {
            s = act(&s, GameAction::pass(P1));
            for forest in s
                .permanents()
                .filter(|o| o.controller == P0 && o.card.name == "Forest")
                .map(|o| o.id)
                .collect::<Vec<_>>()
            {
                s = act(&s, GameAction::activate(P0, forest, 0).build());
            }
            s = resolve_top(&cast(
                &s,
                P0,
                &DRUIDS_DELIVERANCE,
                vec![],
                Payment::from_pool(),
            ));
            assert_eq!(tokens_named(&s, P0, "Bear Token"), 2, "populated");
        }
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        assert_eq!(s.player(P0).life, if cast_it { 20 } else { 18 });
    }
}

#[test]
fn horncallers_chant_makes_a_rhino_then_populates() {
    let s = Scenario::new()
        .hand(P0, &[HORNCALLERS_CHANT])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORNCALLERS_CHANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = populate_choice(&s, "Rhino Token");
    assert_eq!(tokens_named(&s, P0, "Rhino Token"), 2);
    let rhino = s.creatures_controlled_by(P0)[0];
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(4), Some(4)));
    assert!(s.has_keyword(rhino, Keyword::Trample));
}
