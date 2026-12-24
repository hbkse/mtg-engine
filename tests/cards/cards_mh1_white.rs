//! Behaviour tests for the white Modern Horizons (MH1) cards: each test plays
//! the card and checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

fn paying(alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::from_pool()
    }
}

fn try_target(s: &GameState, player: PlayerId, card: &OracleId, target: ObjectId) -> bool {
    try_cast(
        s,
        player,
        card,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
    .is_ok()
}

/// Answered Prayers: 1 life for each creature entering; it becomes a 3/3
/// flying Angel for the turn, and still an enchantment.
#[test]
fn answered_prayers_becomes_an_angel_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ANSWERED_PRAYERS])
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let prayers = bf(&s, P0, &ANSWERED_PRAYERS);
    let s = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(pt(&s, prayers), (3, 3));
    let c = s.characteristics(prayers).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Angel") && s.has_keyword(prayers, Keyword::Flying));
    // Already a creature: still the life.
    let s = cast_settled(&s, P0, &SAVANNAH_LIONS, vec![]);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(pt(&s, prayers), (3, 3));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(prayers), None);
}

/// Astral Drift: cycling it triggers it from the graveyard, before the card
/// is drawn; the creature returns under its owner's control at the end step.
#[test]
fn astral_drift_triggers_when_it_is_cycled() {
    let s = Scenario::new()
        .hand(P0, &[ASTRAL_DRIFT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cycle(&s, P0, &ASTRAL_DRIFT);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let declined = settle(&option(&s, P0, 0));
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(declined.player(P0).hand.len(), 1);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 0, "not drawn yet");
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Astral Drift on the battlefield triggers once for another card its
/// controller cycles, never for an opponent's.
#[test]
fn astral_drift_triggers_for_your_other_cards() {
    let start = |player| {
        Scenario::new()
            .battlefield(P0, &[ASTRAL_DRIFT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(player, &[ASTRAL_DRIFT])
            .active_player(player)
            .unknown_library(player, 3)
            .mana(player, ManaType::White, 3)
            .build()
    };
    // Both the one cycled and the one in play trigger, once each.
    let s = start(P0);
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let mut s = cycle(&s, P0, &ASTRAL_DRIFT);
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![bears]);
    }
    assert_eq!(s.stack.len(), 3);
    // An opponent's: only their own card's ability triggers.
    let s = cycle(&start(P1), P1, &ASTRAL_DRIFT);
    assert!(matches!(
        s.pending,
        Some(Decision::TriggerTargets { player: P1, .. })
    ));
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = choose_targets(&s, P1, vec![bears]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 2);
}

/// Enduring Sliver: other Slivers have outlast {2}, at sorcery speed.
#[test]
fn enduring_sliver_shares_outlast() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    for card in [ENDURING_SLIVER, METALLIC_SLIVER] {
        let id = bf(&s, P0, &card);
        let before = pt(&s, id);
        let after = settle(&use_ability(&s, P0, &card, "Outlast", vec![]).unwrap());
        assert_eq!(pt(&after, id), (before.0 + 1, before.1 + 1));
        assert!(after.object(id).unwrap().tapped);
    }
    // Its own outlast isn't given to itself again, nor to other creatures.
    let activated = |card: &OracleId| {
        let abilities = s.characteristics(bf(&s, P0, card)).unwrap().abilities;
        let activated = |a: &&Ability| matches!(a, Ability::Activated(_));
        abilities.iter().filter(activated).count()
    };
    assert_eq!(activated(&ENDURING_SLIVER), 1);
    assert_eq!(activated(&METALLIC_SLIVER), 1);
    assert_eq!(activated(&GRIZZLY_BEARS), 0);
}

/// Ephemerate blinks your creature, then rebounds once.
#[test]
fn ephemerate_blinks_and_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EPHEMERATE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!try_target(&s, P0, &EPHEMERATE, bf(&s, P1, &HILL_GIANT)));
    let s = cast_settled(&s, P0, &EPHEMERATE, vec![Target::Object(bears)]);
    let new = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(new, bears);
    let card = exiled(&s, &EPHEMERATE);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(new)], free()).unwrap());
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), new);
    assert!(s.find_in_graveyard(P0, &EPHEMERATE).is_some());
}

/// Face of Divinity: +2/+2; first strike and lifelink only with another Aura.
#[test]
fn face_of_divinity_wants_another_aura() {
    let start = || {
        Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).attached(
            P0,
            &FACE_OF_DIVINITY,
            P0,
            &GRIZZLY_BEARS,
        )
    };
    let s = start().build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::Lifelink));
    // Whoever controls the other one.
    let s = start()
        .attached(P1, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 6));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// First Sliver's Chosen: each Sliver has exalted, itself included, for any
/// lone attacker.
#[test]
fn first_slivers_chosen_gives_slivers_exalted() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRST_SLIVERS_CHOSEN, METALLIC_SLIVER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sliver = bf(&s, P0, &METALLIC_SLIVER);
    let alone = settle(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&alone, bears), (4, 4));
    let both = attack(&s, P0, &[bears, sliver], P1);
    assert!(both.stack.is_empty());
}

/// Force of Virtue: free for a white card, but only on another player's turn.
#[test]
fn force_of_virtue_is_free_on_their_turn() {
    let start = |active| {
        Scenario::new()
            .active_player(active)
            .hand(P0, &[FORCE_OF_VIRTUE, SAVANNAH_LIONS, GRIZZLY_BEARS])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[HILL_GIANT])
            .build()
    };
    let pitch = |s: &GameState, card: &OracleId| {
        let exiled = s.find_in_hand(P0, card).unwrap();
        try_cast(
            s,
            P0,
            &FORCE_OF_VIRTUE,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: vec![AdditionalCost::Exile(exiled)],
                ..Payment::default()
            },
        )
    };
    assert!(pitch(&start(P0), &SAVANNAH_LIONS).is_err(), "your turn");
    let s = act(&start(P1), GameAction::pass(P1));
    assert!(pitch(&s, &GRIZZLY_BEARS).is_err(), "not white");
    let s = settle(&pitch(&s, &SAVANNAH_LIONS).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    exiled(&s, &SAVANNAH_LIONS);
}

/// Generous Gift: the permanent's controller gets the Elephant, destroyed or
/// not.
#[test]
fn generous_gift_leaves_an_elephant() {
    for land in [PLAINS, DARKSTEEL_CITADEL] {
        let s = Scenario::new()
            .hand(P0, &[GENEROUS_GIFT])
            .battlefield(P1, std::slice::from_ref(&land))
            .mana(P0, ManaType::White, 3)
            .build();
        let target = Target::Object(bf(&s, P1, &land));
        let s = cast_settled(&s, P0, &GENEROUS_GIFT, vec![target]);
        assert_eq!(
            s.find_on_battlefield(P1, &land).is_some(),
            land == DARKSTEEL_CITADEL
        );
        assert_eq!(count_named(&s, P1, "Elephant Token"), 1);
        assert_eq!(count_named(&s, P0, "Elephant Token"), 0);
    }
}

/// Giver of Runes: protection from colorless, or from a chosen color.
#[test]
fn giver_of_runes_protects_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIVER_OF_RUNES, GRIZZLY_BEARS, ROD_OF_RUIN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giver = bf(&s, P0, &GIVER_OF_RUNES);
    let give = |id| {
        use_ability(
            &s,
            P0,
            &GIVER_OF_RUNES,
            "gains protection",
            vec![Target::Object(id)],
        )
    };
    assert!(give(giver).is_err(), "another");
    assert!(give(bf(&s, P1, &HILL_GIANT)).is_err(), "you control");
    let s = resolve_top(&give(bears).unwrap());
    let rod = |s: &GameState| {
        use_ability(s, P0, &ROD_OF_RUIN, "1 damage", vec![Target::Object(bears)]).is_ok()
    };
    let colorless = option(&s, P0, 0);
    assert!(!rod(&colorless));
    assert!(try_target(&colorless, P0, &LIGHTNING_BOLT, bears));
    let color = option(&s, P0, 1);
    assert!(matches!(color.pending, Some(Decision::EffectChoice { .. })));
    // White, blue, black, red, green.
    let red = option(&color, P0, 3);
    assert!(rod(&red));
    assert!(!try_target(&red, P0, &LIGHTNING_BOLT, bears));
}

/// Irregular Cohort's token is a 2/2 colorless changeling.
#[test]
fn irregular_cohort_brings_a_changeling() {
    let s = Scenario::new()
        .hand(P0, &[IRREGULAR_COHORT])
        .battlefield(P0, &[KING_OF_THE_PRIDE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast_settled(&s, P0, &IRREGULAR_COHORT, vec![]);
    let token = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Shapeshifter Token")
        .unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.colors.is_empty() && c.has_subtype("Goblin") && c.has_subtype("Cat"));
    // King of the Pride counts both as Cats.
    assert_eq!(pt(&s, token), (4, 3));
    assert_eq!(pt(&s, bf(&s, P0, &IRREGULAR_COHORT)), (4, 3));
    assert_eq!(pt(&s, bf(&s, P0, &KING_OF_THE_PRIDE)), (2, 1));
}

/// Knight of Old Benalia: suspend 5—{W}; it pumps the others when it enters,
/// not itself.
#[test]
fn knight_of_old_benalia_suspends_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[KNIGHT_OF_OLD_BENALIA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s.find_in_hand(P0, &KNIGHT_OF_OLD_BENALIA).unwrap();
    let waiting = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let c = exiled(&waiting, &KNIGHT_OF_OLD_BENALIA);
    assert_eq!(waiting.object(c).unwrap().counter(&CounterKind::time()), 5);
    let s = cast_settled(&s, P0, &KNIGHT_OF_OLD_BENALIA, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &KNIGHT_OF_OLD_BENALIA)), (3, 3));
}

/// Lancer Sliver: your Slivers have first strike, not theirs.
#[test]
fn lancer_sliver_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[LANCER_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[METALLIC_SLIVER])
        .build();
    let has = |p, card: &OracleId| s.has_keyword(bf(&s, p, card), Keyword::FirstStrike);
    assert!(has(P0, &LANCER_SLIVER) && has(P0, &METALLIC_SLIVER));
    assert!(!has(P0, &GRIZZLY_BEARS) && !has(P1, &METALLIC_SLIVER));
}

/// Martyr's Soul: convoked with untapped lands it's 5/4; a tapped land stops
/// it.
#[test]
fn martyrs_soul_grows_without_tapped_lands() {
    for (tapped, size) in [(false, (5, 4)), (true, (3, 2))] {
        let s = Scenario::new()
            .hand(P0, &[MARTYRS_SOUL])
            .battlefield(P0, &[PLAINS, SAVANNAH_LIONS])
            .battlefield_tapped(P0, &vec![PLAINS; usize::from(tapped)])
            // An opponent's tapped lands don't matter.
            .battlefield_tapped(P1, &[PLAINS])
            .mana(P0, ManaType::White, 2)
            .build();
        let lions = bf(&s, P0, &SAVANNAH_LIONS);
        let s = settle(&cast(
            &s,
            P0,
            &MARTYRS_SOUL,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Convoke(vec![lions])],
                ..Payment::from_pool()
            },
        ));
        assert!(s.object(lions).unwrap().tapped);
        assert_eq!(pt(&s, bf(&s, P0, &MARTYRS_SOUL)), size);
    }
}

/// On Thin Ice: only on your snow land; the creature returns when it leaves.
#[test]
fn on_thin_ice_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[ON_THIN_ICE, DISENCHANT])
        .battlefield(P0, &[PLAINS, SNOW_COVERED_PLAINS])
        .battlefield(P1, &[HILL_GIANT, SNOW_COVERED_PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(!try_target(&s, P0, &ON_THIN_ICE, bf(&s, P0, &PLAINS)));
    assert!(!try_target(
        &s,
        P0,
        &ON_THIN_ICE,
        bf(&s, P1, &SNOW_COVERED_PLAINS)
    ));
    let land = bf(&s, P0, &SNOW_COVERED_PLAINS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_settled(&s, P0, &ON_THIN_ICE, vec![Target::Object(land)]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let ice = Target::Object(bf(&s, P0, &ON_THIN_ICE));
    let s = cast_settled(&s, P0, &DISENCHANT, vec![ice]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Ranger-Captain of Eos finds a creature card with mana value 1 or less.
#[test]
fn ranger_captain_of_eos_finds_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[RANGER_CAPTAIN_OF_EOS])
        .library(
            P0,
            &[SAVANNAH_LIONS, GRIZZLY_BEARS, LIGHTNING_BOLT, ORNITHOPTER],
        )
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast_settled(&s, P0, &RANGER_CAPTAIN_OF_EOS, vec![]);
    let s = option(&s, P0, 1);
    let pick = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    for wrong in [GRIZZLY_BEARS, LIGHTNING_BOLT] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![pick(&wrong)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![pick(&ORNITHOPTER)]);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

/// Ranger-Captain of Eos sacrificed: opponents can cast only creature spells
/// for the rest of the turn; its controller is free, and a spell already cast
/// stays.
#[test]
fn ranger_captain_of_eos_silences_noncreature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RANGER_CAPTAIN_OF_EOS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::Green, 2)
        .build();
    let bolt = |s: &GameState, p, at| {
        try_cast(
            s,
            p,
            &LIGHTNING_BOLT,
            vec![Target::Player(at)],
            Payment::from_pool(),
        )
    };
    let s = act(&bolt(&s, P1, P0).unwrap(), GameAction::pass(P1));
    let s = use_ability(&s, P0, &RANGER_CAPTAIN_OF_EOS, "Sacrifice this", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the Bolt cast before is still there");
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert!(bolt(&s, P1, P0).is_err());
    let mine = act(&s, GameAction::pass(P1));
    assert!(bolt(&mine, P0, P1).is_ok());
    let s = cast_settled(&s, P1, &GRIZZLY_BEARS, vec![]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Recruit the Worthy comes back with buyback, not without.
#[test]
fn recruit_the_worthy_buys_back() {
    for buyback in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[RECRUIT_THE_WORTHY])
            .mana(P0, ManaType::White, 4)
            .build();
        let payment = Payment {
            additional: if buyback {
                vec![AdditionalCost::Buyback]
            } else {
                vec![]
            },
            ..Payment::from_pool()
        };
        let s = settle(&cast(&s, P0, &RECRUIT_THE_WORTHY, vec![], payment));
        assert_eq!(count_named(&s, P0, "Soldier Token"), 1);
        assert_eq!(s.find_in_hand(P0, &RECRUIT_THE_WORTHY).is_some(), buyback);
    }
}

/// Reprobation: a 0/1 Coward with no abilities or other types, still
/// legendary if it was, and pumped by what pumps it.
#[test]
fn reprobation_makes_a_coward() {
    let s = Scenario::new()
        .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA, DARKSTEEL_MYR])
        .attached(P0, &REPROBATION, P1, &DARKSTEEL_MYR)
        .attached(P0, &REPROBATION, P1, &ISAMARU_HOUND_OF_KONDA)
        .attached(P1, &HOLY_STRENGTH, P1, &ISAMARU_HOUND_OF_KONDA)
        .build();
    let myr = bf(&s, P1, &DARKSTEEL_MYR);
    let c = s.characteristics(myr).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert!(c.has_subtype("Coward") && !c.has_subtype("Myr"));
    assert!(!s.has_keyword(myr, Keyword::Indestructible));
    assert_eq!(pt(&s, myr), (0, 1));
    let hound = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let c = s.characteristics(hound).unwrap();
    assert!(c.supertypes.contains(&Supertype::Legendary) && !c.has_subtype("Dog"));
    assert_eq!(pt(&s, hound), (1, 3));
}

/// Rhox Veteran: battle cry for the others, and it taps an opponent's
/// creature.
#[test]
fn rhox_veteran_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[RHOX_VETERAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let (rhox, bears) = (bf(&s, P0, &RHOX_VETERAN), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[rhox, bears], P1);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, rhox), (2, 4));
}

/// Serra the Benevolent: +2 pumps your fliers; −3 makes the Angel.
#[test]
fn serra_the_benevolent_pumps_fliers_and_makes_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_THE_BENEVOLENT, SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let up = settle(&use_ability(&s, P0, &SERRA_THE_BENEVOLENT, "+2", vec![]).unwrap());
    assert_eq!(pt(&up, bf(&up, P0, &SERRA_ANGEL)), (5, 5));
    assert_eq!(pt(&up, bf(&up, P0, &GRIZZLY_BEARS)), (2, 2));
    let down = settle(&use_ability(&s, P0, &SERRA_THE_BENEVOLENT, "−3", vec![]).unwrap());
    let angel = *down.battlefield.last().unwrap();
    assert_eq!(pt(&down, angel), (4, 4));
    assert!(down.has_keyword(angel, Keyword::Flying));
    assert!(down.has_keyword(angel, Keyword::Vigilance));
    assert!(use_ability(&s, P0, &SERRA_THE_BENEVOLENT, "−6", vec![]).is_err());
}

/// Serra's emblem: with a creature, damage leaves you at 1; without one it
/// doesn't help.
#[test]
fn serra_the_benevolent_emblem_keeps_you_at_one() {
    for creature in [true, false] {
        let s = Scenario::new()
            .life(P0, 2)
            .battlefield(P0, &[SERRA_THE_BENEVOLENT])
            .battlefield(P0, &vec![GRIZZLY_BEARS; usize::from(creature)])
            .counters(P0, &SERRA_THE_BENEVOLENT, CounterKind::Loyalty, 2)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = settle(&use_ability(&s, P0, &SERRA_THE_BENEVOLENT, "−6", vec![]).unwrap());
        assert!(s.find_on_battlefield(P0, &SERRA_THE_BENEVOLENT).is_none());
        let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        assert_eq!(s.player(P0).life, if creature { 1 } else { -1 });
    }
}

/// Settle Beyond Reality: one mode or both, in order.
#[test]
fn settle_beyond_reality_does_one_or_both() {
    let s = Scenario::new()
        .hand(P0, &[SETTLE_BEYOND_REALITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let go = |modes: Vec<usize>, targets: Vec<ObjectId>| {
        let card = s.find_in_hand(P0, &SETTLE_BEYOND_REALITY).unwrap();
        let action = GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets.into_iter().map(Target::Object).collect())
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| settle(&s))
    };
    let both = go(vec![0, 1], vec![giant, bears]).unwrap();
    assert!(both.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_ne!(bf(&both, P0, &GRIZZLY_BEARS), bears);
    let one = go(vec![1], vec![bears]).unwrap();
    assert!(one.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_ne!(bf(&one, P0, &GRIZZLY_BEARS), bears);
    assert!(go(vec![0], vec![bears]).is_err(), "yours");
    assert!(go(vec![], vec![]).is_err(), "at least one");
}

/// Sisay, Weatherlight Captain: +1/+1 for each color among your other
/// legendary permanents; finds a legendary permanent card with mana value
/// strictly less than her power.
#[test]
fn sisay_weatherlight_captain_finds_legends() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SISAY_WEATHERLIGHT_CAPTAIN,
                ISAMARU_HOUND_OF_KONDA,
                SERRA_ANGEL,
            ],
        )
        .library(
            P0,
            &[
                SHALAI_VOICE_OF_PLENTY,
                ARAHBO_THE_FIRST_FANG,
                GRIZZLY_BEARS,
                URZAS_RUINOUS_BLAST,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    // White, from Isamaru alone: a nonlegendary creature and Sisay's own
    // color don't count.
    let sisay = bf(&s, P0, &SISAY_WEATHERLIGHT_CAPTAIN);
    assert_eq!(pt(&s, sisay), (3, 3));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &SISAY_WEATHERLIGHT_CAPTAIN,
            "Search your library",
            vec![],
        )
        .unwrap(),
    );
    let pick = |s: &GameState, card: &OracleId| {
        let objects = vec![find_in_library(s, P0, card).unwrap()];
        apply(
            s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    for wrong in [
        SHALAI_VOICE_OF_PLENTY,
        ARAHBO_THE_FIRST_FANG,
        GRIZZLY_BEARS,
        URZAS_RUINOUS_BLAST,
    ] {
        assert!(pick(&s, &wrong).is_err(), "{wrong}");
    }
    // Two colors: power 4, and mana value 3 will do, still not 4.
    let s = Scenario::new()
        .battlefield(P0, &[SISAY_WEATHERLIGHT_CAPTAIN, HANNA_SHIPS_NAVIGATOR])
        .library(P0, &[SHALAI_VOICE_OF_PLENTY, ARAHBO_THE_FIRST_FANG])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &SISAY_WEATHERLIGHT_CAPTAIN)), (4, 4));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &SISAY_WEATHERLIGHT_CAPTAIN,
            "Search your library",
            vec![],
        )
        .unwrap(),
    );
    assert!(pick(&s, &SHALAI_VOICE_OF_PLENTY).is_err());
    let s = pick(&s, &ARAHBO_THE_FIRST_FANG).unwrap();
    assert!(s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).is_some());
}

/// Soul-Strike Technique: its controller manifests, whoever's creature died.
#[test]
fn soul_strike_technique_manifests() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SOUL_STRIKE_TECHNIQUE, P1, &GRIZZLY_BEARS)
        .library(P0, &[HILL_GIANT, PLAINS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let mine = s.permanents_controlled_by(P0);
    assert_eq!(mine.len(), 1);
    assert!(s.object(mine[0]).unwrap().face_down);
    assert_eq!(pt(&s, mine[0]), (2, 2));
}

/// Splicer's Skill makes a Golem, and splices onto any instant or sorcery.
#[test]
fn splicers_skill_splices_onto_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[SPLICERS_SKILL, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 4)
        .build();
    let skill = s.find_in_hand(P0, &SPLICERS_SKILL).unwrap();
    let splice = || Payment {
        additional: vec![AdditionalCost::Splice(skill)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], splice()).is_err());
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        splice(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let golem = *s.battlefield.last().unwrap();
    let c = s.characteristics(golem).unwrap();
    assert!(c.has_subtype("Golem") && c.types.contains(&CardType::Artifact));
    assert_eq!(pt(&s, golem), (3, 3));
    assert!(s.find_in_hand(P0, &SPLICERS_SKILL).is_some());
}

/// Stirring Address: one of your creatures, or each for its overload cost.
#[test]
fn stirring_address_overloads() {
    let s = Scenario::new()
        .hand(P0, &[STIRRING_ADDRESS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &HILL_GIANT);
    assert!(!try_target(&s, P0, &STIRRING_ADDRESS, theirs));
    let one = cast_settled(&s, P0, &STIRRING_ADDRESS, vec![Target::Object(bears)]);
    assert_eq!(pt(&one, bears), (4, 4));
    assert_eq!(pt(&one, bf(&one, P0, &HILL_GIANT)), (3, 3));
    let each = settle(&cast(
        &s,
        P0,
        &STIRRING_ADDRESS,
        vec![],
        paying(AlternativeCost::Overload),
    ));
    assert_eq!(pt(&each, bears), (4, 4));
    assert_eq!(pt(&each, bf(&each, P0, &HILL_GIANT)), (5, 5));
    assert_eq!(pt(&each, theirs), (3, 3));
}

/// Trustworthy Scout exiles itself from the graveyard to find another.
#[test]
fn trustworthy_scout_finds_another() {
    let s = Scenario::new()
        .graveyard(P0, &[TRUSTWORTHY_SCOUT])
        .library(P0, &[GRIZZLY_BEARS, TRUSTWORTHY_SCOUT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &TRUSTWORTHY_SCOUT,
        "Search your library",
        Payment::from_pool(),
    );
    exiled(&s, &TRUSTWORTHY_SCOUT);
    let scout = find_in_library(&s, P0, &TRUSTWORTHY_SCOUT).unwrap();
    let s = choose(&s, P0, vec![scout]);
    assert!(s.find_in_hand(P0, &TRUSTWORTHY_SCOUT).is_some());
}

/// Valiant Changeling: {1} less for each creature type among your
/// creatures, {5} at most.
#[test]
fn valiant_changeling_costs_less() {
    // Bear; Bear and Cat; a changeling, which is every type.
    let changeling: &[OracleId] = &[IMPOSTOR_OF_THE_SIXTH_PRIDE];
    for (creatures, cost) in [
        (&[][..], 7),
        (&[GRIZZLY_BEARS, GRIZZLY_BEARS][..], 6),
        (&[GRIZZLY_BEARS, SAVANNAH_LIONS][..], 5),
        (changeling, 2),
    ] {
        let start = |mana| {
            Scenario::new()
                .hand(P0, &[VALIANT_CHANGELING])
                .battlefield(P0, creatures)
                .battlefield(P1, &[HILL_GIANT])
                .mana(P0, ManaType::White, mana)
                .build()
        };
        let go = |mana| {
            try_cast(
                &start(mana),
                P0,
                &VALIANT_CHANGELING,
                vec![],
                Payment::from_pool(),
            )
            .is_ok()
        };
        assert!(go(cost) && !go(cost - 1), "{creatures:?}");
    }
}

/// Vesperlark evoked is sacrificed and returns a creature card with power 1
/// or less.
#[test]
fn vesperlark_evoked_returns_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[VESPERLARK])
        .graveyard(P0, &[GIVER_OF_RUNES, GRIZZLY_BEARS])
        .graveyard(P1, &[GIVER_OF_RUNES])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &VESPERLARK,
        vec![],
        paying(AlternativeCost::Evoke),
    ));
    assert!(s.find_in_graveyard(P0, &VESPERLARK).is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let at = |p, card: &OracleId| Target::Object(s.find_in_graveyard(p, card).unwrap());
    for wrong in [
        at(P0, &GRIZZLY_BEARS),
        at(P0, &VESPERLARK),
        at(P1, &GIVER_OF_RUNES),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![wrong]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![at(P0, &GIVER_OF_RUNES)]));
    assert!(s.find_on_battlefield(P0, &GIVER_OF_RUNES).is_some());
}

/// Wall of One Thousand Cuts attacks once its ability has resolved.
#[test]
fn wall_of_one_thousand_cuts_can_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_ONE_THOUSAND_CUTS])
        .mana(P0, ManaType::White, 1)
        .build();
    let wall = bf(&s, P0, &WALL_OF_ONE_THOUSAND_CUTS);
    let able = settle(
        &use_ability(
            &s,
            P0,
            &WALL_OF_ONE_THOUSAND_CUTS,
            "This creature can attack",
            vec![],
        )
        .unwrap(),
    );
    assert!(able.has_keyword(wall, Keyword::Defender));
    let able = to_declare_attackers(&able);
    assert!(try_declare_attack(&able, P0, &[wall], P1).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_ONE_THOUSAND_CUTS])
        .step(Step::DeclareAttackers)
        .build();
    let wall = bf(&s, P0, &WALL_OF_ONE_THOUSAND_CUTS);
    assert!(try_declare_attack(&s, P0, &[wall], P1).is_err());
}

/// Winds of Abandon: the creature's controller fetches a basic land, tapped.
#[test]
fn winds_of_abandon_replaces_a_creature_with_a_land() {
    let s = Scenario::new()
        .hand(P0, &[WINDS_OF_ABANDON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .library(P1, &[PLAINS, FOREST, DARKSTEEL_CITADEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!try_target(&s, P0, &WINDS_OF_ABANDON, mine));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = cast_settled(&s, P0, &WINDS_OF_ABANDON, vec![giant]);
    let (plains, forest) = (
        find_in_library(&s, P1, &PLAINS).unwrap(),
        find_in_library(&s, P1, &FOREST).unwrap(),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![plains, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one creature, one land"
    );
    let s = choose(&s, P1, vec![forest]);
    let land = bf(&s, P1, &FOREST);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Winds of Abandon overloaded: each creature you don't control, and as many
/// lands; with none exiled nobody searches.
#[test]
fn winds_of_abandon_overloads() {
    let start = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[WINDS_OF_ABANDON])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, theirs)
            .library(P1, &[PLAINS, FOREST, DARKSTEEL_CITADEL])
            .mana(P0, ManaType::White, 6)
            .build();
        settle(&cast(
            &s,
            P0,
            &WINDS_OF_ABANDON,
            vec![],
            paying(AlternativeCost::Overload),
        ))
    };
    let s = start(&[HILL_GIANT, GRIZZLY_BEARS]);
    let lands = [PLAINS, FOREST].map(|c| find_in_library(&s, P1, &c).unwrap());
    let s = choose(&s, P1, lands.to_vec());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = start(&[]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Zhalfirin Decoy: only after a creature entered under your control this
/// turn, even one that's gone.
#[test]
fn zhalfirin_decoy_needs_a_creature_to_have_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHALFIRIN_DECOY])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let tap = |s: &GameState| {
        use_ability(
            s,
            P0,
            &ZHALFIRIN_DECOY,
            "Tap target creature",
            vec![Target::Object(giant)],
        )
    };
    assert!(tap(&s).is_err());
    let s = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = settle(&tap(&s).unwrap());
    assert!(s.object(giant).unwrap().tapped);
}
