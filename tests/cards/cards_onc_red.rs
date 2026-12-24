//! Behaviour tests for the red cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn chiss_goria_costs_less_by_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[CHISS_GORIA_FORGE_TYRANT])
        .battlefield(P0, &[SOL_RING, MEMNITE])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(
        &s,
        P0,
        &CHISS_GORIA_FORGE_TYRANT,
        vec![],
        Payment::from_pool(),
    );
    assert!(
        s.player(P0).mana_pool.units.is_empty(),
        "{{4}}{{R}}{{R}}{{R}}"
    );
}

#[test]
fn chiss_goria_casts_one_artifact_spell_from_five_cards_with_affinity() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHISS_GORIA_FORGE_TYRANT, SOL_RING, MIND_STONE])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(
            P0,
            &[
                GILDED_LOTUS,
                DARKSTEEL_INGOT,
                SHOCK,
                FOREST,
                FOREST,
                MEMNITE,
            ],
        )
        .unknown_library(P1, 5)
        .build();
    let dragon = bf(&s, P0, &CHISS_GORIA_FORGE_TYRANT);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    assert_eq!(s.exile.len(), 5);
    let from_exile = |s: &GameState, card: &OracleId, targets, lands: &[ObjectId]| {
        cast_from(s, P0, exiled(s, card), targets, Payment::tap(lands))
    };
    let shock = from_exile(&s, &SHOCK, vec![Target::Player(P1)], &lands[..1]);
    assert!(shock.is_err(), "not an artifact");
    assert!(
        from_exile(&s, &GILDED_LOTUS, vec![], &lands).is_err(),
        "you cast it when you could cast it"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // {5} less two artifacts.
    assert!(from_exile(&s, &GILDED_LOTUS, vec![], &lands[..2]).is_err());
    let s = resolve_top(&from_exile(&s, &GILDED_LOTUS, vec![], &lands).unwrap());
    let lotus = bf(&s, P0, &GILDED_LOTUS);
    assert!(!s.object(lotus).unwrap().tapped);
    // Three artifacts now: the Ingot would be free, but only one spell.
    assert!(from_exile(&s, &DARKSTEEL_INGOT, vec![], &[]).is_err());
}

#[test]
fn goldwardens_gambit_arms_rebels_with_different_equipment() {
    let s = Scenario::new()
        .hand(P0, &[GOLDWARDENS_GAMBIT])
        .battlefield(P0, &[BONESPLITTER, LEONIN_SCIMITAR, SOL_RING])
        .mana(P0, ManaType::Red, 6)
        .build();
    let axe = bf(&s, P0, &BONESPLITTER);
    let sword = bf(&s, P0, &LEONIN_SCIMITAR);
    // {6}{R}{R} less two Equipment.
    let s = cast(&s, P0, &GOLDWARDENS_GAMBIT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![axe]);
    let again = GameAction::ChooseObjects {
        player: P0,
        objects: vec![axe],
    };
    assert!(
        apply(&s, again, &ApplyFlags::NONE).is_err(),
        "it's attached"
    );
    let mut s = choose(&s, P0, vec![]);
    s = choose(&s, P0, vec![sword]);
    assert!(s.pending.is_none(), "no Equipment left");
    let rebels: Vec<ObjectId> = s.creatures_controlled_by(P0);
    assert_eq!(rebels.len(), 5);
    assert!(rebels.iter().all(|r| s.has_keyword(*r, Keyword::Haste)));
    let holder = |id| s.object(id).unwrap().attached_to.unwrap();
    assert!(rebels.contains(&holder(axe)) && rebels.contains(&holder(sword)));
    assert_ne!(holder(axe), holder(sword));
}

#[test]
fn hexplate_wallbreaker_untaps_attackers_and_adds_one_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &HEXPLATE_WALLBREAKER, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    assert_eq!(pt(&s, bears), (4, 4));
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bears, giant], P1));
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    assert!(!tapped(&s, bears) && !tapped(&s, giant), "each attacker");
    let s = to_declare_attackers(&s);
    assert_eq!(s.player(P1).life, 13);
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.stack.is_empty(), "not the first combat phase");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 9);
}

#[test]
fn roar_of_resistance_pumps_whoever_attacks_your_opponents() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ROAR_OF_RESISTANCE])
            .battlefield(active, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2)
            .build();
        let bears = bf(&s, active, &GRIZZLY_BEARS);
        let other = if active == P0 { P1 } else { P0 };
        let s = resolve_top(&attack(&s, active, &[bears], other));
        assert_eq!(pt(&pay(&s, P0, None), bears), (2, 2));
        let paid = pay(&s, P0, Some(Payment::from_pool()));
        let power = if active == P0 { 4 } else { 2 };
        assert_eq!(pt(&paid, bears), (power, 2), "not one attacking you");
    }
}

#[test]
fn roar_of_resistance_gives_creature_tokens_haste() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_THE_ALARM])
        .battlefield(P0, &[ROAR_OF_RESISTANCE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    for id in s.creatures_controlled_by(P0) {
        let token = s.object(id).unwrap().card.is_token;
        assert_eq!(s.has_keyword(id, Keyword::Haste), token);
    }
}

#[test]
fn vulshok_factory_forges_a_golem_by_its_charge_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[VULSHOK_FACTORY])
        .counters(P0, &VULSHOK_FACTORY, CounterKind::Named("charge".into()), 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let factory = bf(&s, P0, &VULSHOK_FACTORY);
    let mana = activate(&s, P0, factory, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.units.len(), 4);
    let charge = CounterKind::Named("charge".into());
    assert_eq!(mana.object(factory).unwrap().counter(&charge), 4);
    let s = resolve_top(&use_ability(&s, P0, &VULSHOK_FACTORY, "Golem", vec![]).unwrap());
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!(pt(&s, golem), (3, 3));
    assert!(s.has_keyword(golem, Keyword::Haste));
}
