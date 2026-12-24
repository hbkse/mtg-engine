//! Invasion (INV): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn cards_06_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn cards_06_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cards_06_has(s: &GameState, id: ObjectId, keyword: Keyword) -> bool {
    s.has_keyword(id, keyword)
}

fn cards_06_kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn cards_06_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn cards_06_saprolings(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Saproling Token")
        .count()
}

/// Casts a creature from P0's hand with `pool` green mana and resolves it.
fn cards_06_creature(card: &OracleId, pool: u32, kick: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Green, pool)
        .build();
    let payment = if kick {
        cards_06_kicked()
    } else {
        Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, card, vec![], payment));
    let id = cards_06_bf(&s, P0, card);
    (s, id)
}

#[test]
fn bind_counters_an_activated_ability_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[VIASHINO_GRAPPLER])
        .hand(P0, &[BIND])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 1)
        .unknown_library(P0, 1)
        .build();
    let grappler = cards_06_bf(&s, P1, &VIASHINO_GRAPPLER);
    let index = ability_index(&s, grappler, "trample");
    let s = activate(&s, P1, grappler, index, vec![], Payment::from_pool()).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BIND,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(!cards_06_has(&s, grappler, Keyword::Trample), "countered");
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn bind_cant_target_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BIND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &BIND,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn blurred_mongoose_cant_be_countered_and_has_shroud() {
    let s = Scenario::new()
        .hand(P0, &[BLURRED_MONGOOSE])
        .hand(P1, &[COUNTERSPELL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &BLURRED_MONGOOSE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    // It can be targeted on the stack: shroud works only on the battlefield.
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let mongoose = cards_06_bf(&s, P0, &BLURRED_MONGOOSE);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(mongoose)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn canopy_surge_hits_flyers_and_players() {
    for (kick, damage) in [(false, 1), (true, 4)] {
        let s = Scenario::new()
            .hand(P0, &[CANOPY_SURGE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Green, 4)
            .build();
        let payment = if kick {
            cards_06_kicked()
        } else {
            Payment::from_pool()
        };
        let s = resolve_stack(&cast(&s, P0, &CANOPY_SURGE, vec![], payment));
        assert_eq!(s.player(P0).life, 20 - damage);
        assert_eq!(s.player(P1).life, 20 - damage);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL);
        match angel {
            Some(angel) => {
                assert!(!kick);
                assert_eq!(s.object(angel).unwrap().damage, 1);
            }
            None => assert!(kick, "4 damage kills the Angel"),
        }
        let bears = cards_06_bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(s.object(bears).unwrap().damage, 0, "no flying");
    }
}

#[test]
fn explosive_growth_gives_two_or_five() {
    for (kick, pt) in [(false, (4, 4)), (true, (7, 7))] {
        let s = Scenario::new()
            .hand(P0, &[EXPLOSIVE_GROWTH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 6)
            .unknown_library(P0, 2)
            .unknown_library(P1, 2)
            .build();
        let bears = cards_06_bf(&s, P0, &GRIZZLY_BEARS);
        let payment = if kick {
            cards_06_kicked()
        } else {
            Payment::from_pool()
        };
        let s = resolve_stack(&cast(
            &s,
            P0,
            &EXPLOSIVE_GROWTH,
            vec![Target::Object(bears)],
            payment,
        ));
        assert_eq!(cards_06_pt(&s, bears), pt);
        let s = advance_until(&s, |s| s.turn.number == 2);
        assert_eq!(cards_06_pt(&s, bears), (2, 2));
    }
}

#[test]
fn jade_leech_taxes_only_its_controllers_green_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_LEECH])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[JADE_LEECH])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JADE_LEECH])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
}

#[test]
fn kavu_chameleon_becomes_the_chosen_color_and_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[KAVU_CHAMELEON])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &KAVU_CHAMELEON, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    cards_06_bf(&s, P0, &KAVU_CHAMELEON);

    let s = Scenario::new()
        .battlefield(P0, &[KAVU_CHAMELEON])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let id = cards_06_bf(&s, P0, &KAVU_CHAMELEON);
    let index = ability_index(&s, id, "color of your choice");
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    // Blue is index 1 in WUBRG; it replaces green.
    let s = option(&s, P0, 1);
    let colors = |s: &GameState| s.characteristics(id).unwrap().colors.clone();
    assert_eq!(colors(&s).len(), 1);
    assert!(colors(&s).contains(&mtg_engine::mana::Color::Blue));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(colors(&s).contains(&mtg_engine::mana::Color::Green));
}

#[test]
fn kavu_lair_draws_for_the_entering_creatures_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAVU_LAIR])
        .hand(P1, &[JADE_LEECH, GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 6)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = resolve_stack(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).hand.len(), 1, "2 power doesn't trigger it");
    let s = resolve_stack(&cast(&s, P1, &JADE_LEECH, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P1).library.len(), 1);
}

#[test]
fn kavu_titan_kicked_enters_with_counters_and_trample() {
    let (s, id) = cards_06_creature(&KAVU_TITAN, 2, false);
    assert_eq!(cards_06_pt(&s, id), (2, 2));
    assert!(!cards_06_has(&s, id, Keyword::Trample));
    let (s, id) = cards_06_creature(&KAVU_TITAN, 5, true);
    assert_eq!(cards_06_counters(&s, id), 3);
    assert_eq!(cards_06_pt(&s, id), (5, 5));
    assert!(cards_06_has(&s, id, Keyword::Trample));
}

#[test]
fn llanowar_cavalry_gains_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_CAVALRY])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let id = cards_06_bf(&s, P0, &LLANOWAR_CAVALRY);
    let index = ability_index(&s, id, "vigilance");
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    assert!(cards_06_has(&s, id, Keyword::Vigilance));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!cards_06_has(&s, id, Keyword::Vigilance));
}

#[test]
fn llanowar_elite_kicked_enters_with_five_counters() {
    let (s, id) = cards_06_creature(&LLANOWAR_ELITE, 1, false);
    assert_eq!(cards_06_pt(&s, id), (1, 1));
    assert!(cards_06_has(&s, id, Keyword::Trample));
    let (s, id) = cards_06_creature(&LLANOWAR_ELITE, 9, true);
    assert_eq!(cards_06_counters(&s, id), 5);
    assert_eq!(cards_06_pt(&s, id), (6, 6));
}

#[test]
fn llanowar_vanguard_taps_for_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_VANGUARD])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let id = cards_06_bf(&s, P0, &LLANOWAR_VANGUARD);
    let index = ability_index(&s, id, "+0/+4");
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::default()).unwrap());
    assert_eq!(cards_06_pt(&s, id), (1, 5));
    assert!(s.object(id).unwrap().tapped);
    assert!(activate(&s, P0, id, index, vec![], Payment::default()).is_err());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(cards_06_pt(&s, id), (1, 1));
}

#[test]
fn nomadic_elf_makes_mana_of_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[NOMADIC_ELF])
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = cards_06_bf(&s, P0, &NOMADIC_ELF);
    let s = activate_for_mana(&s, P0, id, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
    assert!(!s.object(id).unwrap().tapped);
}

#[test]
fn pincer_spider_kicked_enters_with_a_counter() {
    let (s, id) = cards_06_creature(&PINCER_SPIDER, 3, false);
    assert_eq!(cards_06_pt(&s, id), (2, 3));
    assert!(cards_06_has(&s, id, Keyword::Reach));
    let (s, id) = cards_06_creature(&PINCER_SPIDER, 6, true);
    assert_eq!(cards_06_counters(&s, id), 1);
    assert_eq!(cards_06_pt(&s, id), (3, 4));
}

#[test]
fn quirion_sentinel_adds_mana_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[QUIRION_SENTINEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUIRION_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    // The trigger isn't a mana ability: it uses the stack.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Blue is index 1 in WUBRG.
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn quirion_trailblazer_may_fetch_a_tapped_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[QUIRION_TRAILBLAZER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &QUIRION_TRAILBLAZER,
        vec![],
        Payment::from_pool(),
    ));
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());

    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forest]);
    let forest = cards_06_bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn rooting_kavu_may_exile_itself_to_shuffle_creatures_back() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTING_KAVU])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kavu = cards_06_bf(&s, P0, &ROOTING_KAVU);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(kavu)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.pending.is_some(), "you may exile it");

    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 0);
    assert!(declined.find_in_graveyard(P0, &ROOTING_KAVU).is_some());

    let s = option(&s, P0, 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(s.player(P0).library.len(), 1, "only the creature card");
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2, "the two Bolts stay");
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

#[test]
fn saproling_infestation_sees_either_players_kicked_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPROLING_INFESTATION])
        .hand(P0, &[KAVU_TITAN, PINCER_SPIDER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_stack(&cast(&s, P0, &PINCER_SPIDER, vec![], Payment::from_pool()));
    assert_eq!(cards_06_saprolings(&s, P0), 0);
    let s = resolve_stack(&cast(&s, P0, &KAVU_TITAN, vec![], cards_06_kicked()));
    assert_eq!(cards_06_saprolings(&s, P0), 1);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAPROLING_INFESTATION])
        .hand(P1, &[PINCER_SPIDER])
        .mana(P1, ManaType::Green, 6)
        .build();
    let s = resolve_stack(&cast(&s, P1, &PINCER_SPIDER, vec![], cards_06_kicked()));
    assert_eq!(cards_06_saprolings(&s, P0), 1, "you create it");
    assert_eq!(cards_06_saprolings(&s, P1), 0);
}

#[test]
fn saproling_symbiosis_counts_creatures_and_can_be_flashed_for_two_more() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SAPROLING_SYMBIOSIS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &SAPROLING_SYMBIOSIS, vec![], Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    let flash = pay.clone();
    let s = resolve_stack(&cast(&s, P0, &SAPROLING_SYMBIOSIS, vec![], pay));
    assert_eq!(cards_06_saprolings(&s, P0), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);

    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAPROLING_SYMBIOSIS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &SAPROLING_SYMBIOSIS, vec![], flash).is_err());
}

#[test]
fn scouting_trek_puts_any_number_of_basic_lands_on_top() {
    let s = Scenario::new()
        .hand(P0, &[SCOUTING_TREK])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND, SERRA_ANGEL],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SCOUTING_TREK, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 5);
    let s = choose(&s, P0, vec![forest, island]);
    let top: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .take(2)
        .map(|id| s.object(*id).unwrap().card.name.to_string())
        .collect();
    assert_eq!(top, ["Forest", "Island"], "the first chosen on top");
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn serpentine_kavu_gains_haste() {
    let s = Scenario::new()
        .hand(P0, &[SERPENTINE_KAVU])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mountain = cards_06_bf(&s, P0, &MOUNTAIN);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SERPENTINE_KAVU,
        vec![],
        Payment::from_pool(),
    ));
    let id = cards_06_bf(&s, P0, &SERPENTINE_KAVU);
    assert!(!cards_06_has(&s, id, Keyword::Haste));
    let index = ability_index(&s, id, "haste");
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::tap(&[mountain])).unwrap());
    assert!(cards_06_has(&s, id, Keyword::Haste));
}

#[test]
fn tangle_prevents_combat_damage_and_holds_the_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[TANGLE])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bears = cards_06_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_06_bf(&s, P0, &HILL_GIANT);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &TANGLE, vec![], Payment::tap(&forests)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.object(bears).unwrap().tapped);
    // Through P0's next untap step the attacker stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(bears).unwrap().tapped);
}

fn cards_06_elemental(library: &[OracleId], kick: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[THICKET_ELEMENTAL])
        .library(P0, library)
        .mana(P0, ManaType::Green, 7)
        .build();
    let payment = if kick {
        cards_06_kicked()
    } else {
        Payment::from_pool()
    };
    resolve_stack(&cast(&s, P0, &THICKET_ELEMENTAL, vec![], payment))
}

#[test]
fn thicket_elemental_kicked_may_reveal_until_a_creature() {
    let s = cards_06_elemental(&[FOREST, GRIZZLY_BEARS, ISLAND], false);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);

    let s = cards_06_elemental(&[FOREST, GRIZZLY_BEARS, ISLAND], true);
    assert!(s.pending.is_some(), "you may reveal");
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = option(&s, P0, 1);
    cards_06_bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).library.len(), 2);

    let s = cards_06_elemental(&[FOREST, ISLAND], true);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

fn cards_07_g_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_07_g_run(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool()).map(|s| resolve_stack(&s))
}

#[test]
fn cards_07_thornscape_apprentice_grants_first_strike_or_taps() {
    let base = Scenario::new()
        .battlefield(P0, &[THORNSCAPE_APPRENTICE])
        .battlefield(P1, &[GRIZZLY_BEARS]);
    let s = base.clone().mana(P0, ManaType::Red, 1).build();
    let me = cards_07_g_on(&s, P0, &THORNSCAPE_APPRENTICE);
    let bears = cards_07_g_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_07_g_run(&s, me, "first strike", vec![Target::Object(bears)]).unwrap();
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.object(me).unwrap().tapped);

    let s = base.mana(P0, ManaType::White, 1).build();
    let s = cards_07_g_run(&s, me, "Tap target", vec![Target::Object(bears)]).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn cards_07_thornscape_master_damages_or_protects() {
    let base = Scenario::new()
        .battlefield(P0, &[THORNSCAPE_MASTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH]);
    let s = base.clone().mana(P0, ManaType::Red, 2).build();
    let me = cards_07_g_on(&s, P0, &THORNSCAPE_MASTER);
    let bears = cards_07_g_on(&s, P1, &GRIZZLY_BEARS);
    let after = cards_07_g_run(&s, me, "2 damage", vec![Target::Object(bears)]).unwrap();
    assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = base
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cards_07_g_run(&s, me, "protection", vec![Target::Object(me)]).unwrap();
    let s = option(&s, P0, 4); // Green.
    // Protection from green: Giant Growth can't target it.
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn cards_07_treefolk_healer_prevents_the_next_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TREEFOLK_HEALER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = cards_07_g_on(&s, P0, &TREEFOLK_HEALER);
    let s = cards_07_g_run(&s, me, "Prevent", vec![Target::Player(P1)]).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn cards_07_verduran_emissary_destroys_an_artifact_only_when_kicked() {
    let base = Scenario::new()
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[VERDURAN_EMISSARY]);
    let base = pool_for(base, P0, "{2}{G}{1}{R}");
    let s = base.clone().build();
    let stone = cards_07_g_on(&s, P1, &MIND_STONE);
    let kick = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &VERDURAN_EMISSARY, vec![], kick));
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(stone)]));
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());

    let s = base.build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VERDURAN_EMISSARY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
}

#[test]
fn cards_07_wallop_needs_a_blue_or_black_flyer() {
    let s = Scenario::new()
        .battlefield(
            P1,
            &[
                PHANTOM_MONSTER,
                VAMPIRE_NIGHTHAWK,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
            ],
        )
        .hand(P0, &[WALLOP])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    for legal in [PHANTOM_MONSTER, VAMPIRE_NIGHTHAWK] {
        let t = cards_07_g_on(&s, P1, &legal);
        let after = resolve_stack(&cast(
            &s,
            P0,
            &WALLOP,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(after.find_on_battlefield(P1, &legal).is_none());
    }
    for illegal in [SERRA_ANGEL, GRIZZLY_BEARS] {
        let t = cards_07_g_on(&s, P1, &illegal);
        assert!(
            try_cast(
                &s,
                P0,
                &WALLOP,
                vec![Target::Object(t)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

#[test]
fn cards_07_wandering_stream_gains_two_per_basic_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, PLAINS, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[WANDERING_STREAM]);
    let s = pool_for(s, P0, "{2}{G}").build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &WANDERING_STREAM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn cards_07_whip_silk_gives_reach_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WHIP_SILK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = cards_07_g_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &WHIP_SILK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let silk = cards_07_g_on(&s, P0, &WHIP_SILK);
    let s = cards_07_g_run(&s, silk, "Return this Aura", vec![]).unwrap();
    assert!(s.find_in_hand(P0, &WHIP_SILK).is_some());
    assert!(!s.has_keyword(bears, Keyword::Reach));
}

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn sulam_djinn_shrinks_while_its_color_is_most_common_or_tied() {
    let size = |own: usize, other: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[SULAM_DJINN, FOREST])
            .battlefield(P1, &vec![GRIZZLY_BEARS; own])
            .battlefield(P1, &vec![HILL_GIANT; other])
            .build();
        let djinn = colours_on(&s, P0, &SULAM_DJINN);
        (s.power(djinn).unwrap(), s.toughness(djinn).unwrap())
    };
    assert_eq!(size(0, 0), (4, 4), "itself counts");
    assert_eq!(size(0, 1), (4, 4), "tied");
    assert_eq!(size(0, 2), (6, 6));
    assert_eq!(size(1, 2), (4, 4));
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

/// Pulse of Llanowar: a basic land you control makes as much mana as it
/// would, of a color chosen each time it's tapped; nonbasic lands and an
/// opponent's don't.
#[test]
fn costs_pulse_of_llanowar_changes_basic_lands_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[PULSE_OF_LLANOWAR, FOREST, FOREST, STEAM_VENTS])
        .battlefield(P1, &[FOREST])
        .build();
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.name == "Forest" && o.controller == P0
        })
        .collect();
    assert_eq!(s.mana_choices(forests[0], 0).len(), 5);
    let s = activate_for_mana(&s, P0, forests[0], 0, Payment::default(), ManaType::Blue).unwrap();
    let s = activate_for_mana(&s, P0, forests[1], 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let vents = s.find_on_battlefield(P0, &STEAM_VENTS).unwrap();
    assert_eq!(s.mana_choices(vents, 0).len(), 2);
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(s.mana_choices(theirs, 0).is_empty());
}

/// Vigorous Charge: trample; kicked, its combat damage (to the blocker and
/// the player together) is life gained, once.
#[test]
fn costs_vigorous_charge_gains_life_if_kicked() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[COLOSSAL_DREADMAW, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[VIGOROUS_CHARGE])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let other = s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).unwrap();
        let s = attack(&s, P0, &[mine, other], P1);
        let s = cast(
            &s,
            P0,
            &VIGOROUS_CHARGE,
            vec![Target::Object(mine)],
            costs_kick(kickers),
        );
        let s = resolve_top(&s);
        assert!(s.has_keyword(mine, Keyword::Trample));
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        s.player(P0).life
    };
    assert_eq!(run(&[]), 20);
    // The 2/2's damage only, not Colossal Dreadmaw's.
    assert_eq!(run(&[0]), 22);
}

/// Rules 707.2 / 702.33: a copy of a kicked Kavu Titan has neither the
/// counters nor the trample it entered with, and isn't kicked itself.
#[test]
fn a_copy_of_a_kicked_kavu_titan_is_plain() {
    let s = Scenario::new()
        .hand(P0, &[KAVU_TITAN, CLONE])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &KAVU_TITAN, vec![], cards_06_kicked()));
    let titan = cards_06_bf(&s, P0, &KAVU_TITAN);
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![titan]);
    let copy = s
        .permanents()
        .find(|o| o.id != titan && s.characteristics(o.id).unwrap().name == "Kavu Titan")
        .unwrap()
        .id;
    assert_eq!(cards_06_pt(&s, copy), (2, 2));
    assert!(!cards_06_has(&s, copy, Keyword::Trample));
    assert_eq!(cards_06_pt(&s, titan), (5, 5));
}

/// Rule 608.2h: the creature died before Kavu Lair's ability resolved: the
/// player who controlled it still draws.
#[test]
fn kavu_lair_draws_for_a_creature_that_died_in_response() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAVU_LAIR])
        .hand(P1, &[JADE_LEECH, MURDER])
        .mana(P1, ManaType::Green, 4)
        .mana(P1, ManaType::Black, 3)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &JADE_LEECH, vec![], Payment::from_pool()));
    let leech = cards_06_bf(&s, P1, &JADE_LEECH);
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(leech)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &JADE_LEECH).is_none());
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Rule 701.24d: with no other creature card in the graveyard, the library
/// is shuffled all the same.
#[test]
fn rooting_kavu_shuffles_with_no_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTING_KAVU])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kavu = cards_06_bf(&s, P0, &ROOTING_KAVU);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(kavu)],
        Payment::from_pool(),
    );
    let s = option(&resolve_stack(&s), P0, 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { .. }))
    );
}

/// Rule 702.33d: a spell kicked with both of its kickers is kicked once.
#[test]
fn saproling_infestation_sees_two_kickers_as_one_kick() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPROLING_INFESTATION])
        .hand(P0, &[ANAVOLVER])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &ANAVOLVER, vec![], costs_kick(&[0, 1])));
    assert_eq!(cards_06_saprolings(&s, P0), 1);
}
