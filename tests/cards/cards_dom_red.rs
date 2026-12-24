//! Dominaria (DOM): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Squee may be cast from its owner's graveyard and from exile, paying
/// its mana cost.
#[test]
fn squee_the_immortal_casts_from_graveyard_and_exile() {
    let s = Scenario::new()
        .exile(P0, &[SQUEE_THE_IMMORTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = exiled(&s, &SQUEE_THE_IMMORTAL);
    assert!(queries::can_cast(&s, card, false, None));
    assert!(queries::cast_info(&s, card, false).is_ok());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SQUEE_THE_IMMORTAL).is_some());

    let s = Scenario::new()
        .graveyard(P0, &[SQUEE_THE_IMMORTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.player(P0).graveyard[0];
    assert!(queries::can_cast(&s, card, false, None));
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SQUEE_THE_IMMORTAL).is_some());

    let broke = Scenario::new()
        .exile(P0, &[SQUEE_THE_IMMORTAL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = exiled(&broke, &SQUEE_THE_IMMORTAL);
    assert!(cast_from(&broke, P0, card, vec![], Payment::from_pool()).is_err());
}

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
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

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
        .unwrap_or(0)
}

fn test_walker() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Gideon",
        3,
    )
}

/// Pyromantic Pilgrim: a 3/1 with haste.
#[test]
fn pyromantic_pilgrim_is_a_hasty_three_one() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANTIC_PILGRIM])
        .build();
    let p = on_bf(&s, P0, &PYROMANTIC_PILGRIM);
    assert_eq!(pt(&s, p), (3, 1));
    assert!(s.has_keyword(p, Keyword::Haste));
}

/// Bloodstone Goblin: a kicked spell makes it 3/3 with menace until end of
/// turn; an unkicked spell doesn't.
#[test]
fn bloodstone_goblin_grows_when_you_cast_a_kicked_spell() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BLOODSTONE_GOBLIN])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SHIVAN_FIRE])
            .mana(P0, ManaType::Red, 5)
            .build();
        let giant = on_bf(&s, P1, &HILL_GIANT);
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        let s = cast(&s, P0, &SHIVAN_FIRE, vec![Target::Object(giant)], pay);
        // The trigger resolves before the spell.
        let s = resolve_top(&s);
        let goblin = on_bf(&s, P0, &BLOODSTONE_GOBLIN);
        (s, goblin)
    };
    let (s, g) = play(true);
    assert_eq!(pt(&s, g), (3, 3));
    assert!(s.has_keyword(g, Keyword::Menace));
    let (s, g) = play(false);
    assert_eq!(pt(&s, g), (2, 2));
    assert!(!s.has_keyword(g, Keyword::Menace));
}

/// Champion of the Flame: trample, +2/+2 for each Aura and Equipment
/// attached to it.
#[test]
fn champion_of_the_flame_grows_with_attachments() {
    let bare = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_FLAME])
        .build();
    let c = on_bf(&bare, P0, &CHAMPION_OF_THE_FLAME);
    assert_eq!(pt(&bare, c), (1, 1));
    assert!(bare.has_keyword(c, Keyword::Trample));
    let one = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_FLAME])
        .attached(P0, &FRENZIED_RAGE, P0, &CHAMPION_OF_THE_FLAME)
        .build();
    let c = on_bf(&one, P0, &CHAMPION_OF_THE_FLAME);
    // Base 1/1, Frenzied Rage +2/+1, and +2/+2 for the one attachment.
    assert_eq!(pt(&one, c), (5, 4));
    let two = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_THE_FLAME])
        .attached(P0, &FRENZIED_RAGE, P0, &CHAMPION_OF_THE_FLAME)
        .attached(P0, &LEONIN_SCIMITAR, P0, &CHAMPION_OF_THE_FLAME)
        .build();
    let c = on_bf(&two, P0, &CHAMPION_OF_THE_FLAME);
    // Plus the Scimitar's +1/+1 and another +2/+2.
    assert_eq!(pt(&two, c), (8, 7));
    assert!(two.has_keyword(c, Keyword::Menace));
}

/// Fervent Strike: +1/+0, first strike and haste until end of turn.
#[test]
fn fervent_strike_pumps_and_grants_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FERVENT_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERVENT_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Fiery Intervention: 5 damage to a creature, or destroy an artifact.
#[test]
fn fiery_intervention_has_two_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .hand(P0, &[FIERY_INTERVENTION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let ring = on_bf(&s, P1, &SOL_RING);
    let dmg = resolve_top(&cast_mode(
        &s,
        P0,
        &FIERY_INTERVENTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(dmg.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(dmg.find_on_battlefield(P1, &SOL_RING).is_some());
    let art = resolve_top(&cast_mode(
        &s,
        P0,
        &FIERY_INTERVENTION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(art.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(art.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Fight with Fire: 5 damage to a creature; kicked, 10 damage divided
/// among any number of targets (players included).
#[test]
fn fight_with_fire_divides_ten_damage_when_kicked() {
    let setup = || {
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .hand(P0, &[FIGHT_WITH_FIRE])
            .mana(P0, ManaType::Red, 9)
            .build()
    };
    let s = setup();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &FIGHT_WITH_FIRE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(
        try_cast(
            &s,
            P0,
            &FIGHT_WITH_FIRE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "unkicked it targets a creature only"
    );
    // Kicked: 3 to the Giant, 2 to the Bears, 5 to the opponent.
    let mut targets = vec![Target::Object(giant); 3];
    targets.extend(vec![Target::Object(bears); 2]);
    targets.extend(vec![Target::Player(P1); 5]);
    let kicked = resolve_top(&cast(&s, P0, &FIGHT_WITH_FIRE, targets, kicked_pool()));
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(kicked.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(kicked.player(P1).life, 15);
}

/// Firefist Adept: X damage to an opposing creature, X the Wizards you
/// control (counting itself).
#[test]
fn firefist_adept_counts_wizards() {
    let play = |wizards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, wizards)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FIREFIST_ADEPT])
            .mana(P0, ManaType::Red, 5)
            .build();
        let giant = on_bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast(&s, P0, &FIREFIST_ADEPT, vec![], Payment::from_pool()));
        let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
        (resolve_top(&s), giant)
    };
    let (s, giant) = play(&[]);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let (s, giant) = play(&[PYROMANTIC_PILGRIM, GHITU_CHRONICLER]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
    let _ = giant;
}

/// Frenzied Rage: +2/+1 and menace.
#[test]
fn frenzied_rage_pumps_and_gives_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FRENZIED_RAGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRENZIED_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (4, 3));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Ghitu Chronicler: kicked, return an instant or sorcery card from your
/// graveyard to your hand.
#[test]
fn ghitu_chronicler_returns_a_spell_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[GHITU_CHRONICLER])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &GHITU_CHRONICLER, vec![], kicked_pool()));
    assert!(targets_refused(&c, vec![Target::Object(bears)]));
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Object(bolt)]));
    assert!(c.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let plain = resolve_top(&cast(
        &s,
        P0,
        &GHITU_CHRONICLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none());
}

/// Ghitu Journeymage: 2 damage to each opponent only if you control
/// another Wizard (and no more for several).
#[test]
fn ghitu_journeymage_needs_another_wizard() {
    let play = |wizards: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, wizards)
            .hand(P0, &[GHITU_JOURNEYMAGE])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = cast(&s, P0, &GHITU_JOURNEYMAGE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        // Without another Wizard there is no trigger to resolve.
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(play(&[]).player(P1).life, 20);
    assert_eq!(play(&[PYROMANTIC_PILGRIM]).player(P1).life, 18);
    assert_eq!(
        play(&[PYROMANTIC_PILGRIM, GHITU_CHRONICLER])
            .player(P1)
            .life,
        18
    );
}

/// Goblin Barrage: 4 damage to a creature; kicked (sacrificing an artifact
/// or Goblin), also 4 damage to a player or planeswalker.
#[test]
fn goblin_barrage_has_a_kicked_second_target() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, SKIRK_PROSPECTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GOBLIN_BARRAGE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let ring = on_bf(&s, P0, &SOL_RING);
    let prospector = on_bf(&s, P0, &SKIRK_PROSPECTOR);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_BARRAGE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(plain.player(P1).life, 20);
    let kick = |sac: ObjectId| Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(sac),
        ],
        ..Payment::from_pool()
    };
    let targets = vec![Target::Object(giant), Target::Player(P1)];
    assert!(try_cast(&s, P0, &GOBLIN_BARRAGE, targets.clone(), kick(bears)).is_err());
    for sac in [ring, prospector] {
        let k = resolve_top(&cast(&s, P0, &GOBLIN_BARRAGE, targets.clone(), kick(sac)));
        assert!(k.find_in_graveyard(P1, &HILL_GIANT).is_some());
        assert_eq!(k.player(P1).life, 16);
    }
}

/// Goblin Chainwhirler: first strike; 1 damage to each opponent and each
/// creature and planeswalker they control, none to yours.
#[test]
fn goblin_chainwhirler_pings_everything_they_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .permanent(P1, test_walker())
        .hand(P0, &[GOBLIN_CHAINWHIRLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    let before = loyalty(&s, walker);
    let mine = on_bf(&s, P0, &SAVANNAH_LIONS);
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_CHAINWHIRLER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.has_keyword(on_bf(&c, P0, &GOBLIN_CHAINWHIRLER), Keyword::FirstStrike));
    assert_eq!(c.player(P1).life, 19);
    assert!(
        c.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "2/1 dies"
    );
    assert_eq!(c.object(on_bf(&c, P1, &GRIZZLY_BEARS)).unwrap().damage, 1);
    assert_eq!(loyalty(&c, walker), before - 1);
    assert_eq!(c.object(mine).unwrap().damage, 0);
    assert_eq!(c.player(P0).life, 20);
}

/// Goblin Warchief: Goblin spells you cast cost {1} less (generic only);
/// Goblins you control have haste.
#[test]
fn goblin_warchief_discounts_goblins_and_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_WARCHIEF, GRIZZLY_BEARS])
        .hand(P0, &[GOBLIN_WARCHIEF, SKIRK_PROSPECTOR, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let chief = s.find_on_battlefield(P0, &GOBLIN_WARCHIEF).unwrap();
    assert!(s.has_keyword(chief, Keyword::Haste));
    assert!(!s.has_keyword(on_bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    // {1}{R}{R} costs {R}{R}.
    let two = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_WARCHIEF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(two.find_all_on_battlefield(P0, &GOBLIN_WARCHIEF).len(), 2);
    // Hill Giant (not a Goblin) isn't cheaper.
    let one_short = Scenario::new()
        .battlefield(P0, &[GOBLIN_WARCHIEF])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(try_cast(&one_short, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    // Skirk Prospector costs {R}: reduction never goes below the colored part.
    let prospector = Scenario::new()
        .battlefield(P0, &[GOBLIN_WARCHIEF])
        .hand(P0, &[SKIRK_PROSPECTOR])
        .build();
    assert!(
        try_cast(
            &prospector,
            P0,
            &SKIRK_PROSPECTOR,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Skirk Prospector: sacrifice a Goblin (itself included) to add {R}.
#[test]
fn skirk_prospector_sacrifices_goblins_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRK_PROSPECTOR, GOBLIN_WARCHIEF, GRIZZLY_BEARS])
        .build();
    let prospector = on_bf(&s, P0, &SKIRK_PROSPECTOR);
    let chief = on_bf(&s, P0, &GOBLIN_WARCHIEF);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(activate_for_mana(&s, P0, prospector, 0, pay(bears), ManaType::Red).is_err());
    let c = activate_for_mana(&s, P0, prospector, 0, pay(chief), ManaType::Red).unwrap();
    assert!(c.find_on_battlefield(P0, &GOBLIN_WARCHIEF).is_none());
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 1);
    let own = activate_for_mana(&s, P0, prospector, 0, pay(prospector), ManaType::Red).unwrap();
    assert!(own.find_on_battlefield(P0, &SKIRK_PROSPECTOR).is_none());
    assert_eq!(own.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// The First Eruption I: 1 damage to each creature without flying.
#[test]
fn the_first_eruption_chapter_one_spares_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, AVEN_SENTRY])
        .hand(P0, &[THE_FIRST_ERUPTION])
        .mana(P0, ManaType::Red, 3)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_FIRST_ERUPTION,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(c.object(on_bf(&c, P0, &GRIZZLY_BEARS)).unwrap().damage, 1);
    assert_eq!(c.object(on_bf(&c, P1, &AVEN_SENTRY)).unwrap().damage, 0);
}

/// The First Eruption II: add {R}{R}.
#[test]
fn the_first_eruption_chapter_two_adds_red_mana() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_FIRST_ERUPTION])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&saga_main(&s));
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// The First Eruption III: sacrifice a Mountain, and only then 3 damage to
/// each creature.
#[test]
fn the_first_eruption_chapter_three_needs_a_mountain() {
    let play = |board: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[THE_FIRST_ERUPTION, GRIZZLY_BEARS])
            .battlefield(P0, board)
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &THE_FIRST_ERUPTION, CounterKind::lore(), 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        resolve_top(&saga_main(&s))
    };
    let with = play(&[MOUNTAIN]);
    assert!(with.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(with.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(with.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let without = play(&[FOREST]);
    assert!(without.find_on_battlefield(P0, &FOREST).is_some());
    assert!(without.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(without.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// The Flame of Keld I and II: discard your hand, then draw two.
#[test]
fn the_flame_of_keld_discards_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[THE_FLAME_OF_KELD, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_FLAME_OF_KELD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.player(P0).hand.is_empty());
    assert_eq!(c.player(P0).graveyard.len(), 2);
    let two = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_FLAME_OF_KELD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&saga_main(&two));
    assert_eq!(c.player(P0).hand.len(), 2);
}

/// The Flame of Keld III: red sources you control deal 2 extra damage this
/// turn; other sources don't.
#[test]
fn the_flame_of_keld_chapter_three_boosts_red_sources() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_FLAME_OF_KELD, MOUNTAIN, MOUNTAIN, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &THE_FLAME_OF_KELD, CounterKind::lore(), 1)
        .hand(P0, &[SHIVAN_FIRE, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let c = resolve_top(&saga_main(&s));
    let c = resolve_top(&cast(
        &c,
        P0,
        &SHIVAN_FIRE,
        vec![Target::Object(giant)],
        Payment::tap(&mountains[..1]),
    ));
    assert!(c.find_in_graveyard(P1, &HILL_GIANT).is_some(), "2 + 2 = 4");
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(c.player(P1).life, 15, "3 + 2 = 5");
}

/// Jaya Ballard +1: {R}{R}{R} usable only on instants and sorceries.
#[test]
fn jaya_ballard_mana_is_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD])
        .hand(P0, &[LIGHTNING_BOLT, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jaya = on_bf(&s, P0, &JAYA_BALLARD);
    let i = ability_index(&s, jaya, "Add {R}{R}{R}");
    let c = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::default()).unwrap());
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 4);
    assert_eq!(loyalty(&c, jaya), 6);
    assert!(try_cast(&c, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let bolt = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(bolt.player(P1).life, 17);
}

/// Jaya Ballard +1: discard up to three cards, then draw that many.
#[test]
fn jaya_ballard_loots_up_to_three() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD])
        .hand(
            P0,
            &[LIGHTNING_BOLT, GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT],
        )
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let jaya = on_bf(&s, P0, &JAYA_BALLARD);
    let i = ability_index(&s, jaya, "Discard up to three");
    let c = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::default()).unwrap());
    let hand = c.player(P0).hand.clone();
    let two = choose(&c, P0, hand[..2].to_vec());
    assert_eq!(two.player(P0).hand.len(), 4);
    assert_eq!(two.player(P0).graveyard.len(), 2);
    assert!(two.find_in_hand(P0, &FOREST).is_some());
    let none = choose(&c, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 4);
    assert!(none.find_in_hand(P0, &FOREST).is_none());
}

/// Jaya Ballard -8: an emblem to cast instants and sorceries from your
/// graveyard, exiling them as they resolve.
#[test]
fn jaya_ballard_emblem_casts_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_BALLARD])
        .counters(P0, &JAYA_BALLARD, CounterKind::Loyalty, 3)
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jaya = on_bf(&s, P0, &JAYA_BALLARD);
    let i = ability_index(&s, jaya, "emblem");
    let c = resolve_top(&activate(&s, P0, jaya, i, vec![], Payment::default()).unwrap());
    assert!(
        c.find_on_battlefield(P0, &JAYA_BALLARD).is_none(),
        "0 loyalty"
    );
    let bolt = c.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let c = resolve_top(
        &cast_from(&c, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(c.player(P1).life, 17);
    assert!(c.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&c, &LIGHTNING_BOLT);
}

/// Jaya's Immolating Inferno: X damage to each of up to three targets;
/// castable only with a legendary creature or planeswalker.
#[test]
fn jayas_immolating_inferno_hits_up_to_three_targets() {
    let setup = |legend: bool| {
        let board: &[OracleId] = if legend {
            &[BAIRD_STEWARD_OF_ARGIVE]
        } else {
            &[GRIZZLY_BEARS]
        };
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .hand(P0, &[JAYAS_IMMOLATING_INFERNO])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let no = setup(false);
    assert!(
        try_cast(
            &no,
            P0,
            &JAYAS_IMMOLATING_INFERNO,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = setup(true);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &JAYAS_IMMOLATING_INFERNO,
        vec![
            Target::Object(giant),
            Target::Object(lions),
            Target::Player(P1),
        ],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(c.object(giant).unwrap().damage, 2);
    assert!(c.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(c.player(P1).life, 18);
}

/// Keldon Overseer: haste; kicked, steal a creature until end of turn,
/// untapped and with haste.
#[test]
fn keldon_overseer_threatens_when_kicked() {
    let setup = || {
        Scenario::new()
            .battlefield_tapped(P1, &[HILL_GIANT])
            .hand(P0, &[KELDON_OVERSEER])
            .mana(P0, ManaType::Red, 7)
            .build()
    };
    let s = setup();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let c = resolve_top(&cast(&s, P0, &KELDON_OVERSEER, vec![], kicked_pool()));
    assert!(c.has_keyword(on_bf(&c, P0, &KELDON_OVERSEER), Keyword::Haste));
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert_eq!(c.object(giant).unwrap().controller, P0);
    assert!(!c.object(giant).unwrap().tapped);
    assert!(c.has_keyword(giant, Keyword::Haste));
    let plain = resolve_top(&cast(
        &setup(),
        P0,
        &KELDON_OVERSEER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none());
    assert_eq!(
        plain.object(giant).unwrap().controller,
        P1,
        "not stolen unkicked"
    );
}

/// Keldon Warcaller: when it attacks, put a lore counter on target Saga
/// you control (which triggers its next chapter).
#[test]
fn keldon_warcaller_advances_a_saga() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KELDON_WARCALLER, HISTORY_OF_BENALIA])
        .battlefield(P1, &[HISTORY_OF_BENALIA, FOREST])
        .build();
    let warcaller = on_bf(&s, P0, &KELDON_WARCALLER);
    let saga = on_bf(&s, P0, &HISTORY_OF_BENALIA);
    let theirs = on_bf(&s, P1, &HISTORY_OF_BENALIA);
    let c = attack(&s, P0, &[warcaller], P1);
    assert!(matches!(c.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&c, vec![Target::Object(theirs)]));
    let c = choose_targets(&c, P0, vec![Target::Object(saga)]);
    let c = resolve_top(&c);
    assert_eq!(
        c.object(saga)
            .unwrap()
            .counters
            .get(&CounterKind::lore())
            .copied(),
        Some(2)
    );
    let c = resolve_top(&c);
    assert_eq!(count_named(&c, P0, "Knight Token"), 1, "chapter II");
}

/// Orcish Vandal: tap, sacrifice an artifact: 2 damage to any target.
#[test]
fn orcish_vandal_sacrifices_artifacts_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_VANDAL, SOL_RING, GRIZZLY_BEARS])
        .build();
    let vandal = on_bf(&s, P0, &ORCISH_VANDAL);
    let ring = on_bf(&s, P0, &SOL_RING);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, vandal, "Sacrifice an artifact");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, vandal, i, vec![Target::Player(P1)], pay(bears)).is_err());
    let c = resolve_top(&activate(&s, P0, vandal, i, vec![Target::Player(P1)], pay(ring)).unwrap());
    assert_eq!(c.player(P1).life, 18);
    assert!(c.object(vandal).unwrap().tapped);
    assert!(c.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Rampaging Cyclops: -2/-0 while two or more creatures block it.
#[test]
fn rampaging_cyclops_shrinks_when_double_blocked() {
    let play = |blockers: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RAMPAGING_CYCLOPS])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .build();
        let cyclops = on_bf(&s, P0, &RAMPAGING_CYCLOPS);
        let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
        let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
        let s = attack(&s, P0, &[cyclops], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let all = [bears, lions];
        let blocks = all[..blockers]
            .iter()
            .map(|b| BlockDeclaration {
                blocker: *b,
                attacker: cyclops,
            })
            .collect();
        let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
        pt(&s, cyclops)
    };
    assert_eq!(play(1), (4, 4));
    assert_eq!(play(2), (2, 4));
}

/// Seismic Shift: destroy a land; up to two target creatures can't block.
#[test]
fn seismic_shift_destroys_a_land_and_stops_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS, AVEN_SENTRY])
        .hand(P0, &[SEISMIC_SHIFT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let forest = on_bf(&s, P1, &FOREST);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let sentry = on_bf(&s, P1, &AVEN_SENTRY);
    assert!(
        try_cast(
            &s,
            P0,
            &SEISMIC_SHIFT,
            vec![Target::Object(bears), Target::Unchosen, Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_SHIFT,
        vec![
            Target::Object(forest),
            Target::Object(bears),
            Target::Object(lions),
        ],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &FOREST).is_none());
    let c = advance_until(&c, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let c = attack(&c, P0, &[giant], P1);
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
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!block(bears));
    assert!(!block(lions));
    assert!(block(sentry));
}

/// Shivan Fire: 2 damage, or 4 when kicked.
#[test]
fn shivan_fire_deals_four_when_kicked() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHIVAN_FIRE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_FIRE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.object(giant).unwrap().damage, 2);
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_FIRE,
        vec![Target::Object(giant)],
        kicked_pool(),
    ));
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Skizzik: trample, haste; sacrificed at the beginning of an end step
/// unless it was kicked.
#[test]
fn skizzik_is_sacrificed_unless_kicked() {
    let unkicked = Scenario::new()
        .battlefield(P0, &[SKIZZIK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sk = on_bf(&unkicked, P0, &SKIZZIK);
    assert_eq!(pt(&unkicked, sk), (5, 3));
    assert!(unkicked.has_keyword(sk, Keyword::Trample) && unkicked.has_keyword(sk, Keyword::Haste));
    let c = advance_until(&unkicked, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    });
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &SKIZZIK).is_none());
    // The opponent's end step counts too.
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKIZZIK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&theirs, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert!(resolve_top(&c).find_on_battlefield(P0, &SKIZZIK).is_none());
    // Kicked: it stays.
    let hand = Scenario::new()
        .hand(P0, &[SKIZZIK])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = resolve_top(&cast(&hand, P0, &SKIZZIK, vec![], kicked_pool()));
    let c = advance_until(&c, |s| s.turn.step == Step::End);
    assert!(c.stack.is_empty());
    assert!(c.find_on_battlefield(P0, &SKIZZIK).is_some());
}

/// Two-Headed Giant: flip two coins on attack: both heads, double strike;
/// both tails, menace; otherwise nothing.
#[test]
fn two_headed_giant_flips_two_coins() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60u64 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TWO_HEADED_GIANT])
            .build();
        let giant = on_bf(&s, P0, &TWO_HEADED_GIANT);
        let s = resolve_top(&attack(&s, P0, &[giant], P1));
        let ds = s.has_keyword(giant, Keyword::DoubleStrike);
        let menace = s.has_keyword(giant, Keyword::Menace);
        assert!(!(ds && menace), "never both");
        seen.insert((ds, menace));
    }
    assert!(seen.contains(&(true, false)), "both heads: {seen:?}");
    assert!(seen.contains(&(false, true)), "both tails: {seen:?}");
    assert!(seen.contains(&(false, false)), "one of each: {seen:?}");
}

/// Valduk: at the beginning of combat on your turn, a 3/1 Elemental token
/// per Aura and Equipment attached to it (whoever controls them); the
/// tokens are exiled at the beginning of the next end step.
#[test]
fn valduk_makes_tokens_for_attached_auras_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[VALDUK_KEEPER_OF_THE_FLAME])
        .attached(P0, &LEONIN_SCIMITAR, P0, &VALDUK_KEEPER_OF_THE_FLAME)
        .attached(P1, &FRENZIED_RAGE, P0, &VALDUK_KEEPER_OF_THE_FLAME)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let c = resolve_top(&c);
    assert_eq!(count_named(&c, P0, "Elemental Token"), 2);
    let token = c.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(pt(&c, token), (3, 1));
    assert!(c.has_keyword(token, Keyword::Trample) && c.has_keyword(token, Keyword::Haste));
    let c = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = resolve_top(&c);
    assert_eq!(count_named(&c, P0, "Elemental Token"), 0);
    let bare = Scenario::new()
        .battlefield(P0, &[VALDUK_KEEPER_OF_THE_FLAME])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&bare, |s| s.turn.step == Step::BeginningOfCombat);
    let c = if c.stack.is_empty() {
        c
    } else {
        resolve_top(&c)
    };
    assert_eq!(count_named(&c, P0, "Elemental Token"), 0);
}

/// Verix Bladewing: flying; kicked, Karox Bladewing, a legendary 4/4 red
/// Dragon token with flying.
#[test]
fn verix_bladewing_makes_karox_when_kicked() {
    let play = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[VERIX_BLADEWING])
            .mana(P0, ManaType::Red, 7)
            .build();
        let pay = if kicked {
            kicked_pool()
        } else {
            Payment::from_pool()
        };
        resolve_top(&resolve_top(&cast(&s, P0, &VERIX_BLADEWING, vec![], pay)))
    };
    let s = play(true);
    let karox = s.find_on_battlefield_named(P0, "Karox Bladewing").unwrap();
    assert_eq!(pt(&s, karox), (4, 4));
    assert!(s.has_keyword(karox, Keyword::Flying));
    assert!(
        s.characteristics(karox)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert!(s.object(karox).unwrap().card.is_token);
    assert!(s.has_keyword(on_bf(&s, P0, &VERIX_BLADEWING), Keyword::Flying));
    assert!(
        play(false)
            .find_on_battlefield_named(P0, "Karox Bladewing")
            .is_none()
    );
}

/// Warcry Phoenix: attacking with three or more creatures lets you pay
/// {2}{R} to return it from the graveyard tapped and attacking.
#[test]
fn warcry_phoenix_returns_attacking() {
    let setup = |attackers: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, attackers)
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .graveyard(P0, &[WARCRY_PHOENIX])
            .build()
    };
    let three = setup(&[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT]);
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT]
        .iter()
        .map(|c| on_bf(&three, P0, c))
        .collect();
    let mountains = three.find_all_on_battlefield(P0, &MOUNTAIN);
    let c = attack(&three, P0, &ids, P1);
    let c = resolve_top(&c);
    let paid = pay(&c, P0, Some(Payment::tap(&mountains)));
    let phoenix = on_bf(&paid, P0, &WARCRY_PHOENIX);
    assert!(paid.object(phoenix).unwrap().tapped);
    assert!(paid.object(phoenix).unwrap().is_attacking());
    let declined = pay(&c, P0, None);
    assert!(declined.find_in_graveyard(P0, &WARCRY_PHOENIX).is_some());
    // Two attackers: no trigger.
    let two = setup(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, SAVANNAH_LIONS]
        .iter()
        .map(|c| on_bf(&two, P0, c))
        .collect();
    let c = attack(&two, P0, &ids, P1);
    assert!(c.stack.is_empty());
}

/// Warlord's Fury: creatures you control (as it resolves) gain first
/// strike; draw a card, even with no creatures.
#[test]
fn warlords_fury_grants_first_strike_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WARLORDS_FURY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = resolve_top(&cast(&s, P0, &WARLORDS_FURY, vec![], Payment::from_pool()));
    assert!(c.has_keyword(on_bf(&c, P0, &GRIZZLY_BEARS), Keyword::FirstStrike));
    assert!(!c.has_keyword(on_bf(&c, P1, &HILL_GIANT), Keyword::FirstStrike));
    assert!(c.find_in_hand(P0, &FOREST).is_some());
    let empty = Scenario::new()
        .hand(P0, &[WARLORDS_FURY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = resolve_top(&cast(
        &empty,
        P0,
        &WARLORDS_FURY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(c.find_in_hand(P0, &FOREST).is_some());
}

/// Wizard's Lightning: 3 damage to any target; costs {2} less with a Wizard.
#[test]
fn wizards_lightning_costs_less_with_a_wizard() {
    let play = |wizard: bool, red: u32| {
        let board: &[OracleId] = if wizard { &[PYROMANTIC_PILGRIM] } else { &[] };
        let s = Scenario::new()
            .battlefield(P0, board)
            .hand(P0, &[WIZARDS_LIGHTNING])
            .mana(P0, ManaType::Red, red)
            .build();
        try_cast(
            &s,
            P0,
            &WIZARDS_LIGHTNING,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .map(|s| resolve_top(&s))
    };
    assert!(play(false, 1).is_err());
    assert_eq!(play(false, 3).unwrap().player(P1).life, 17);
    assert_eq!(play(true, 1).unwrap().player(P1).life, 17);
}

/// Chandra, Bold Pyromancer +1: add {R}{R} and 2 damage to a player.
#[test]
fn chandra_bold_pyromancer_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_BOLD_PYROMANCER])
        .build();
    let chandra = on_bf(&s, P0, &CHANDRA_BOLD_PYROMANCER);
    let i = ability_index(&s, chandra, "2 damage to target player");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 18);
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(loyalty(&c, chandra), 6);
}

/// Chandra -3: 3 damage to a creature or planeswalker (not a player).
#[test]
fn chandra_bold_pyromancer_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_BOLD_PYROMANCER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let chandra = on_bf(&s, P0, &CHANDRA_BOLD_PYROMANCER);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, chandra, "3 damage to target creature");
    assert!(
        activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(c.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(loyalty(&c, chandra), 2);
}

/// Chandra -7: 10 damage to target player and each creature and
/// planeswalker they control (not yours).
#[test]
fn chandra_bold_pyromancer_ultimate() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_BOLD_PYROMANCER, GRIZZLY_BEARS])
        .counters(P0, &CHANDRA_BOLD_PYROMANCER, CounterKind::Loyalty, 2)
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, test_walker())
        .build();
    let chandra = on_bf(&s, P0, &CHANDRA_BOLD_PYROMANCER);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    let i = ability_index(&s, chandra, "10 damage");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 10);
    assert!(c.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let _ = walker;
    assert!(
        c.find_on_battlefield_named(P1, "Test Walker").is_none(),
        "10 damage kills it"
    );
    assert_eq!(c.object(bears).unwrap().damage, 0);
}

/// Chandra's Outburst: 4 damage to a player or planeswalker, then search
/// for Chandra, Bold Pyromancer.
#[test]
fn chandras_outburst_burns_and_finds_chandra() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRAS_OUTBURST])
        .library(P0, &[CHANDRA_BOLD_PYROMANCER, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_OUTBURST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 16);
    assert!(c.pending.is_some(), "asks where to search");
    let c = option(&c, P0, 0);
    let chandra = find_in_library(&c, P0, &CHANDRA_BOLD_PYROMANCER).unwrap();
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = choose(&c, P0, vec![chandra]);
    assert!(
        c.find_in_hand_named(P0, "Chandra, Bold Pyromancer")
            .is_some()
    );
}

/// Karplusan Hound: when it attacks, with a Chandra planeswalker, 2 damage
/// to any target.
#[test]
fn karplusan_hound_needs_a_chandra() {
    let setup = |chandra: bool| {
        let board: &[OracleId] = if chandra {
            &[CHANDRA_BOLD_PYROMANCER]
        } else {
            &[]
        };
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KARPLUSAN_HOUND])
            .battlefield(P0, board)
            .build()
    };
    let s = setup(true);
    let hound = on_bf(&s, P0, &KARPLUSAN_HOUND);
    let c = attack(&s, P0, &[hound], P1);
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 18);
    let s = setup(false);
    let hound = on_bf(&s, P0, &KARPLUSAN_HOUND);
    let c = attack(&s, P0, &[hound], P1);
    assert!(c.pending.is_none() && c.stack.is_empty(), "no trigger");
}

fn aimed(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.counters
                .get(&CounterKind::Named("aim".into()))
                .copied()
                .unwrap_or(0)
                > 0
        })
        .map(|o| o.id)
        .collect()
}

/// Haphazard Bombardment: four nonenchantment permanents you don't control
/// get aim counters as it enters (chosen, not targeted: hexproof is fine).
#[test]
fn haphazard_bombardment_marks_four_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(
            P1,
            &[
                HILL_GIANT,
                SAVANNAH_LIONS,
                COLD_WATER_SNAPPER,
                SOL_RING,
                FOREST,
                SEAL_AWAY,
            ],
        )
        .hand(P0, &[HAPHAZARD_BOMBARDMENT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let c = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HAPHAZARD_BOMBARDMENT,
        vec![],
        Payment::from_pool(),
    )));
    let seal = on_bf(&c, P1, &SEAL_AWAY);
    let bears = on_bf(&c, P0, &GRIZZLY_BEARS);
    let snapper = on_bf(&c, P1, &COLD_WATER_SNAPPER);
    let giant = on_bf(&c, P1, &HILL_GIANT);
    let lions = on_bf(&c, P1, &SAVANNAH_LIONS);
    let ring = on_bf(&c, P1, &SOL_RING);
    for bad in [seal, bears] {
        assert!(
            apply(
                &c,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an enchantment or a permanent you control"
        );
    }
    let c = choose(&c, P0, vec![snapper, giant, lions, ring]);
    let marked = aimed(&c);
    assert_eq!(marked.len(), 4);
    assert!(
        marked.contains(&snapper),
        "a hexproof creature can be chosen"
    );
    assert!(!marked.contains(&seal));
}

/// Haphazard Bombardment: at your end step, with two or more aimed
/// permanents, one is destroyed at random, from among those without
/// indestructible; with fewer than two, nothing happens.
#[test]
fn haphazard_bombardment_destroys_a_random_aimed_permanent() {
    let mut s = Scenario::new()
        .battlefield(P0, &[HAPHAZARD_BOMBARDMENT])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, NUTRIENT_BLOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    for c in [HILL_GIANT, SAVANNAH_LIONS, NUTRIENT_BLOCK] {
        s = s.counters(P1, &c, CounterKind::Named("aim".into()), 1);
    }
    let s = s.build();
    let c = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = resolve_top(&c);
    let dead = [HILL_GIANT, SAVANNAH_LIONS]
        .iter()
        .filter(|card| c.find_on_battlefield(P1, card).is_none())
        .count();
    assert_eq!(dead, 1, "one of the two destructible aimed permanents");
    assert!(
        c.find_on_battlefield(P1, &NUTRIENT_BLOCK).is_some(),
        "indestructible"
    );

    // Only one aimed permanent: no trigger.
    let one = Scenario::new()
        .battlefield(P0, &[HAPHAZARD_BOMBARDMENT])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::Named("aim".into()), 1)
        .build();
    let c = advance_until(&one, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(c.stack.is_empty());
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Seismic Shift: "target land" and "up to two target creatures" are
/// separate words (rule 115.3), so a land creature can be both; the two
/// creature targets still need two different creatures.
#[test]
fn seismic_shift_lets_a_land_creature_be_both_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[SYLVAN_AWAKENING, SEISMIC_SHIFT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SYLVAN_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    let forests = c.find_all_on_battlefield(P0, &FOREST);
    let ok = try_cast(
        &c,
        P0,
        &SEISMIC_SHIFT,
        vec![
            Target::Object(forests[0]),
            Target::Object(forests[0]),
            Target::Unchosen,
        ],
        Payment::from_pool(),
    );
    assert!(ok.is_ok(), "the land is also the first creature target");
    assert!(
        try_cast(
            &c,
            P0,
            &SEISMIC_SHIFT,
            vec![
                Target::Object(forests[0]),
                Target::Object(forests[1]),
                Target::Object(forests[1]),
            ],
            Payment::from_pool(),
        )
        .is_err(),
        "the two creature targets are different creatures"
    );
}

/// Goblin Barrage: the creature target and the player-or-planeswalker
/// target are separate words, so a creature planeswalker can be both.
#[test]
fn goblin_barrage_can_target_a_creature_planeswalker_twice() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-creature-walker"),
        "Test Creature Walker",
        "{0}",
        "Gideon",
        6,
    )
    .also_type(CardType::Creature)
    .with_pt(2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[SKIRK_PROSPECTOR])
        .permanent(P1, walker)
        .hand(P0, &[GOBLIN_BARRAGE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let w = s
        .find_on_battlefield_named(P1, "Test Creature Walker")
        .unwrap();
    let prospector = on_bf(&s, P0, &SKIRK_PROSPECTOR);
    let kicked = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(prospector),
        ],
        ..Payment::from_pool()
    };
    let c = cast(
        &s,
        P0,
        &GOBLIN_BARRAGE,
        vec![Target::Object(w), Target::Object(w)],
        kicked,
    );
    let c = resolve_top(&c);
    assert!(
        c.find_on_battlefield_named(P1, "Test Creature Walker")
            .is_none()
    );
}

/// Valduk (ruling; rule 608.2h): killed with its trigger on the stack, it
/// (Doom Bladed) still counts the Aura and Equipment last attached to it (the Aura gone
/// to the graveyard, the Equipment staying): two tokens.
#[test]
fn valduk_counts_what_was_last_attached_after_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[VALDUK_KEEPER_OF_THE_FLAME])
        .attached(P0, &LEONIN_SCIMITAR, P0, &VALDUK_KEEPER_OF_THE_FLAME)
        .attached(P1, &FRENZIED_RAGE, P0, &VALDUK_KEEPER_OF_THE_FLAME)
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[DOOM_BLADE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let valduk = s
        .find_on_battlefield(P0, &VALDUK_KEEPER_OF_THE_FLAME)
        .unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let c = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let c = act(&c, GameAction::pass(P0));
    let c = resolve_top(&cast(
        &c,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(valduk)],
        Payment::tap(&swamps),
    ));
    assert!(
        c.find_in_graveyard(P0, &VALDUK_KEEPER_OF_THE_FLAME)
            .is_some()
    );
    assert!(c.find_in_graveyard(P1, &FRENZIED_RAGE).is_some());
    let c = resolve_top(&c);
    assert_eq!(count_named(&c, P0, "Elemental Token"), 2);
}
