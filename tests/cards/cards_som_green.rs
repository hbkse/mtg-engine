//! Behaviour tests for the green Scars of Mirrodin (SOM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Acid Web Spider: "Reach. When this creature enters, you may destroy
/// target Equipment."
#[test]
fn acid_web_spider_may_destroy_an_equipment() {
    let s = Scenario::new()
        .hand(P0, &[ACID_WEB_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &LEONIN_SCIMITAR, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let scimitar = s.find_on_battlefield(P1, &LEONIN_SCIMITAR).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ACID_WEB_SPIDER,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(scimitar)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert!(yes.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());
    let no = option(&c, P0, 0);
    assert!(no.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_some());
    let spider = yes.find_on_battlefield(P0, &ACID_WEB_SPIDER).unwrap();
    assert!(yes.has_keyword(spider, Keyword::Reach));
}

/// Alpha Tyrranax: a vanilla 6/5.
#[test]
fn alpha_tyrranax_is_a_vanilla_six_five() {
    let s = Scenario::new().battlefield(P0, &[ALPHA_TYRRANAX]).build();
    let id = s.find_on_battlefield(P0, &ALPHA_TYRRANAX).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(5)));
}

/// Asceticism: "Creatures you control have hexproof." Opponents can't
/// target them; you can.
#[test]
fn asceticism_gives_your_creatures_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ASCETICISM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Asceticism: "{1}{G}: Regenerate target creature." Ruling: any creature,
/// not just yours.
#[test]
fn asceticism_regenerates_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ASCETICISM, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let asc = s.find_on_battlefield(P0, &ASCETICISM).unwrap();
    let i = ability_index(&s, asc, "Regenerate target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            asc,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped, "regenerated");
}

/// Bellowing Tanglewurm: "Intimidate. Other green creatures you control have
/// intimidate."
#[test]
fn bellowing_tanglewurm_gives_other_green_creatures_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLOWING_TANGLEWURM, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let wurm = s.find_on_battlefield(P0, &BELLOWING_TANGLEWURM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Intimidate));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    assert!(!s.has_keyword(giant, Keyword::Intimidate), "red");
    assert!(!s.has_keyword(theirs, Keyword::Intimidate), "not yours");
}

/// Blight Mamba: "Infect. {1}{G}: Regenerate this creature."
#[test]
fn blight_mamba_has_infect_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHT_MAMBA, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mamba = s.find_on_battlefield(P0, &BLIGHT_MAMBA).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.has_keyword(mamba, Keyword::Infect));
    let i = ability_index(&s, mamba, "Regenerate");
    let s = resolve_top(&activate(&s, P0, mamba, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mamba)],
        Payment::tap(&[mountain]),
    ));
    let mamba = s.find_on_battlefield(P0, &BLIGHT_MAMBA).unwrap();
    assert!(s.object(mamba).unwrap().tapped, "regenerated");
}

/// Blunt the Assault: "You gain 1 life for each creature on the battlefield.
/// Prevent all combat damage that would be dealt this turn." Ruling: every
/// creature counts, not just attackers and blockers.
#[test]
fn blunt_the_assault_gains_life_and_prevents_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[BLUNT_THE_ASSAULT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLUNT_THE_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23, "three creatures");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20, "combat damage prevented");
}

/// Carapace Forger: "Metalcraft - This creature gets +2/+2 as long as you
/// control three or more artifacts."
#[test]
fn carapace_forger_grows_with_metalcraft() {
    let build = |rings: usize| {
        let mut cards = vec![CARAPACE_FORGER];
        cards.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new().battlefield(P0, &cards).build()
    };
    let s = build(3);
    let id = s.find_on_battlefield(P0, &CARAPACE_FORGER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    let s = build(2);
    let id = s.find_on_battlefield(P0, &CARAPACE_FORGER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Carrion Call: "Create two 1/1 green Phyrexian Insect creature tokens with
/// infect."
#[test]
fn carrion_call_makes_two_phyrexian_insects() {
    let s = Scenario::new()
        .hand(P0, &[CARRION_CALL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CARRION_CALL, vec![], Payment::from_pool()));
    let insects: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Phyrexian Insect Token")
        })
        .collect();
    assert_eq!(insects.len(), 2);
    for id in insects {
        assert!(s.has_keyword(id, Keyword::Infect));
        assert!(s.characteristics(id).unwrap().has_subtype("Phyrexian"));
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    }
}

/// Copperhorn Scout: "Whenever this creature attacks, untap each other
/// creature you control." Ruling: regardless of whether it was attacking.
#[test]
fn copperhorn_scout_untaps_your_other_creatures_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[COPPERHORN_SCOUT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let scout = s.find_on_battlefield(P0, &COPPERHORN_SCOUT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[scout], P1);
    let s = settle(&s);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped, "not the opponent's");
}

/// Cystbearer: infect.
#[test]
fn cystbearer_has_infect() {
    let s = Scenario::new().battlefield(P0, &[CYSTBEARER]).build();
    let id = s.find_on_battlefield(P0, &CYSTBEARER).unwrap();
    assert!(s.has_keyword(id, Keyword::Infect));
    let s = hit_unblocked(&s, id);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Ezuri, Renegade Leader: "{G}: Regenerate another target Elf." Ruling: it
/// can't affect itself.
#[test]
fn ezuri_regenerates_another_elf_only() {
    let s = Scenario::new()
        .battlefield(P0, &[EZURI_RENEGADE_LEADER, COPPERHORN_SCOUT, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ezuri = s.find_on_battlefield(P0, &EZURI_RENEGADE_LEADER).unwrap();
    let scout = s.find_on_battlefield(P0, &COPPERHORN_SCOUT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, ezuri, "Regenerate another");
    assert!(
        activate(
            &s,
            P0,
            ezuri,
            i,
            vec![Target::Object(ezuri)],
            Payment::from_pool()
        )
        .is_err(),
        "not itself"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ezuri,
            i,
            vec![Target::Object(scout)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(scout)],
        Payment::tap(&[mountain]),
    ));
    let scout = s.find_on_battlefield(P0, &COPPERHORN_SCOUT).unwrap();
    assert!(s.object(scout).unwrap().tapped, "regenerated");
}

/// Ezuri, Renegade Leader: "{2}{G}{G}{G}: Elf creatures you control get
/// +3/+3 and gain trample until end of turn." Itself included; non-Elves and
/// the opponent's Elves not; Elves that arrive later not (ruling).
#[test]
fn ezuri_pumps_your_elves() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EZURI_RENEGADE_LEADER, COPPERHORN_SCOUT, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[COPPERHORN_SCOUT])
        .hand(P0, &[EZURIS_ARCHERS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ezuri = s.find_on_battlefield(P0, &EZURI_RENEGADE_LEADER).unwrap();
    let scout = s.find_on_battlefield(P0, &COPPERHORN_SCOUT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &COPPERHORN_SCOUT).unwrap();
    let i = ability_index(&s, ezuri, "Elf creatures you control get");
    let s = resolve_top(&activate(&s, P0, ezuri, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(ezuri), Some(5));
    assert_eq!(s.power(scout), Some(4));
    assert!(s.has_keyword(scout, Keyword::Trample));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(1));
    let s = resolve_top(&cast(&s, P0, &EZURIS_ARCHERS, vec![], Payment::from_pool()));
    let archers = s.find_on_battlefield(P0, &EZURIS_ARCHERS).unwrap();
    assert_eq!(s.power(archers), Some(1), "arrived later");
}

/// Ezuri's Archers: "Reach. Whenever this creature blocks a creature with
/// flying, this creature gets +3/+0 until end of turn." Not for a
/// non-flyer.
#[test]
fn ezuris_archers_get_stronger_blocking_fliers() {
    let build = |attacker: OracleId| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[EZURIS_ARCHERS])
            .battlefield(P1, &[attacker])
            .build()
    };
    let run = |attacker: OracleId| {
        let s = build(attacker.clone());
        let archers = s.find_on_battlefield(P0, &EZURIS_ARCHERS).unwrap();
        let a = s.find_on_battlefield(P1, &attacker).unwrap();
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[a], P0);
        let s = to_declare_blockers(&s);
        let s = block(&s, P0, archers, a);
        (settle(&s), archers)
    };
    let (s, archers) = run(SERRA_ANGEL);
    assert_eq!(s.power(archers), Some(4));
    let (s, archers) = run(GRIZZLY_BEARS);
    assert_eq!(s.power(archers), Some(1));
}

/// Ezuri's Brigade: "Metalcraft - As long as you control three or more
/// artifacts, this creature gets +4/+4 and has trample."
#[test]
fn ezuris_brigade_grows_and_tramples_with_metalcraft() {
    let build = |rings: usize| {
        let mut cards = vec![EZURIS_BRIGADE];
        cards.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new().battlefield(P0, &cards).build()
    };
    let s = build(3);
    let id = s.find_on_battlefield(P0, &EZURIS_BRIGADE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(8), Some(8)));
    assert!(s.has_keyword(id, Keyword::Trample));
    let s = build(2);
    let id = s.find_on_battlefield(P0, &EZURIS_BRIGADE).unwrap();
    assert_eq!(s.power(id), Some(4));
    assert!(!s.has_keyword(id, Keyword::Trample));
}

/// Liege of the Tangle: "Whenever this creature deals combat damage to a
/// player, you may choose any number of target lands you control and put an
/// awakening counter on each of them. Each of those lands is an 8/8 green
/// Elemental creature for as long as it has an awakening counter on it.
/// They're still lands."
#[test]
fn liege_of_the_tangle_awakens_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[LIEGE_OF_THE_TANGLE, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let liege = s.find_on_battlefield(P0, &LIEGE_OF_THE_TANGLE).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[liege], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(forests[0])]);
    let s = settle(&s);
    let c = s.characteristics(forests[0]).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.has_subtype("Elemental"));
    assert_eq!(
        (s.power(forests[0]), s.toughness(forests[0])),
        (Some(8), Some(8))
    );
    assert!(
        !s.characteristics(forests[1])
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    assert_eq!(s.player(P1).life, 12, "Liege's own 8 damage");
}

/// Liege of the Tangle: only lands you control may be chosen, and none at
/// all is fine.
#[test]
fn liege_of_the_tangle_targets_only_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[LIEGE_OF_THE_TANGLE, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let liege = s.find_on_battlefield(P0, &LIEGE_OF_THE_TANGLE).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[liege], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let none = settle(&choose_targets(&s, P0, vec![]));
    let forest = none.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        !none
            .characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Lifesmith: "Whenever you cast an artifact spell, you may pay {1}. If you
/// do, you gain 3 life."
#[test]
fn lifesmith_gains_life_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFESMITH])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let paid = settle(&pay(&c, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 23);
    let declined = settle(&pay(&c, P0, None));
    assert_eq!(declined.player(P0).life, 20);
}

/// Molder Beast: "Trample. Whenever an artifact is put into a graveyard from
/// the battlefield, this creature gets +2/+0 until end of turn." Any
/// artifact, anyone's; nothing else.
#[test]
fn molder_beast_grows_when_an_artifact_is_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLDER_BEAST, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[SHATTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let beast = s.find_on_battlefield(P0, &MOLDER_BEAST).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(beast, Keyword::Trample));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(beast), Some(5), "a nonartifact creature died");
    let s = settle(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(beast), Some(7));
}

/// Putrefax: "Trample, haste. Infect. At the beginning of the end step,
/// sacrifice this creature."
#[test]
fn putrefax_hits_hard_then_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[PUTREFAX])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &PUTREFAX, vec![], Payment::from_pool()));
    let p = s.find_on_battlefield(P0, &PUTREFAX).unwrap();
    assert!(s.has_keyword(p, Keyword::Haste) && s.has_keyword(p, Keyword::Infect));
    assert!(s.has_keyword(p, Keyword::Trample));
    let s = hit_unblocked(&s, p);
    assert_eq!(s.player(P1).poison(), 5);
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P0, &PUTREFAX).is_none());
    assert!(s.find_in_graveyard(P0, &PUTREFAX).is_some());
}

/// Tangle Angler: "Infect. {G}: Target creature blocks this creature this
/// turn if able." Ruling: it doesn't force you to attack; a forced blocker
/// that can block must.
#[test]
fn tangle_angler_forces_a_creature_to_block_it() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLE_ANGLER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angler = s.find_on_battlefield(P0, &TANGLE_ANGLER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(angler, Keyword::Infect));
    let i = ability_index(&s, angler, "blocks this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            angler,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[angler], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err(), "must block");
    assert!(
        try_declare_blocks(&s, P1, &[(giant, angler)]).is_err(),
        "the Bears must"
    );
    assert!(try_declare_blocks(&s, P1, &[(bears, angler)]).is_ok());
}

/// Tangle Angler: not attacking, the targeted creature is free.
#[test]
fn tangle_angler_does_not_force_anything_if_it_stays_home() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLE_ANGLER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angler = s.find_on_battlefield(P0, &TANGLE_ANGLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, angler, "blocks this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            angler,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

/// Tel-Jilad Defiance: "Target creature gains protection from artifacts
/// until end of turn. Draw a card." An artifact creature can't block it and
/// Equipment falls off.
#[test]
fn tel_jilad_defiance_protects_from_artifacts_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[TEL_JILAD_DEFIANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GRIZZLY_BEARS)
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let scimitar = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEL_JILAD_DEFIANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    assert_eq!(
        s.object(scimitar).unwrap().attached_to,
        None,
        "Equipment can't stay attached to it"
    );
    let s2 = Scenario::new()
        .hand(P0, &[TEL_JILAD_DEFIANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s2.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter2 = s2.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s2 = resolve_top(&cast(
        &s2,
        P0,
        &TEL_JILAD_DEFIANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s2 = to_declare_attackers(&s2);
    let s2 = attack(&s2, P0, &[bears], P1);
    let s2 = to_declare_blockers(&s2);
    assert!(try_declare_blocks(&s2, P1, &[(thopter2, bears)]).is_err());
}

/// Tel-Jilad Fallen: "Protection from artifacts. Infect." Artifact creatures
/// can't block it.
#[test]
fn tel_jilad_fallen_cant_be_blocked_by_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TEL_JILAD_FALLEN])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let fallen = s.find_on_battlefield(P0, &TEL_JILAD_FALLEN).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(fallen, Keyword::Infect));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[fallen], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(thopter, fallen)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, fallen)]).is_ok());
}

/// Untamed Might: "Target creature gets +X/+X until end of turn."
#[test]
fn untamed_might_pumps_by_x() {
    let s = Scenario::new()
        .hand(P0, &[UNTAMED_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &UNTAMED_MIGHT,
        vec![Target::Object(bears)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Viridian Revel: "Whenever an artifact is put into an opponent's graveyard
/// from the battlefield, you may draw a card." Ruling: whose graveyard
/// matters, not who controlled it.
#[test]
fn viridian_revel_draws_when_an_opponents_artifact_goes_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VIRIDIAN_REVEL, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[SHATTER, SHATTER])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let mine = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let c = cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    let c = resolve_top(&resolve_top(&c));
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 2, "Shatter left, one drawn");
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 1);
    // Your own artifact doesn't trigger it.
    let own = settle(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(own.pending.is_none());
    assert_eq!(own.player(P0).hand.len(), 1);
}

/// Wing Puncture: "Target creature you control deals damage equal to its
/// power to target creature with flying." One-sided: no damage back.
#[test]
fn wing_puncture_shoots_down_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[WING_PUNCTURE])
        .battlefield(P0, &[ALPHA_TYRRANAX])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let tyrranax = s.find_on_battlefield(P0, &ALPHA_TYRRANAX).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WING_PUNCTURE,
            vec![Target::Object(tyrranax), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &WING_PUNCTURE,
            vec![Target::Object(giant), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WING_PUNCTURE,
        vec![Target::Object(tyrranax), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.object(tyrranax).unwrap().damage, 0);
}

/// Withstand Death: "Target creature gains indestructible until end of turn."
#[test]
fn withstand_death_saves_a_creature_from_destruction() {
    let s = Scenario::new()
        .hand(P0, &[WITHSTAND_DEATH, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHSTAND_DEATH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}
