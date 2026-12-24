//! Dominaria (DOM): green cards.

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

fn saga_main(s: &GameState) -> GameState {
    advance_until(s, |s| s.pending.is_some() || !s.stack.is_empty())
}

fn library_len(s: &GameState, p: PlayerId) -> usize {
    s.player(p).library.len()
}

fn graveyard_len(s: &GameState, p: PlayerId) -> usize {
    s.player(p).graveyard.len()
}

/// Ancient Animus: a +1/+1 counter only on a legendary creature, then they
/// fight; both targets are required.
#[test]
fn ancient_animus_counters_legendary_creatures_then_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[BAIRD_STEWARD_OF_ARGIVE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ANCIENT_ANIMUS, ANCIENT_ANIMUS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let baird = on_bf(&s, P0, &BAIRD_STEWARD_OF_ARGIVE);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &ANCIENT_ANIMUS,
            vec![Target::Object(baird)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &ANCIENT_ANIMUS,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let legend = resolve_top(&cast(
        &s,
        P0,
        &ANCIENT_ANIMUS,
        vec![Target::Object(baird), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&legend, baird), 1);
    assert!(legend.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(legend.object(baird).unwrap().damage, 3);
    let _ = bears;
    // A nonlegendary creature gets no counter.
    let s = Scenario::new()
        .battlefield(P0, &[COLD_WATER_SNAPPER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ANCIENT_ANIMUS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let snapper = on_bf(&s, P0, &COLD_WATER_SNAPPER);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &ANCIENT_ANIMUS,
        vec![Target::Object(snapper), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&plain, snapper), 0);
    assert_eq!(plain.object(snapper).unwrap().damage, 3);
    assert!(plain.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Arbor Armament: a +1/+1 counter and reach until end of turn.
#[test]
fn arbor_armament_adds_a_counter_and_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARBOR_ARMAMENT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARBOR_ARMAMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Reach));
}

/// Baloth Gorger and Untamed Kavu: three counters when kicked.
#[test]
fn baloth_gorger_and_untamed_kavu_enter_with_counters_when_kicked() {
    let play = |card: OracleId, mana: u32, kicked: bool| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Green, mana)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &card, vec![], pay));
        let id = on_bf(&s, P0, &card);
        (s, id)
    };
    let (s, g) = play(BALOTH_GORGER, 8, false);
    assert_eq!(pt(&s, g), (4, 4));
    let (s, g) = play(BALOTH_GORGER, 8, true);
    assert_eq!(pt(&s, g), (7, 7));
    let (s, k) = play(UNTAMED_KAVU, 5, false);
    assert_eq!(pt(&s, k), (2, 2));
    assert!(s.has_keyword(k, Keyword::Vigilance) && s.has_keyword(k, Keyword::Trample));
    let (s, k) = play(UNTAMED_KAVU, 5, true);
    assert_eq!(pt(&s, k), (5, 5));
}

/// Broken Bond: destroy an artifact or enchantment, then you may put a
/// land card from your hand onto the battlefield (not another card).
#[test]
fn broken_bond_destroys_and_may_put_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[BROKEN_BOND, FOREST, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = on_bf(&s, P1, &SOL_RING);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &BROKEN_BOND,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &BROKEN_BOND,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(c.find_in_graveyard(P1, &SOL_RING).is_some());
    let lions = c.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = c.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&c, P0, vec![forest]);
    assert!(yes.find_on_battlefield(P0, &FOREST).is_some());
    let no = choose(&c, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
}

/// Corrosive Ooze: when it blocks an equipped creature (or is blocked by
/// one), destroy the Equipment attached to that creature at end of combat,
/// even if the Ooze is gone by then.
#[test]
fn corrosive_ooze_destroys_equipment_at_end_of_combat() {
    // The Ooze blocks an equipped attacker.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[CORROSIVE_OOZE])
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let ooze = on_bf(&s, P1, &CORROSIVE_OOZE);
    let c = attack(&s, P0, &[bears], P1);
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let c = act(
        &c,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: ooze,
                attacker: bears,
            }],
        )
        .build(),
    );
    assert!(c.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_some());
    let c = advance_until(&c, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert!(c.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_some());
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &LEONIN_SCIMITAR).is_none());
    assert!(c.find_in_graveyard(P0, &LEONIN_SCIMITAR).is_some());

    // The Ooze attacks and is blocked by an equipped creature.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CORROSIVE_OOZE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &LEONIN_SCIMITAR, P1, &GRIZZLY_BEARS)
        .build();
    let ooze = on_bf(&s, P0, &CORROSIVE_OOZE);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let c = attack(&s, P0, &[ooze], P1);
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let c = act(
        &c,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: ooze,
            }],
        )
        .build(),
    );
    let c = advance_until(&c, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());

    // An unequipped blocker doesn't trigger it.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, LEONIN_SCIMITAR])
        .battlefield(P1, &[CORROSIVE_OOZE])
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let ooze = on_bf(&s, P1, &CORROSIVE_OOZE);
    let c = attack(&s, P0, &[bears], P1);
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let c = act(
        &c,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: ooze,
                attacker: bears,
            }],
        )
        .build(),
    );
    assert!(c.stack.is_empty());
}

/// Elfhame Druid: {T}: Add {G}; or {T}: Add {G}{G} to cast kicked spells
/// only.
#[test]
fn elfhame_druid_makes_extra_mana_for_kicked_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ELFHAME_DRUID])
        .hand(P0, &[UNTAMED_KAVU])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let druid = on_bf(&s, P0, &ELFHAME_DRUID);
    let plain = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(plain.player(P0).mana_pool.get(ManaType::Green), 1);
    let c = activate_for_mana(&s, P0, druid, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Green), 2);
    // Unkicked, the restricted {G}{G} plus {C}{C}{C} can't pay {1}{G}...
    // only {C}{C}{C} remain usable, and {G} is needed.
    assert!(try_cast(&c, P0, &UNTAMED_KAVU, vec![], Payment::from_pool()).is_err());
    let kicked = resolve_top(&cast(&c, P0, &UNTAMED_KAVU, vec![], kicked_pool()));
    assert_eq!(pt(&kicked, on_bf(&kicked, P0, &UNTAMED_KAVU)), (5, 5));
}

/// Fungal Plots: exile a creature card from your graveyard for a Saproling;
/// sacrifice two Saprolings to gain 2 life and draw.
#[test]
fn fungal_plots_makes_and_eats_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNGAL_PLOTS])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[SPORE_SWARM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let plots = on_bf(&s, P0, &FUNGAL_PLOTS);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let make = ability_index(&s, plots, "Create a 1/1");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, plots, make, vec![], pay(ring)).is_err());
    let c = resolve_top(&activate(&s, P0, plots, make, vec![], pay(bears)).unwrap());
    assert_eq!(count_named(&c, P0, "Saproling Token"), 1);
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    // Three Saprolings from Spore Swarm, then eat two.
    let c = resolve_top(&cast(&c, P0, &SPORE_SWARM, vec![], Payment::from_pool()));
    assert_eq!(count_named(&c, P0, "Saproling Token"), 4);
    let saps = c
        .permanents()
        .filter(|o| o.card.name == "Saproling Token")
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let eat = ability_index(&c, plots, "Sacrifice two Saprolings");
    let one = Payment {
        additional: vec![AdditionalCost::Sacrifice(saps[0])],
        ..Payment::default()
    };
    assert!(activate(&c, P0, plots, eat, vec![], one).is_err());
    let two = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(saps[0]),
            AdditionalCost::Sacrifice(saps[1]),
        ],
        ..Payment::default()
    };
    let c = resolve_top(&activate(&c, P0, plots, eat, vec![], two).unwrap());
    assert_eq!(c.player(P0).life, 22);
    assert!(c.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(count_named(&c, P0, "Saproling Token"), 2);
}

/// Gaea's Blessing: a player shuffles up to three target cards from their
/// graveyard into their library, and you draw.
#[test]
fn gaeas_blessing_shuffles_graveyard_cards_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GAEAS_BLESSING])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT, FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GAEAS_BLESSING,
        vec![
            Target::Player(P0),
            Target::Object(ids[0]),
            Target::Object(ids[1]),
            Target::Object(ids[2]),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(library_len(&c, P0), 5, "3 + 3 - 1 drawn");
    assert_eq!(c.player(P0).hand.len(), 1);
    assert!(c.find_in_graveyard(P0, &FOREST).is_some());
    // With no card targets it still resolves and draws.
    let none = resolve_top(&cast(
        &s,
        P0,
        &GAEAS_BLESSING,
        vec![
            Target::Player(P0),
            Target::Unchosen,
            Target::Unchosen,
            Target::Unchosen,
        ],
        Payment::from_pool(),
    ));
    assert_eq!(none.player(P0).hand.len(), 1);
}

/// Gaea's Blessing: when it's put into your graveyard from your library,
/// shuffle your graveyard into your library.
#[test]
fn gaeas_blessing_shuffles_your_graveyard_when_milled() {
    let s = Scenario::new()
        .hand(P0, &[HOMARID_EXPLORER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[GAEAS_BLESSING, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &HOMARID_EXPLORER,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Player(P0)]);
    let c = resolve_top(&c);
    assert_eq!(graveyard_len(&c, P0), 5, "milled four, trigger waiting");
    let c = resolve_top(&c);
    assert_eq!(graveyard_len(&c, P0), 0);
    assert_eq!(library_len(&c, P0), 5);
}

/// Gaea's Protector: must be blocked if able.
#[test]
fn gaeas_protector_must_be_blocked_if_able() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAEAS_PROTECTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let protector = on_bf(&s, P0, &GAEAS_PROTECTOR);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let c = attack(&s, P0, &[protector], P1);
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &c,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &c,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: protector
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
    // Nobody able to block: no block is required.
    let tapped = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAEAS_PROTECTOR])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let protector = on_bf(&tapped, P0, &GAEAS_PROTECTOR);
    let c = attack(&tapped, P0, &[protector], P1);
    let c = advance_until(&c, |s| {
        s.turn.step == Step::EndOfCombat || s.player(P1).life < 20
    });
    assert!(c.player(P1).life <= 16 || c.turn.step == Step::EndOfCombat);
}

/// Gift of Growth: untap, +2/+2; kicked, +4/+4.
#[test]
fn gift_of_growth_untaps_and_pumps() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GIFT_OF_GROWTH])
            .mana(P0, ManaType::Green, 4)
            .build();
        let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIFT_OF_GROWTH,
            vec![Target::Object(bears)],
            pay,
        ));
        (s, bears)
    };
    let (s, b) = play(false);
    assert_eq!(pt(&s, b), (4, 4));
    assert!(!s.object(b).unwrap().tapped);
    let (s, b) = play(true);
    assert_eq!(pt(&s, b), (6, 6));
    assert!(!s.object(b).unwrap().tapped);
}

/// Grunn: enters with five counters when kicked; attacking alone doubles
/// its power and toughness, attacking with others doesn't.
#[test]
fn grunn_doubles_when_attacking_alone() {
    let hand = Scenario::new()
        .hand(P0, &[GRUNN_THE_LONELY_KING])
        .mana(P0, ManaType::Green, 9)
        .build();
    let c = resolve_top(&cast(
        &hand,
        P0,
        &GRUNN_THE_LONELY_KING,
        vec![],
        kicked_pool(),
    ));
    assert_eq!(pt(&c, on_bf(&c, P0, &GRUNN_THE_LONELY_KING)), (10, 10));
    let alone = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRUNN_THE_LONELY_KING, GRIZZLY_BEARS])
        .build();
    let grunn = on_bf(&alone, P0, &GRUNN_THE_LONELY_KING);
    let bears = on_bf(&alone, P0, &GRIZZLY_BEARS);
    let c = resolve_top(&attack(&alone, P0, &[grunn], P1));
    assert_eq!(pt(&c, grunn), (10, 10));
    let c = attack(&alone, P0, &[grunn, bears], P1);
    assert!(c.stack.is_empty());
    assert_eq!(pt(&c, grunn), (5, 5));
}

/// Kamahl's Druidic Vow: look at the top X, put lands and legendary
/// permanents with mana value X or less onto the battlefield, the rest
/// into the graveyard; needs a legendary creature or planeswalker.
#[test]
fn kamahls_druidic_vow_puts_lands_and_legends_onto_the_battlefield() {
    let setup = |legend: bool, x: u32| {
        let board: &[OracleId] = if legend {
            &[BAIRD_STEWARD_OF_ARGIVE]
        } else {
            &[GRIZZLY_BEARS]
        };
        let s = Scenario::new()
            .battlefield(P0, board)
            .hand(P0, &[KAMAHLS_DRUIDIC_VOW])
            .library(
                P0,
                &[
                    FOREST,
                    DANITHA_CAPASHEN_PARAGON,
                    HILL_GIANT,
                    KWENDE_PRIDE_OF_FEMEREF,
                    ISLAND,
                ],
            )
            .mana(P0, ManaType::Green, 2 + x)
            .build();
        (s, x)
    };
    let (no, x) = setup(false, 3);
    let _ = x;
    assert!(try_cast(&no, P0, &KAMAHLS_DRUIDIC_VOW, vec![], Payment::from_pool()).is_err());
    let (s, x) = setup(true, 4);
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &KAMAHLS_DRUIDIC_VOW,
        vec![],
        x,
        Payment::from_pool(),
    ));
    let danitha = find_in_library(&c, P0, &DANITHA_CAPASHEN_PARAGON).unwrap();
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    // Hill Giant isn't legendary: not a legal pick.
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    let kwende = find_in_library(&c, P0, &KWENDE_PRIDE_OF_FEMEREF).unwrap();
    let c = choose(&c, P0, vec![forest, danitha, kwende]);
    assert!(c.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        c.find_on_battlefield(P0, &DANITHA_CAPASHEN_PARAGON)
            .is_some()
    );
    assert!(
        c.find_on_battlefield(P0, &KWENDE_PRIDE_OF_FEMEREF)
            .is_some()
    );
    assert!(c.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(library_len(&c, P0), 1, "the Island is below the top four");
    // Mana value above X is refused.
    let (s, _) = setup(true, 3);
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &KAMAHLS_DRUIDIC_VOW,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let kwende = find_in_library(&c, P0, &KWENDE_PRIDE_OF_FEMEREF);
    assert!(
        kwende.is_some(),
        "Kwende (mana value 4) is below the top three"
    );
    let danitha = find_in_library(&c, P0, &DANITHA_CAPASHEN_PARAGON).unwrap();
    let c = choose(&c, P0, vec![danitha]);
    assert!(
        c.find_on_battlefield(P0, &DANITHA_CAPASHEN_PARAGON)
            .is_some()
    );
}

/// Krosan Druid: gains 10 life only when kicked.
#[test]
fn krosan_druid_gains_ten_life_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[KROSAN_DRUID])
            .mana(P0, ManaType::Green, 8)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&resolve_top(&cast(&s, P0, &KROSAN_DRUID, vec![], pay)))
    };
    assert_eq!(play(true).player(P0).life, 30);
    assert_eq!(play(false).player(P0).life, 20);
}

/// Llanowar Envoy: {1}{G}: add one mana of any color.
#[test]
fn llanowar_envoy_makes_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ENVOY])
        .mana(P0, ManaType::Green, 2)
        .build();
    let envoy = on_bf(&s, P0, &LLANOWAR_ENVOY);
    let c = activate_for_mana(&s, P0, envoy, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Green), 0);
}

/// Llanowar Scout: {T}: put a land card from your hand onto the
/// battlefield, even after your land drop.
#[test]
fn llanowar_scout_puts_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_SCOUT])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let scout = on_bf(&s, P0, &LLANOWAR_SCOUT);
    let i = ability_index(&s, scout, "put a land card");
    let c = resolve_top(&activate(&s, P0, scout, i, vec![], Payment::default()).unwrap());
    let bears = c.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = c.find_in_hand(P0, &FOREST).unwrap();
    let c = choose(&c, P0, vec![forest]);
    assert!(c.find_on_battlefield(P0, &FOREST).is_some());
    assert!(c.object(scout).unwrap().tapped);
}

/// Marwyn: grows when another Elf enters under your control; {T}: add {G}
/// equal to its power.
#[test]
fn marwyn_grows_with_elves_and_taps_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MARWYN_THE_NURTURER])
        .hand(P0, &[LLANOWAR_SCOUT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let marwyn = on_bf(&s, P0, &MARWYN_THE_NURTURER);
    let bears = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(plus_counters(&bears, marwyn), 0, "not an Elf");
    let c = resolve_top(&resolve_top(&cast(
        &bears,
        P0,
        &LLANOWAR_SCOUT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(plus_counters(&c, marwyn), 1);
    assert_eq!(pt(&c, marwyn), (2, 2));
    let c = activate_for_mana(&c, P0, marwyn, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// The Mending of Dominaria I and II: mill two, then may return a creature
/// card from your graveyard to your hand.
#[test]
fn the_mending_of_dominaria_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[THE_MENDING_OF_DOMINARIA])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .library(P0, &[SAVANNAH_LIONS, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_MENDING_OF_DOMINARIA,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(graveyard_len(&c, P0), 4);
    let lions = c.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let ring = c.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let yes = choose(&c, P0, vec![lions]);
    assert!(yes.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let no = choose(&c, P0, vec![]);
    assert!(no.player(P0).hand.is_empty());
}

/// The Mending of Dominaria III: all land cards from your graveyard onto
/// the battlefield, then shuffle your graveyard into your library.
#[test]
fn the_mending_of_dominaria_returns_lands_and_shuffles() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_MENDING_OF_DOMINARIA])
        .counters(P0, &THE_MENDING_OF_DOMINARIA, CounterKind::lore(), 1)
        .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .graveyard(P1, &[MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let c = resolve_top(&saga_main(&s));
    assert!(c.find_on_battlefield(P0, &FOREST).is_some());
    assert!(c.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(c.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert!(c.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        graveyard_len(&c, P0),
        1,
        "only the Saga, sacrificed afterwards"
    );
    assert_eq!(graveyard_len(&c, P1), 1);
    assert_eq!(library_len(&c, P0), 3 + 1, "the Bears were shuffled in");
}

/// Multani: gets +1/+1 for each land you control and each land card in your
/// graveyard; returns from the graveyard for {1}{G} and two lands.
#[test]
fn multani_counts_lands_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MULTANI_YAVIMAYAS_AVATAR, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .graveyard(P0, &[ISLAND, GRIZZLY_BEARS])
        .build();
    let multani = on_bf(&s, P0, &MULTANI_YAVIMAYAS_AVATAR);
    assert_eq!(pt(&s, multani), (3, 3));
    assert!(s.has_keyword(multani, Keyword::Reach) && s.has_keyword(multani, Keyword::Trample));

    let g = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .graveyard(P0, &[MULTANI_YAVIMAYAS_AVATAR])
        .mana(P0, ManaType::Green, 2)
        .build();
    let in_gy = g.find_in_graveyard(P0, &MULTANI_YAVIMAYAS_AVATAR).unwrap();
    let lands = g.find_all_on_battlefield(P0, &FOREST);
    let island = on_bf(&g, P0, &ISLAND);
    let i = ability_index(&g, in_gy, "Return this card from your graveyard");
    let pay = |a: ObjectId, b: ObjectId| Payment {
        additional: vec![AdditionalCost::Return(a), AdditionalCost::Return(b)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&activate(&g, P0, in_gy, i, vec![], pay(lands[0], island)).unwrap());
    assert!(c.find_in_hand(P0, &MULTANI_YAVIMAYAS_AVATAR).is_some());
    assert!(c.find_in_hand(P0, &FOREST).is_some());
    assert!(c.find_in_hand(P0, &ISLAND).is_some());
}

/// Pierce the Sky: 7 damage to a creature with flying only.
#[test]
fn pierce_the_sky_hits_fliers() {
    let s = Scenario::new()
        .battlefield(P1, &[AVEN_SENTRY, HILL_GIANT])
        .hand(P0, &[PIERCE_THE_SKY])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sentry = on_bf(&s, P1, &AVEN_SENTRY);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &PIERCE_THE_SKY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &PIERCE_THE_SKY,
        vec![Target::Object(sentry)],
        Payment::from_pool(),
    ));
    assert!(c.find_in_graveyard(P1, &AVEN_SENTRY).is_some());
}

/// Saproling Migration and Spore Swarm and Yavimaya Sapherd: Saprolings.
#[test]
fn saproling_makers_create_the_right_number() {
    let play = |card: OracleId, mana: u32, kicked: bool| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Green, mana)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &card, vec![], pay));
        // A creature's enters trigger is still on the stack.
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(
        count_named(&play(SAPROLING_MIGRATION, 6, false), P0, "Saproling Token"),
        2
    );
    assert_eq!(
        count_named(&play(SAPROLING_MIGRATION, 6, true), P0, "Saproling Token"),
        4
    );
    assert_eq!(
        count_named(&play(SPORE_SWARM, 4, false), P0, "Saproling Token"),
        3
    );
    let s = play(YAVIMAYA_SAPHERD, 3, false);
    assert_eq!(count_named(&s, P0, "Saproling Token"), 1);
    let sap = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    assert!(s.object(sap).unwrap().card.is_token);
    assert_eq!(pt(&s, sap), (1, 1));
}

/// Song of Freyalise I and II: creatures you control (as it resolves) gain
/// "{T}: Add one mana of any color" until your next turn.
#[test]
fn song_of_freyalise_gives_creatures_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SONG_OF_FREYALISE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SONG_OF_FREYALISE,
        vec![],
        Payment::from_pool(),
    )));
    let mana = activate_for_mana(&c, P0, bears, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(mana.object(bears).unwrap().tapped);
    // A creature that arrives later doesn't get it.
    let c = resolve_top(&cast(&c, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let late = c
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|b| *b != bears)
        .unwrap();
    assert!(activate_for_mana(&c, P0, late, 0, Payment::default(), ManaType::Blue).is_err());
    // It ends as your next turn begins.
    let later = advance_until(&c, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(activate_for_mana(&later, P0, bears, 0, Payment::default(), ManaType::Blue).is_err());
}

/// Song of Freyalise III: +1/+1 counters, vigilance, trample and
/// indestructible for the creatures you control.
#[test]
fn song_of_freyalise_chapter_three_pumps_the_team() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[SONG_OF_FREYALISE, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &SONG_OF_FREYALISE, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let c = resolve_top(&saga_main(&s));
    assert_eq!(plus_counters(&c, bears), 1);
    for k in [
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Indestructible,
    ] {
        assert!(c.has_keyword(bears, k));
    }
    assert_eq!(plus_counters(&c, giant), 0);
    assert!(!c.has_keyword(giant, Keyword::Trample));
}

/// Sporecrown Thallid: other Fungi and Saprolings you control get +1/+1.
#[test]
fn sporecrown_thallid_pumps_fungi_and_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[SPORECROWN_THALLID, YAVIMAYA_SAPHERD, GRIZZLY_BEARS])
        .battlefield(P1, &[YAVIMAYA_SAPHERD])
        .hand(P0, &[SPORE_SWARM])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert_eq!(pt(&s, on_bf(&s, P0, &SPORECROWN_THALLID)), (2, 2));
    assert_eq!(pt(&s, on_bf(&s, P0, &YAVIMAYA_SAPHERD)), (3, 3));
    assert_eq!(pt(&s, on_bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, on_bf(&s, P1, &YAVIMAYA_SAPHERD)), (2, 2));
    let c = resolve_top(&cast(&s, P0, &SPORE_SWARM, vec![], Payment::from_pool()));
    let sap = c.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    assert_eq!(pt(&c, sap), (2, 2));
}

/// Steel Leaf Champion: can't be blocked by creatures with power 2 or less.
#[test]
fn steel_leaf_champion_dodges_small_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEEL_LEAF_CHAMPION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let champ = on_bf(&s, P0, &STEEL_LEAF_CHAMPION);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let c = attack(&s, P0, &[champ], P1);
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |b: ObjectId| {
        apply(
            &c,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: champ,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!block(bears));
    assert!(block(giant));
}

/// Sylvan Awakening: your lands (as it resolves) become 2/2 Elemental
/// creatures with reach, indestructible and haste until your next turn.
#[test]
fn sylvan_awakening_animates_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[SYLVAN_AWAKENING, FOREST])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let theirs = on_bf(&s, P1, &FOREST);
    let c = resolve_top(&cast(
        &s,
        P0,
        &SYLVAN_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    for f in &forests {
        assert_eq!(pt(&c, *f), (2, 2));
        let ch = c.characteristics(*f).unwrap();
        assert!(ch.types.contains(&CardType::Creature) && ch.types.contains(&CardType::Land));
        assert!(ch.has_subtype("Elemental"));
        assert!(c.has_keyword(*f, Keyword::Reach));
        assert!(c.has_keyword(*f, Keyword::Indestructible));
        assert!(c.has_keyword(*f, Keyword::Haste));
    }
    assert!(c.power(theirs).is_none());
    let played = play_land(&c, P0, &FOREST);
    let new = played
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .find(|f| !forests.contains(f))
        .unwrap();
    assert!(played.power(new).is_none(), "a land that arrives later");
    let later = advance_until(&played, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep
    });
    assert!(later.power(forests[0]).is_none(), "back to plain lands");
}

/// Territorial Allosaurus: kicked, it fights another target creature
/// (even one of yours); unkicked it doesn't.
#[test]
fn territorial_allosaurus_fights_when_kicked() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[TERRITORIAL_ALLOSAURUS])
            .mana(P0, ManaType::Green, 7)
            .build()
    };
    let s = setup();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let c = resolve_top(&cast(
        &s,
        P0,
        &TERRITORIAL_ALLOSAURUS,
        vec![],
        kicked_pool(),
    ));
    let allo = on_bf(&c, P0, &TERRITORIAL_ALLOSAURUS);
    assert!(
        targets_refused(&c, vec![Target::Object(allo)]),
        "another creature"
    );
    let fought = resolve_top(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert!(fought.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(fought.object(allo).unwrap().damage, 3);
    let own = resolve_top(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert!(own.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let plain = resolve_top(&cast(
        &setup(),
        P0,
        &TERRITORIAL_ALLOSAURUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none());
    assert_eq!(
        pt(&plain, on_bf(&plain, P0, &TERRITORIAL_ALLOSAURUS)),
        (5, 5)
    );
}

/// Wild Onslaught: a +1/+1 counter on each creature you control, two when
/// kicked; the opponent's creatures get none.
#[test]
fn wild_onslaught_adds_counters_to_your_creatures() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[WILD_ONSLAUGHT])
            .mana(P0, ManaType::Green, 8)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&cast(&s, P0, &WILD_ONSLAUGHT, vec![], pay))
    };
    let s = play(false);
    assert_eq!(plus_counters(&s, on_bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(plus_counters(&s, on_bf(&s, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(plus_counters(&s, on_bf(&s, P1, &HILL_GIANT)), 0);
    let s = play(true);
    assert_eq!(plus_counters(&s, on_bf(&s, P0, &GRIZZLY_BEARS)), 2);
}
