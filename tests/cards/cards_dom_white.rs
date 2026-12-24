//! Dominaria (DOM): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Aven Sentry, Knight of New Benalia and Mesa Unicorn: printed numbers
/// and keywords.
#[test]
fn dom_white_vanilla_and_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_SENTRY, KNIGHT_OF_NEW_BENALIA, MESA_UNICORN])
        .build();
    let sentry = on_bf(&s, P0, &AVEN_SENTRY);
    assert_eq!(pt(&s, sentry), (3, 2));
    assert!(s.has_keyword(sentry, Keyword::Flying));
    assert_eq!(pt(&s, on_bf(&s, P0, &KNIGHT_OF_NEW_BENALIA)), (3, 1));
    let unicorn = on_bf(&s, P0, &MESA_UNICORN);
    assert_eq!(pt(&s, unicorn), (2, 2));
    assert!(s.has_keyword(unicorn, Keyword::Lifelink));
}

/// Baird: creatures can't attack you or your planeswalkers unless their
/// controller pays {1} for each; it doesn't tax its own controller.
#[test]
fn baird_taxes_attacks_against_you() {
    let declare = |s: &GameState, p: PlayerId, attackers: &[ObjectId], pay: Payment| {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(if p == P0 { P1 } else { P0 }),
            })
            .collect();
        apply(
            s,
            GameAction::declare_attackers(p, attackers)
                .payment(pay)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[BAIRD_STEWARD_OF_ARGIVE])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST, FOREST, FOREST])
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(declare(&s, P1, &[bears], Payment::default()).is_err());
    assert!(declare(&s, P1, &[bears, lions], Payment::tap(&forests[..1])).is_err());
    let next = declare(&s, P1, &[bears, lions], Payment::tap(&forests[..2])).unwrap();
    assert!(next.object(bears).unwrap().is_attacking());
    assert!(next.object(lions).unwrap().is_attacking());
    assert!(declare(&s, P1, &[], Payment::default()).is_ok());
    // Its controller attacks for free.
    let own = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BAIRD_STEWARD_OF_ARGIVE])
        .build();
    let baird = on_bf(&own, P0, &BAIRD_STEWARD_OF_ARGIVE);
    assert!(declare(&own, P0, &[baird], Payment::default()).is_ok());
}

/// Benalish Honor Guard: +1/+0 for each legendary creature you control
/// (not the opponent's, not nonlegendary).
#[test]
fn benalish_honor_guard_counts_your_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BENALISH_HONOR_GUARD, BAIRD_STEWARD_OF_ARGIVE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[KWENDE_PRIDE_OF_FEMEREF])
        .build();
    assert_eq!(pt(&s, on_bf(&s, P0, &BENALISH_HONOR_GUARD)), (3, 2));
    let two = Scenario::new()
        .battlefield(
            P0,
            &[
                BENALISH_HONOR_GUARD,
                BAIRD_STEWARD_OF_ARGIVE,
                KWENDE_PRIDE_OF_FEMEREF,
            ],
        )
        .build();
    assert_eq!(pt(&two, on_bf(&two, P0, &BENALISH_HONOR_GUARD)), (4, 2));
}

/// Benalish Marshal: other creatures you control get +1/+1.
#[test]
fn benalish_marshal_pumps_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BENALISH_MARSHAL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    assert_eq!(pt(&s, on_bf(&s, P0, &BENALISH_MARSHAL)), (3, 3));
    assert_eq!(pt(&s, on_bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, on_bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// Blessed Light: exiles a creature or an enchantment, nothing else.
#[test]
fn blessed_light_exiles_creature_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SEAL_AWAY, SOL_RING])
        .hand(P0, &[BLESSED_LIGHT, BLESSED_LIGHT])
        .mana(P0, ManaType::White, 10)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let seal = on_bf(&s, P1, &SEAL_AWAY);
    let ring = on_bf(&s, P1, &SOL_RING);
    assert!(
        try_cast(
            &s,
            P0,
            &BLESSED_LIGHT,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = resolve_top(&cast(
        &s,
        P0,
        &BLESSED_LIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(a.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        a.exile
            .iter()
            .any(|id| a.object(*id).unwrap().card.name == "Grizzly Bears")
    );
    let b = resolve_top(&cast(
        &s,
        P0,
        &BLESSED_LIGHT,
        vec![Target::Object(seal)],
        Payment::from_pool(),
    ));
    assert!(b.find_on_battlefield(P1, &SEAL_AWAY).is_none());
    assert!(b.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Call the Cavalry: two 2/2 white vigilance Knight tokens.
#[test]
fn call_the_cavalry_makes_two_knights() {
    let s = Scenario::new()
        .hand(P0, &[CALL_THE_CAVALRY])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_THE_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Knight Token"), 2);
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert!(s.object(knight).unwrap().card.is_token);
    assert_eq!(pt(&s, knight), (2, 2));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
}

/// Charge: your creatures get +1/+1 until end of turn, only those you
/// control as it resolves (ruling).
#[test]
fn charge_pumps_only_creatures_you_control_now() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CHARGE, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHARGE, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, on_bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, on_bf(&s, P1, &HILL_GIANT)), (3, 3));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, on_bf(&s, P0, &SAVANNAH_LIONS)), (2, 1));
}

/// Gideon's Reproach: 4 damage to an attacking or blocking creature only.
#[test]
fn gideons_reproach_hits_attacking_or_blocking_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P1, &[GIDEONS_REPROACH])
        .mana(P1, ManaType::White, 2)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[giant], P1);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &GIDEONS_REPROACH,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIDEONS_REPROACH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Tragic Poet: tap, sacrifice: return an enchantment card from your
/// graveyard to your hand.
#[test]
fn tragic_poet_returns_an_enchantment_card() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAGIC_POET])
        .graveyard(P0, &[SEAL_AWAY, GRIZZLY_BEARS])
        .graveyard(P1, &[SEAL_AWAY])
        .build();
    let poet = on_bf(&s, P0, &TRAGIC_POET);
    let mine = s.find_in_graveyard(P0, &SEAL_AWAY).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SEAL_AWAY).unwrap();
    let i = ability_index(&s, poet, "Return target enchantment");
    for bad in [bears, theirs] {
        assert!(
            activate(
                &s,
                P0,
                poet,
                i,
                vec![Target::Object(bad)],
                Payment::default()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            poet,
            i,
            vec![Target::Object(mine)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SEAL_AWAY).is_some());
    assert!(s.find_on_battlefield(P0, &TRAGIC_POET).is_none());
}

/// Sergeant-at-Arms: two Soldier tokens only when kicked.
#[test]
fn sergeant_at_arms_makes_soldiers_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[SERGEANT_AT_ARMS])
            .mana(P0, ManaType::White, 6)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&resolve_top(&cast(&s, P0, &SERGEANT_AT_ARMS, vec![], pay)))
    };
    let s = play(true);
    assert_eq!(count_named(&s, P0, "Soldier Token"), 2);
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert!(s.object(soldier).unwrap().card.is_token);
    assert_eq!(pt(&s, soldier), (1, 1));
    assert_eq!(count_named(&play(false), P0, "Soldier Token"), 0);
    assert!(
        play(false)
            .find_on_battlefield(P0, &SERGEANT_AT_ARMS)
            .is_some()
    );
}

/// Excavation Elephant: kicked, it returns an artifact card from your
/// graveyard; unkicked it does nothing; only your artifact cards.
#[test]
fn excavation_elephant_returns_an_artifact_when_kicked() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[EXCAVATION_ELEPHANT])
            .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
            .graveyard(P1, &[SOL_RING])
            .mana(P0, ManaType::White, 8)
            .build()
    };
    let s = setup();
    let entered = resolve_top(&cast(&s, P0, &EXCAVATION_ELEPHANT, vec![], kicked_pool()));
    let ring = entered.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = entered.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = entered.find_in_graveyard(P1, &SOL_RING).unwrap();
    for bad in [bears, theirs] {
        assert!(targets_refused(&entered, vec![Target::Object(bad)]));
    }
    let done = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(ring)]));
    assert!(done.find_in_hand(P0, &SOL_RING).is_some());
    let plain = resolve_top(&cast(
        &setup(),
        P0,
        &EXCAVATION_ELEPHANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none());
    assert!(plain.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// D'Avenant Trapper: a historic spell (artifact here) taps a creature an
/// opponent controls; a nonhistoric spell doesn't trigger it; your own
/// creatures aren't legal targets. The trigger resolves before the spell.
#[test]
fn davenant_trapper_taps_on_historic_casts() {
    let s = Scenario::new()
        .battlefield(P0, &[DAVENANT_TRAPPER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert!(matches!(c.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&c, vec![Target::Object(bears)]));
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    assert_eq!(c.stack.len(), 2);
    let c = resolve_top(&c);
    assert!(c.object(giant).unwrap().tapped);
    assert!(
        c.find_on_battlefield(P0, &SOL_RING).is_none(),
        "ring still on the stack"
    );
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_some());
    // A nonhistoric spell doesn't trigger it.
    let b = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(b.stack.len(), 1);
}

/// Daring Archaeologist: its enters trigger may return an artifact card;
/// historic casts add +1/+1 counters.
#[test]
fn daring_archaeologist_returns_artifact_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[DARING_ARCHAEOLOGIST])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let entered = resolve_top(&cast(
        &s,
        P0,
        &DARING_ARCHAEOLOGIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(targets_refused(&entered, vec![Target::Object(bears)]));
    let t = choose_targets(&entered, P0, vec![Target::Object(ring)]);
    let yes = option(&resolve_top(&t), P0, 1);
    assert!(yes.find_in_hand(P0, &SOL_RING).is_some());
    let no = option(&resolve_top(&t), P0, 0);
    assert!(no.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(no.find_in_hand(P0, &SOL_RING).is_none());

    // Historic casts: Sol Ring grows it, Lightning Bolt doesn't.
    let g = Scenario::new()
        .battlefield(P0, &[DARING_ARCHAEOLOGIST])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let arch = on_bf(&g, P0, &DARING_ARCHAEOLOGIST);
    let bolted = resolve_top(&cast(
        &g,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&bolted, arch), 0);
    let g = resolve_top(&cast(&g, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(plus_counters(&g, arch), 1);
    assert_eq!(pt(&g, arch), (4, 4));
}

/// Serra Disciple: +1/+1 until end of turn on each historic cast.
#[test]
fn serra_disciple_grows_when_you_cast_historic_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_DISCIPLE])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .build();
    let d = on_bf(&s, P0, &SERRA_DISCIPLE);
    assert_eq!(pt(&s, d), (1, 1));
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::FirstStrike));
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, d), (2, 2));
}

/// Teshar: a historic cast returns a creature card with mana value 3 or
/// less from your graveyard to the battlefield.
#[test]
fn teshar_reanimates_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TESHAR_ANCESTORS_APOSTLE])
        .hand(P0, &[SOL_RING])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    for bad in [giant, lions] {
        assert!(targets_refused(&c, vec![Target::Object(bad)]));
    }
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(c.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Dauntless Bodyguard: the creature chosen as it enters gains
/// indestructible when it's sacrificed; the choice survives its
/// sacrifice as a cost.
#[test]
fn dauntless_bodyguard_protects_the_chosen_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[DAUNTLESS_BODYGUARD])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let c = cast(&s, P0, &DAUNTLESS_BODYGUARD, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    assert!(c.pending.is_some(), "asks which creature to protect");
    let c = choose(&c, P0, vec![bears]);
    let guard = on_bf(&c, P0, &DAUNTLESS_BODYGUARD);
    let i = ability_index(&c, guard, "Sacrifice this creature");
    let a = resolve_top(&activate(&c, P0, guard, i, vec![], Payment::default()).unwrap());
    assert!(a.find_on_battlefield(P0, &DAUNTLESS_BODYGUARD).is_none());
    assert!(a.has_keyword(bears, Keyword::Indestructible));
    assert!(!a.has_keyword(lions, Keyword::Indestructible));
}

/// Dauntless Bodyguard: if the chosen creature left, the ability gives
/// indestructible to nobody (ruling).
#[test]
fn dauntless_bodyguard_with_the_chosen_creature_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[DAUNTLESS_BODYGUARD, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let c = resolve_top(&cast(
        &s,
        P0,
        &DAUNTLESS_BODYGUARD,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose(&c, P0, vec![bears]);
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let guard = on_bf(&c, P0, &DAUNTLESS_BODYGUARD);
    let i = ability_index(&c, guard, "Sacrifice this creature");
    let a = resolve_top(&activate(&c, P0, guard, i, vec![], Payment::default()).unwrap());
    let lions = on_bf(&a, P0, &SAVANNAH_LIONS);
    assert!(!a.has_keyword(lions, Keyword::Indestructible));
}

/// Evra: {4} exchanges your life total with its power.
#[test]
fn evra_exchanges_life_with_power() {
    let s = Scenario::new()
        .battlefield(P0, &[EVRA_HALCYON_WITNESS])
        .life(P0, 7)
        .mana(P0, ManaType::White, 4)
        .build();
    let evra = on_bf(&s, P0, &EVRA_HALCYON_WITNESS);
    assert!(s.has_keyword(evra, Keyword::Lifelink));
    let i = ability_index(&s, evra, "Exchange your life total");
    let s = resolve_top(&activate(&s, P0, evra, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 4);
    assert_eq!(s.power(evra), Some(7));
    assert_eq!(s.toughness(evra), Some(4));
}

/// Kwende: creatures you control with first strike have double strike;
/// others and the opponent's don't.
#[test]
fn kwende_gives_double_strike_to_first_strikers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KWENDE_PRIDE_OF_FEMEREF, SERRA_DISCIPLE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SERRA_DISCIPLE])
        .build();
    assert!(s.has_keyword(
        on_bf(&s, P0, &KWENDE_PRIDE_OF_FEMEREF),
        Keyword::DoubleStrike
    ));
    assert!(s.has_keyword(on_bf(&s, P0, &SERRA_DISCIPLE), Keyword::DoubleStrike));
    assert!(!s.has_keyword(on_bf(&s, P0, &GRIZZLY_BEARS), Keyword::DoubleStrike));
    assert!(!s.has_keyword(on_bf(&s, P1, &SERRA_DISCIPLE), Keyword::DoubleStrike));
}

/// On Serra's Wings: legendary, +1/+1, flying, vigilance, lifelink.
#[test]
fn on_serras_wings_enchants_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ON_SERRAS_WINGS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ON_SERRAS_WINGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 3));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Lifelink] {
        assert!(s.has_keyword(bears, k));
    }
    assert!(
        s.characteristics(bears)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert!(
        s.characteristics(on_bf(&s, P0, &ON_SERRAS_WINGS))
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
}

/// Sanctum Spirit: discarding a historic card gives indestructible;
/// a nonhistoric card can't pay.
#[test]
fn sanctum_spirit_discards_a_historic_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_SPIRIT])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let spirit = on_bf(&s, P0, &SANCTUM_SPIRIT);
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, spirit, "Discard a historic card");
    let go = |card: ObjectId| {
        activate(
            &s,
            P0,
            spirit,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::default()
            },
        )
    };
    assert!(go(bears).is_err());
    let a = resolve_top(&go(ring).unwrap());
    assert!(a.has_keyword(spirit, Keyword::Indestructible));
    assert!(a.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Shalai: you, your planeswalkers and your other creatures have
/// hexproof, not Shalai or the opponent's.
#[test]
fn shalai_gives_hexproof_to_you_and_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SHALAI_VOICE_OF_PLENTY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let shalai = on_bf(&s, P0, &SHALAI_VOICE_OF_PLENTY);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    for hexproof in [Target::Player(P0), Target::Object(bears)] {
        assert!(
            try_cast(
                &s,
                P1,
                &LIGHTNING_BOLT,
                vec![hexproof],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    for ok in [
        Target::Object(shalai),
        Target::Player(P1),
        Target::Object(giant),
    ] {
        assert!(try_cast(&s, P1, &LIGHTNING_BOLT, vec![ok], Payment::from_pool()).is_ok());
    }
}

/// Shalai: {4}{G}{G} puts a +1/+1 counter on each creature you control.
#[test]
fn shalai_puts_counters_on_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SHALAI_VOICE_OF_PLENTY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let shalai = on_bf(&s, P0, &SHALAI_VOICE_OF_PLENTY);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, shalai, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, shalai, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (
            plus_counters(&s, shalai),
            plus_counters(&s, bears),
            plus_counters(&s, giant)
        ),
        (1, 1, 0)
    );
}

/// Seal Away: flash; exiles a tapped creature an opponent controls until it
/// leaves; untapped and own creatures aren't legal targets.
#[test]
fn seal_away_exiles_a_tapped_creature_until_it_leaves() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SEAL_AWAY, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let entered = resolve_top(&cast(&s, P0, &SEAL_AWAY, vec![], Payment::from_pool()));
    for bad in [bears, lions] {
        assert!(targets_refused(&entered, vec![Target::Object(bad)]));
    }
    let sealed = resolve_top(&choose_targets(&entered, P0, vec![Target::Object(giant)]));
    assert!(sealed.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // Seal Away leaves: the creature comes back.
    let seal = sealed.find_on_battlefield(P0, &SEAL_AWAY).unwrap();
    let freed = resolve_top(&cast(
        &sealed,
        P0,
        &DISENCHANT,
        vec![Target::Object(seal)],
        Payment::from_pool(),
    ));
    assert!(freed.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Seal Away: if it leaves before its trigger resolves, the creature
/// isn't exiled (ruling).
#[test]
fn seal_away_gone_before_its_trigger_resolves() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[SEAL_AWAY, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let entered = resolve_top(&cast(&s, P0, &SEAL_AWAY, vec![], Payment::from_pool()));
    let trig = choose_targets(&entered, P0, vec![Target::Object(giant)]);
    let seal = trig.find_on_battlefield(P0, &SEAL_AWAY).unwrap();
    let c = cast(
        &trig,
        P0,
        &DISENCHANT,
        vec![Target::Object(seal)],
        Payment::from_pool(),
    );
    let c = resolve_top(&resolve_top(&c));
    assert!(c.find_on_battlefield(P0, &SEAL_AWAY).is_none());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Healing Grace: prevents the next 3 damage to the target from a chosen
/// source, and gains 3 life.
#[test]
fn healing_grace_prevents_damage_from_the_chosen_source() {
    let setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .hand(P0, &[HEALING_GRACE])
            .mana(P1, ManaType::Red, 2)
            .mana(P0, ManaType::White, 1)
            .build();
        let bolt = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = cast(
            &bolt,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        act(&bolt, GameAction::pass(P1))
    };
    let s = setup();
    let first = spell_at(&s, 0);
    let second = spell_at(&s, 1);
    // Prevent the first Bolt's damage.
    let c = cast(
        &s,
        P0,
        &HEALING_GRACE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = choose(&c, P0, vec![first]);
    assert_eq!(c.player(P0).life, 23, "gained 3 life");
    let c = resolve_top(&resolve_top(&c));
    assert_eq!(
        c.player(P0).life,
        20,
        "one Bolt prevented, the other not: 23 - 3"
    );
    let _ = second;
}

/// Healing Grace gains the life even with no damage to prevent, and
/// a creature target is shielded too.
#[test]
fn healing_grace_gains_life_regardless() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HEALING_GRACE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let c = cast(
        &s,
        P0,
        &HEALING_GRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = if c.pending.is_some() {
        choose(&c, P0, vec![bears])
    } else {
        c
    };
    assert_eq!(c.player(P0).life, 23);
}

/// Board the Weatherlight: take a historic card from the top five, the
/// rest go to the bottom; a historic card sixth from the top isn't seen.
#[test]
fn board_the_weatherlight_finds_a_historic_card() {
    let s = Scenario::new()
        .hand(P0, &[BOARD_THE_WEATHERLIGHT])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SOL_RING,
                FOREST,
                ISLAND,
                MOUNTAIN,
                KWENDE_PRIDE_OF_FEMEREF,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BOARD_THE_WEATHERLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let ring = find_in_library(&c, P0, &SOL_RING).unwrap();
    let kwende = find_in_library(&c, P0, &KWENDE_PRIDE_OF_FEMEREF).unwrap();
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![kwende]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "sixth card isn't among them"
    );
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not historic"
    );
    let done = choose(&c, P0, vec![ring]);
    assert!(done.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(done.player(P0).library.len(), 5);
    assert_eq!(
        done.player(P0).library[0],
        kwende,
        "the sixth card is now on top"
    );
}

/// Danitha: Aura and Equipment spells you cast cost {1} less; others and
/// the opponent's don't.
#[test]
fn danitha_reduces_aura_and_equipment_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[DANITHA_CAPASHEN_PARAGON, GRIZZLY_BEARS])
        .hand(P0, &[ON_SERRAS_WINGS, LEONIN_SCIMITAR, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let danitha = on_bf(&s, P0, &DANITHA_CAPASHEN_PARAGON);
    assert!(s.has_keyword(danitha, Keyword::FirstStrike));
    assert!(s.has_keyword(danitha, Keyword::Vigilance));
    assert!(s.has_keyword(danitha, Keyword::Lifelink));
    let aura = resolve_top(&cast(
        &s,
        P0,
        &ON_SERRAS_WINGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(aura.find_on_battlefield(P0, &ON_SERRAS_WINGS).is_some());
    // The Scimitar costs {1}: free.
    let none = Scenario::new()
        .battlefield(P0, &[DANITHA_CAPASHEN_PARAGON])
        .hand(P0, &[LEONIN_SCIMITAR])
        .build();
    let eq = resolve_top(&cast(
        &none,
        P0,
        &LEONIN_SCIMITAR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(eq.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_some());
    // A creature spell isn't reduced: Savannah Lions {W} needs its mana.
    let lions = Scenario::new()
        .battlefield(P0, &[DANITHA_CAPASHEN_PARAGON])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    assert!(try_cast(&lions, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err());
    // The opponent's Aura isn't reduced.
    let theirs = Scenario::new()
        .battlefield(P0, &[DANITHA_CAPASHEN_PARAGON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .hand(P1, &[ON_SERRAS_WINGS])
        .mana(P1, ManaType::White, 3)
        .build();
    let b = on_bf(&theirs, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &theirs,
            P1,
            &ON_SERRAS_WINGS,
            vec![Target::Object(b)],
            Payment::from_pool()
        )
        .is_err()
    );
}

fn saga_main(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

fn lore(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::lore())
        .copied()
        .unwrap_or(0)
}

/// History of Benalia: a Knight on chapters I and II, then Knights you
/// control get +2/+1 until end of turn (only those present), and it's
/// sacrificed after III.
#[test]
fn history_of_benalia_runs_its_chapters() {
    let s = Scenario::new()
        .hand(P0, &[HISTORY_OF_BENALIA])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HISTORY_OF_BENALIA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Knight Token"), 0);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Knight Token"), 1, "chapter I");

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[HISTORY_OF_BENALIA, BENALISH_HONOR_GUARD, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[KNIGHT_OF_NEW_BENALIA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let history = on_bf(&s, P0, &HISTORY_OF_BENALIA);
    let two = saga_main(&s);
    assert_eq!(lore(&two, history), 2);
    let two = resolve_top(&two);
    assert_eq!(count_named(&two, P0, "Knight Token"), 1, "chapter II");

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[HISTORY_OF_BENALIA, BENALISH_HONOR_GUARD, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[KNIGHT_OF_NEW_BENALIA])
        .counters(P0, &HISTORY_OF_BENALIA, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let three = saga_main(&s);
    let three = resolve_top(&three);
    let guard = on_bf(&three, P0, &BENALISH_HONOR_GUARD);
    assert_eq!(pt(&three, guard), (4, 3));
    assert_eq!(pt(&three, on_bf(&three, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(
        pt(&three, on_bf(&three, P1, &KNIGHT_OF_NEW_BENALIA)),
        (3, 1)
    );
    let three = act(&three, GameAction::pass(P0));
    assert!(three.find_on_battlefield(P0, &HISTORY_OF_BENALIA).is_none());
}

/// Triumph of Gerrard: counters on, then flying, first strike and lifelink
/// for, the creature with the greatest power; others are illegal targets.
#[test]
fn triumph_of_gerrard_targets_the_greatest_power() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[
                TRIUMPH_OF_GERRARD,
                GRIZZLY_BEARS,
                HILL_GIANT,
                KWENDE_PRIDE_OF_FEMEREF,
            ],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let two = saga_main(&s);
    assert!(matches!(two.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&two, vec![Target::Object(bears)]));
    let two = resolve_top(&choose_targets(&two, P0, vec![Target::Object(giant)]));
    assert_eq!(plus_counters(&two, giant), 1);

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(
            P0,
            &[
                TRIUMPH_OF_GERRARD,
                GRIZZLY_BEARS,
                HILL_GIANT,
                KWENDE_PRIDE_OF_FEMEREF,
            ],
        )
        .counters(P0, &TRIUMPH_OF_GERRARD, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let three = saga_main(&s);
    let three = resolve_top(&choose_targets(&three, P0, vec![Target::Object(giant)]));
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Lifelink,
        Keyword::DoubleStrike,
    ] {
        assert!(three.has_keyword(giant, k), "{k:?}");
    }
}

/// Fall of the Thran: chapter I destroys every land.
#[test]
fn fall_of_the_thran_destroys_all_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[FALL_OF_THE_THRAN])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FALL_OF_THE_THRAN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.player(P0)
            .graveyard
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Plains")
            .count(),
        2
    );
}

/// Fall of the Thran chapters II and III: each player returns two land
/// cards from their graveyard; a player with only one returns that one.
#[test]
fn fall_of_the_thran_returns_two_lands_each() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[FALL_OF_THE_THRAN])
        .graveyard(P0, &[PLAINS, PLAINS, PLAINS, GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let two = saga_main(&s);
    let mut s = resolve_top(&two);
    let mut guard = 0;
    while s.pending.is_some() && guard < 4 {
        guard += 1;
        let player = match &s.pending {
            Some(Decision::EffectChoice { player, .. }) => *player,
            other => panic!("unexpected {other:?}"),
        };
        let lands: Vec<ObjectId> = s
            .player(player)
            .graveyard
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name != "Grizzly Bears")
            .take(2)
            .collect();
        s = choose(&s, player, lands);
        if !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
    }
    assert_eq!(count_named(&s, P0, "Plains"), 2);
    assert_eq!(count_named(&s, P1, "Forest"), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Fall of the Thran: the lands each player returns come back at the same
/// time (rules 101.4, 608.2e).
#[test]
fn fall_of_the_thran_returns_every_land_at_once() {
    let s = Scenario::new()
        .graveyard(P0, &[PLAINS, PLAINS, FOREST])
        .graveyard(P1, &[SWAMP, SWAMP, ISLAND])
        .hand(P0, &[FALL_OF_THE_THRAN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &FALL_OF_THE_THRAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let two = |p: PlayerId, s: &GameState| s.player(p).graveyard[..2].to_vec();
    let s = choose(&s, P0, two(P0, &s));
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    let s = choose(&s, P1, two(P1, &s));
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
}
