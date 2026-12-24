//! Behaviour tests for the multicolored Invasion (INV) cards, against their
//! oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn cards_07_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_07_gone(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_none()
}

fn cards_07_run(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool()).map(|s| resolve_stack(&s))
}

fn cards_07_cast(s: &GameState, card: &OracleId, targets: Vec<ObjectId>) -> GameState {
    resolve_stack(&cast(
        s,
        P0,
        card,
        targets.into_iter().map(Target::Object).collect(),
        Payment::from_pool(),
    ))
}

fn cards_07_saprolings(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.card.name == "Saproling Token" && o.controller == P0)
        .count()
}

#[test]
fn cards_07_angelic_shield_boosts_and_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_SHIELD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let shield = cards_07_on(&s, P0, &ANGELIC_SHIELD);
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_07_on(&s, P1, &HILL_GIANT);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(3)));
    assert_eq!(s.toughness(giant), Some(3));
    let s = cards_07_run(&s, shield, "Return target", vec![Target::Object(giant)]).unwrap();
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(cards_07_gone(&s, P0, &ANGELIC_SHIELD));
    assert_eq!(s.toughness(bears), Some(2));
}

#[test]
fn cards_07_armadillo_cloak_pumps_and_gains_life_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARMADILLO_CLOAK]);
    let s = pool_for(s, P0, "{1}{G}{W}").build();
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    let s = cards_07_cast(&s, &ARMADILLO_CLOAK, vec![bears]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_stack(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn cards_07_armadillo_cloak_on_an_opposing_creature_gains_its_owner_of_the_aura_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARMADILLO_CLOAK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cloak = cards_07_on(&s, P0, &ARMADILLO_CLOAK);
    let bears = cards_07_on(&s, P1, &GRIZZLY_BEARS);
    let mut s = s;
    s.object_mut(cloak).unwrap().attached_to = Some(bears);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20 - 4 + 4);
}

#[test]
fn cards_07_armored_guardian_grants_protection_and_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_GUARDIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = cards_07_on(&s, P0, &ARMORED_GUARDIAN);
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_07_on(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, me, "protection");
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cards_07_run(&s, me, "protection", vec![Target::Object(bears)]).unwrap();
    let s = option(&s, P0, 3); // Red.
    // Protection from red: Lightning Bolt can't target it.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cards_07_run(&s, me, "shroud", vec![]).unwrap();
    assert!(s.has_keyword(me, Keyword::Shroud));
}

#[test]
fn cards_07_artifact_mutation_makes_saprolings_for_the_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .hand(P0, &[ARTIFACT_MUTATION]);
    let s = pool_for(s, P0, "{R}{G}").build();
    let bears = cards_07_on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &ARTIFACT_MUTATION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let stone = cards_07_on(&s, P1, &MIND_STONE);
    let s = cards_07_cast(&s, &ARTIFACT_MUTATION, vec![stone]);
    assert!(cards_07_gone(&s, P1, &MIND_STONE));
    assert_eq!(cards_07_saprolings(&s), 2);
}

#[test]
fn cards_07_aura_mutation_makes_saprolings_unless_the_target_is_gone() {
    let base = Scenario::new()
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .hand(P0, &[AURA_MUTATION, NATURALIZE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1);
    let s = pool_for(base, P0, "{G}{W}").build();
    let anthem = cards_07_on(&s, P1, &GLORIOUS_ANTHEM);
    let after = cards_07_cast(&s, &AURA_MUTATION, vec![anthem]);
    assert!(cards_07_gone(&after, P1, &GLORIOUS_ANTHEM));
    assert_eq!(cards_07_saprolings(&after), 3);

    // The target leaves before it resolves: no Saprolings.
    let mut t = cast(
        &s,
        P0,
        &AURA_MUTATION,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
    );
    t = resolve_top(&cast(
        &t,
        P0,
        &NATURALIZE,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
    ));
    let t = resolve_stack(&t);
    assert_eq!(cards_07_saprolings(&t), 0);
}

#[test]
fn cards_07_aura_shards_may_destroy_when_your_creature_enters() {
    let base = Scenario::new()
        .battlefield(P0, &[AURA_SHARDS])
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[GRIZZLY_BEARS]);
    let s = pool_for(base, P0, "{1}{G}").build();
    let stone = cards_07_on(&s, P1, &MIND_STONE);
    let s = cards_07_cast(&s, &GRIZZLY_BEARS, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(stone)]));
    let yes = option(&s, P0, 1);
    assert!(cards_07_gone(&yes, P1, &MIND_STONE));
    let no = option(&s, P0, 0);
    assert!(!cards_07_gone(&no, P1, &MIND_STONE));
}

#[test]
fn cards_07_backlash_taps_and_damages_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BACKLASH]);
    let s = pool_for(s, P0, "{1}{B}{R}").build();
    let giant = cards_07_on(&s, P1, &HILL_GIANT);
    let after = cards_07_cast(&s, &BACKLASH, vec![giant]);
    assert!(after.object(giant).unwrap().tapped);
    assert_eq!(after.player(P1).life, 17);
    let mut tapped = s.clone();
    tapped.object_mut(giant).unwrap().tapped = true;
    assert!(
        try_cast(
            &tapped,
            P0,
            &BACKLASH,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn cards_07_blazing_specter_makes_the_damaged_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAZING_SPECTER])
        .hand(P1, &[FOREST])
        .build();
    let specter = cards_07_on(&s, P0, &BLAZING_SPECTER);
    assert!(s.has_keyword(specter, Keyword::Flying) && s.has_keyword(specter, Keyword::Haste));
    let s = resolve_stack(&hit_unblocked(&s, specter));
    let s = match s.pending {
        Some(Decision::Discard { .. }) => {
            let c = s.find_in_hand(P1, &FOREST).unwrap();
            choose(&s, P1, vec![c])
        }
        _ => s,
    };
    assert!(s.find_in_hand(P1, &FOREST).is_none());
}

#[test]
fn cards_07_captain_sisay_searches_for_a_legendary_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_SISAY])
        .library(P0, &[GRIZZLY_BEARS, REYA_DAWNBRINGER])
        .build();
    let me = cards_07_on(&s, P0, &CAPTAIN_SISAY);
    let s = cards_07_run(&s, me, "legendary", vec![]).unwrap();
    let reya = find_in_library(&s, P0, &REYA_DAWNBRINGER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // It may fail to find (701.23b).
    let none = choose(&s, P0, vec![]);
    assert!(none.find_in_hand(P0, &REYA_DAWNBRINGER).is_none());
    let found = choose(&s, P0, vec![reya]);
    assert!(found.find_in_hand(P0, &REYA_DAWNBRINGER).is_some());
}

fn cards_07_dance(hand: &[OracleId]) -> GameState {
    let mut cards = vec![CAULDRON_DANCE];
    cards.extend_from_slice(hand);
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &cards)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    pool_for(s, P0, "{4}{B}{R}").build()
}

fn cards_07_dance_cast(s: &GameState) -> GameState {
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    cards_07_cast(s, &CAULDRON_DANCE, vec![giant])
}

#[test]
fn cards_07_cauldron_dance_only_in_combat_with_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[CAULDRON_DANCE]);
    let s = pool_for(s, P0, "{4}{B}{R}").build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CAULDRON_DANCE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn cards_07_cauldron_dance_returns_one_and_sacrifices_the_other() {
    let s = cards_07_dance(&[GRIZZLY_BEARS]);
    let s = cards_07_dance_cast(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let giant = cards_07_on(&s, P0, &HILL_GIANT);
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(giant, Keyword::Haste) && s.has_keyword(bears, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn cards_07_cauldron_dance_may_put_nothing_from_hand() {
    // Declined, and with no creature card in hand at all.
    for hand in [&[GRIZZLY_BEARS][..], &[FOREST][..]] {
        let s = cards_07_dance(hand);
        let s = cards_07_dance_cast(&s);
        let s = if s.pending.is_some() {
            choose(&s, P0, vec![])
        } else {
            s
        };
        cards_07_on(&s, P0, &HILL_GIANT);
        let s = through_end_step(&s);
        assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
        assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_none());
    }
}

#[test]
fn cards_07_charging_troll_has_vigilance_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARGING_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let troll = cards_07_on(&s, P0, &CHARGING_TROLL);
    assert!(s.has_keyword(troll, Keyword::Vigilance));
    let s = cards_07_run(&s, troll, "Regenerate", vec![]).unwrap();
    let s = cards_07_cast(&s, &LIGHTNING_BOLT, vec![troll]);
    assert!(!cards_07_gone(&s, P0, &CHARGING_TROLL));
}

#[test]
fn cards_07_cinder_shade_pumps_and_throws_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDER_SHADE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let shade = cards_07_on(&s, P0, &CINDER_SHADE);
    let giant = cards_07_on(&s, P1, &HILL_GIANT);
    let s = cards_07_run(&s, shade, "+1/+1", vec![]).unwrap();
    let s = cards_07_run(&s, shade, "+1/+1", vec![]).unwrap();
    assert_eq!((s.power(shade), s.toughness(shade)), (Some(3), Some(3)));
    let s = cards_07_run(&s, shade, "Sacrifice", vec![Target::Object(giant)]).unwrap();
    assert!(cards_07_gone(&s, P1, &HILL_GIANT));
    assert!(s.find_in_graveyard(P0, &CINDER_SHADE).is_some());
}

/// The dragon connects, then its controller is asked to pay.
fn cards_07_dragon(
    dragon: OracleId,
    hand: &[OracleId],
    land: OracleId,
) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[dragon.clone(), land.clone(), land.clone(), land])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, hand)
        .build();
    let me = cards_07_on(&s, P0, &dragon);
    let lands = s
        .permanents()
        .filter(|o| o.controller == P0 && o.id != me)
        .map(|o| o.id)
        .collect();
    (resolve_stack(&hit_unblocked(&s, me)), lands)
}

const CARDS_07_HAND: &[OracleId] = &[LIGHTNING_BOLT, GIANT_GROWTH, COUNTERSPELL, DARK_RITUAL];

#[test]
fn cards_07_crosis_discards_the_chosen_color() {
    let (s, lands) = cards_07_dragon(CROSIS_THE_PURGER, CARDS_07_HAND, SWAMP);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).hand.len(), 4);
    assert!(declined.pending.is_none());
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = option(&s, P0, 3); // Red.
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P1).hand.len(), 3);
}

#[test]
fn cards_07_darigaaz_deals_damage_for_revealed_cards_of_the_color() {
    let hand = [LIGHTNING_BOLT, LIGHTNING_BOLT, GIANT_GROWTH];
    let (s, lands) = cards_07_dragon(DARIGAAZ_THE_IGNITER, &hand, MOUNTAIN);
    let life = s.player(P1).life;
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).life, life);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = resolve_stack(&option(&s, P0, 3)); // Red.
    assert_eq!(s.player(P1).life, life - 2);
    assert_eq!(s.player(P1).hand.len(), 3);
}

#[test]
fn cards_07_dromar_returns_all_creatures_of_the_color() {
    let (s, lands) = cards_07_dragon(DROMAR_THE_BANISHER, &[], ISLAND);
    let declined = pay(&s, P0, None);
    assert!(!cards_07_gone(&declined, P1, &GRIZZLY_BEARS));
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = option(&s, P0, 4); // Green.
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(!cards_07_gone(&s, P1, &HILL_GIANT));
    assert!(!cards_07_gone(&s, P0, &DROMAR_THE_BANISHER));
}

#[test]
fn cards_07_fires_of_yavimaya_grants_haste_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRES_OF_YAVIMAYA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let fires = cards_07_on(&s, P0, &FIRES_OF_YAVIMAYA);
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(cards_07_on(&s, P1, &HILL_GIANT), Keyword::Haste));
    let s = cards_07_run(&s, fires, "+2/+2", vec![Target::Object(bears)]).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::Haste));
}

#[test]
fn cards_07_rulings_on_targets_that_become_illegal() {
    // Artifact Mutation: no Saprolings if the artifact is gone.
    let s = Scenario::new()
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[ARTIFACT_MUTATION, SHATTER]);
    let s = pool_for(s, P0, "{R}{G}{1}{R}").build();
    let stone = cards_07_on(&s, P1, &MIND_STONE);
    let target = vec![Target::Object(stone)];
    let s = cast(
        &s,
        P0,
        &ARTIFACT_MUTATION,
        target.clone(),
        Payment::from_pool(),
    );
    let s = resolve_top(&cast(&s, P0, &SHATTER, target, Payment::from_pool()));
    assert_eq!(cards_07_saprolings(&resolve_stack(&s)), 0);

    // Backlash: a creature tapped in response deals no damage.
    let s = Scenario::new()
        .battlefield(P0, &[THORNSCAPE_APPRENTICE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BACKLASH]);
    let s = pool_for(s, P0, "{1}{B}{R}{W}").build();
    let giant = cards_07_on(&s, P1, &HILL_GIANT);
    let tapper = cards_07_on(&s, P0, &THORNSCAPE_APPRENTICE);
    let target = vec![Target::Object(giant)];
    let s = cast(&s, P0, &BACKLASH, target.clone(), Payment::from_pool());
    let i = ability_index(&s, tapper, "Tap target");
    let s = activate(&s, P0, tapper, i, target, Payment::from_pool()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 20);

    // Armored Guardian: shroud in response stops the spell.
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_GUARDIAN])
        .hand(P0, &[LIGHTNING_BOLT]);
    let s = pool_for(s, P0, "{R}{1}{U}{U}").build();
    let me = cards_07_on(&s, P0, &ARMORED_GUARDIAN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let i = ability_index(&s, me, "shroud");
    let s = activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.object(me).unwrap().damage, 0);
}

fn cards_08_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn cards_08_keyword(s: &GameState, id: ObjectId, k: Keyword) -> bool {
    s.characteristics(id).unwrap().has_printed_keyword(k)
}

fn cards_08_count(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| s.characteristics(o.id).unwrap().name == name)
        .count()
}

/// Activates the ability of `source` whose text contains `text`, from the
/// pool.
fn cards_08_use(
    s: &GameState,
    source: ObjectId,
    text: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, source, text);
    activate(s, P0, source, index, targets, Payment::from_pool())
}

/// Each knight, zombie and cat: the colored spell can't target it, while a
/// spell of another color can.
#[test]
fn protection_stops_only_the_named_colors() {
    for (creature, spell, cost, legal) in [
        (GALINAS_KNIGHT, LIGHTNING_BOLT, "{R}", false),
        (GALINAS_KNIGHT, UNSUMMON, "{U}", true),
        (LLANOWAR_KNIGHT, DISFIGURE, "{B}", false),
        (LLANOWAR_KNIGHT, LIGHTNING_BOLT, "{R}", true),
        (SHIVAN_ZOMBIE, SWORDS_TO_PLOWSHARES, "{W}", false),
        (SHIVAN_ZOMBIE, LIGHTNING_BOLT, "{R}", true),
        (SABERTOOTH_NISHOBA, LIGHTNING_BOLT, "{R}", false),
        (SABERTOOTH_NISHOBA, UNSUMMON, "{U}", false),
        (SABERTOOTH_NISHOBA, DISFIGURE, "{B}", true),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&spell))
            .battlefield(P1, std::slice::from_ref(&creature));
        let s = pool_for(s, P0, cost).build();
        let target = cards_08_bf(&s, P1, &creature);
        let cast = try_cast(
            &s,
            P0,
            &spell,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        assert_eq!(cast.is_ok(), legal, "{creature:?} {spell:?}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SABERTOOTH_NISHOBA])
        .build();
    let cat = cards_08_bf(&s, P0, &SABERTOOTH_NISHOBA);
    assert!(cards_08_keyword(&s, cat, Keyword::Trample));
}

#[test]
fn hanna_returns_an_artifact_or_enchantment_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HANNA_SHIPS_NAVIGATOR])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[SOL_RING]);
    let s = pool_for(s, P0, "{1}{W}{U}").build();
    let hanna = cards_08_bf(&s, P0, &HANNA_SHIPS_NAVIGATOR);
    let in_yard = |p: PlayerId, c: &OracleId| {
        s.player(p)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(c))
            .unwrap()
    };
    for bad in [in_yard(P0, &GRIZZLY_BEARS), in_yard(P1, &SOL_RING)] {
        assert!(cards_08_use(&s, hanna, "Return", vec![Target::Object(bad)]).is_err());
    }
    let ring = in_yard(P0, &SOL_RING);
    let s = resolve_top(&cards_08_use(&s, hanna, "Return", vec![Target::Object(ring)]).unwrap());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.object(hanna).unwrap().tapped);
}

/// Damage to a creature or a player gains that much life.
#[test]
fn horned_cheetah_gains_the_damage_dealt() {
    let s = Scenario::new().battlefield(P0, &[HORNED_CHEETAH]).build();
    let cat = cards_08_bf(&s, P0, &HORNED_CHEETAH);
    let s = resolve_stack(&hit_unblocked(&s, cat));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn noble_panther_gains_first_strike() {
    let s = Scenario::new().battlefield(P0, &[NOBLE_PANTHER]);
    let s = pool_for(s, P0, "{1}").build();
    let cat = cards_08_bf(&s, P0, &NOBLE_PANTHER);
    assert!(!cards_08_keyword(&s, cat, Keyword::FirstStrike));
    let s = resolve_top(&cards_08_use(&s, cat, "first strike", vec![]).unwrap());
    assert!(cards_08_keyword(&s, cat, Keyword::FirstStrike));
}

/// Domain counts basic land types, not lands.
#[test]
fn ordered_migration_makes_a_bird_per_basic_land_type() {
    for (lands, birds) in [
        (vec![], 0),
        (vec![FOREST, FOREST, ISLAND], 2),
        (vec![FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS], 5),
    ] {
        let s = Scenario::new()
            .hand(P0, &[ORDERED_MIGRATION])
            .battlefield(P0, &lands)
            .battlefield(P1, &[PLAINS]);
        let s = pool_for(s, P0, "{3}{W}{U}").build();
        let s = cast(&s, P0, &ORDERED_MIGRATION, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(cards_08_count(&s, "Bird Token"), birds);
    }
}

/// Either player's land makes one more mana of its type and deals 1 damage
/// to that player, without using the stack (rule 605.1b).
#[test]
fn overabundance_doubles_a_land_and_damages_its_player() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERABUNDANCE, FOREST, LLANOWAR_ELVES])
        .build();
    let forest = cards_08_bf(&s, P0, &FOREST);
    let s = act(&s, GameAction::activate(P0, forest, 0).build());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.player(P0).life, 19);
    // A creature isn't a land.
    let elves = cards_08_bf(&s, P0, &LLANOWAR_ELVES);
    let s = act(&s, GameAction::activate(P0, elves, 0).build());
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert_eq!(s.player(P0).life, 19);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OVERABUNDANCE])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let mountain = cards_08_bf(&s, P1, &MOUNTAIN);
    let s = act(&s, GameAction::activate(P1, mountain, 0).build());
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Both are destroyed despite a regeneration shield; a black creature is no
/// target.
#[test]
fn plague_spores_destroys_a_nonblack_creature_and_a_land() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_SPORES])
        .battlefield(P1, &[DRUDGE_SKELETONS, GRIZZLY_BEARS, FOREST]);
    let s = pool_for(s, P0, "{4}{B}{R}").build();
    let [skeletons, bears, forest] =
        [DRUDGE_SKELETONS, GRIZZLY_BEARS, FOREST].map(|c| cards_08_bf(&s, P1, &c));
    let targets = |c| vec![Target::Object(c), Target::Object(forest)];
    assert!(
        try_cast(
            &s,
            P0,
            &PLAGUE_SPORES,
            targets(skeletons),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(&s, P0, &PLAGUE_SPORES, targets(bears), Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// From the graveyard it may be paid back at your upkeep, not the
/// opponent's.
#[test]
fn pyre_zombie_returns_from_the_graveyard_in_your_upkeep() {
    let start = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .graveyard(P0, &[PYRE_ZOMBIE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&start, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_hand(P0, &PYRE_ZOMBIE).is_none());
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    assert!(paid.find_in_hand(P0, &PYRE_ZOMBIE).is_some());
}

#[test]
fn pyre_zombie_sacrifices_itself_for_two_damage() {
    let s = Scenario::new().battlefield(P0, &[PYRE_ZOMBIE]);
    let s = pool_for(s, P0, "{1}{R}{R}").build();
    let zombie = cards_08_bf(&s, P0, &PYRE_ZOMBIE);
    let s = cards_08_use(&s, zombie, "Sacrifice", vec![Target::Player(P1)]).unwrap();
    assert!(s.find_on_battlefield(P0, &PYRE_ZOMBIE).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn raging_kavu_flashes_in_with_haste() {
    let s = Scenario::new().active_player(P1).hand(P0, &[RAGING_KAVU]);
    let s = pool_for(s, P0, "{1}{R}{G}").build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &RAGING_KAVU, vec![], Payment::from_pool()));
    let kavu = cards_08_bf(&s, P0, &RAGING_KAVU);
    assert!(cards_08_keyword(&s, kavu, Keyword::Haste));
}

#[test]
fn reckless_assault_costs_mana_and_life() {
    let s = Scenario::new().battlefield(P0, &[RECKLESS_ASSAULT]);
    let s = pool_for(s, P0, "{1}").build();
    let assault = cards_08_bf(&s, P0, &RECKLESS_ASSAULT);
    let done = resolve_top(&cards_08_use(&s, assault, "damage", vec![Target::Player(P1)]).unwrap());
    assert_eq!((done.player(P0).life, done.player(P1).life), (18, 19));
    let poor = Scenario::new()
        .life(P0, 1)
        .battlefield(P0, &[RECKLESS_ASSAULT]);
    let poor = pool_for(poor, P0, "{1}").build();
    let assault = cards_08_bf(&poor, P0, &RECKLESS_ASSAULT);
    assert!(cards_08_use(&poor, assault, "damage", vec![Target::Player(P1)]).is_err());
}

/// The permanent's owner, not its controller, takes it back and discards,
/// possibly the returned card itself.
#[test]
fn recoil_returns_a_permanent_and_its_owner_discards() {
    let s = Scenario::new()
        .hand(P0, &[RECOIL])
        .hand(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS]);
    let s = pool_for(s, P0, "{1}{U}{B}").build();
    let bears = cards_08_bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &RECOIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let returned = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![returned]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

#[test]
fn reviving_vapors_takes_one_and_gains_its_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[REVIVING_VAPORS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST, ISLAND]);
    let s = pool_for(s, P0, "{2}{W}{U}").build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVIVING_VAPORS,
        vec![],
        Payment::from_pool(),
    ));
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 24);
    // Two other revealed cards and the spell.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);

    // Only the card taken counts, wherever it was among the three.
    let s = Scenario::new()
        .hand(P0, &[REVIVING_VAPORS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL]);
    let s = pool_for(s, P0, "{2}{W}{U}").build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVIVING_VAPORS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(choose(&s, P0, vec![bears]).player(P0).life, 22);
}

#[test]
fn riptide_crab_has_vigilance_and_draws_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RIPTIDE_CRAB])
        .unknown_library(P0, 1);
    let s = pool_for(s, P0, "{R}").build();
    let crab = cards_08_bf(&s, P0, &RIPTIDE_CRAB);
    assert!(cards_08_keyword(&s, crab, Keyword::Vigilance));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(crab)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Every permanent of the chosen color counts, whoever controls it.
#[test]
fn rith_makes_a_saproling_per_permanent_of_the_color() {
    let s = Scenario::new()
        .battlefield(P0, &[RITH_THE_AWAKENER, FOREST, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, HILL_GIANT])
        .build();
    let rith = cards_08_bf(&s, P0, &RITH_THE_AWAKENER);
    let s = resolve_top(&hit_unblocked(&s, rith));
    let declined = pay(&s, P0, None);
    assert_eq!(cards_08_count(&declined, "Saproling Token"), 0);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.id != rith)
        .map(|o| o.id)
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    // Green (index 4 of WUBRG): the two opposing creatures and Rith.
    let s = option(&s, P0, 4);
    assert_eq!(cards_08_count(&s, "Saproling Token"), 3);
}

#[test]
fn samite_archer_prevents_or_deals_one_damage() {
    let s = Scenario::new().battlefield(P0, &[SAMITE_ARCHER]).build();
    let archer = cards_08_bf(&s, P0, &SAMITE_ARCHER);
    let hit = resolve_top(&cards_08_use(&s, archer, "deals 1", vec![Target::Player(P1)]).unwrap());
    assert_eq!(hit.player(P1).life, 19);
    assert!(cards_08_use(&hit, archer, "Prevent", vec![Target::Player(P0)]).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[SAMITE_ARCHER, PRODIGAL_PYROMANCER])
        .build();
    let archer = cards_08_bf(&s, P0, &SAMITE_ARCHER);
    let pyro = cards_08_bf(&s, P0, &PRODIGAL_PYROMANCER);
    let s = resolve_top(&cards_08_use(&s, archer, "Prevent", vec![Target::Player(P1)]).unwrap());
    let s = resolve_top(&cards_08_use(&s, pyro, "damage", vec![Target::Player(P1)]).unwrap());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn seers_vision_is_sacrificed_to_make_a_chosen_card_discarded() {
    let s = Scenario::new()
        .battlefield(P0, &[SEERS_VISION])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let vision = cards_08_bf(&s, P0, &SEERS_VISION);
    let held = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.visible_to(held, P0));
    let s = cards_08_use(&s, vision, "Sacrifice", vec![Target::Player(P1)]).unwrap();
    assert!(s.find_on_battlefield(P0, &SEERS_VISION).is_none());
    let s = resolve_top(&s);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);

    // Only as a sorcery.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SEERS_VISION])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let vision = cards_08_bf(&s, P0, &SEERS_VISION);
    assert!(cards_08_use(&s, vision, "Sacrifice", vec![Target::Player(P1)]).is_err());
}

/// Fear: only artifact or black creatures block; combat damage to the
/// opponent may draw.
#[test]
fn sleepers_robe_grants_fear_and_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SLEEPERS_ROBE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .build();
    let bears = cards_08_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_08_bf(&s, P1, &HILL_GIANT);
    let attacking = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let blocking = to_declare_blockers(&attacking);
    assert!(try_declare_blocks(&blocking, P1, &[(giant, bears)]).is_err());
    let s = resolve_top(&hit_unblocked(&s, bears));
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), 0);
}

#[test]
fn slinking_serpent_has_forestwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[SLINKING_SERPENT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .build();
    let serpent = cards_08_bf(&s, P0, &SLINKING_SERPENT);
    let bears = cards_08_bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[serpent], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, serpent)]).is_err());
}

#[test]
fn smoldering_tar_drains_at_upkeep_and_burns_a_creature() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SMOLDERING_TAR])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    let tar = cards_08_bf(&s, P0, &SMOLDERING_TAR);
    let giant = cards_08_bf(&s, P1, &HILL_GIANT);
    assert!(
        cards_08_use(&s, tar, "Sacrifice", vec![Target::Object(giant)]).is_err(),
        "not in the upkeep"
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = resolve_top(&cards_08_use(&s, tar, "Sacrifice", vec![Target::Object(giant)]).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

fn cards_09_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_09_in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s hand"))
}

fn cards_09_run(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool()).map(|s| resolve_stack(&s))
}

fn cards_09_half(
    s: &GameState,
    p: PlayerId,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = cards_09_in_hand(s, p, card);
    try_cast_half(s, p, id, half, targets, 0)
}

#[test]
fn inv_spinal_embrace_steals_then_sacrifices_for_life() {
    let base = pool_for(
        Scenario::new()
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SPINAL_EMBRACE, WAX_WANE])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
        "{3}{U}{U}{B}{G}",
    );
    // Only during combat.
    let s = base.clone().build();
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &SPINAL_EMBRACE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = base.step(Step::BeginningOfCombat).build();
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SPINAL_EMBRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
    // The toughness it had when sacrificed: 2 + 2.
    let s = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &WAX_WANE,
            SplitHalf::Left,
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn inv_spinal_embrace_refuses_your_own_creature_and_gives_nothing_if_it_left() {
    let s = pool_for(
        Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[LLANOWAR_ELVES])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SPINAL_EMBRACE, STAND_DELIVER]),
        P0,
        "{3}{U}{U}{U}{B}{2}",
    )
    .build();
    let elves = cards_09_on(&s, P0, &LLANOWAR_ELVES);
    assert!(
        try_cast(
            &s,
            P0,
            &SPINAL_EMBRACE,
            vec![Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SPINAL_EMBRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // Returned to its owner's hand before the end step: nothing to sacrifice.
    let s = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &STAND_DELIVER,
            SplitHalf::Right,
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn inv_stalking_assassin_taps_then_destroys() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[STALKING_ASSASSIN])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
        "{6}{U}{B}",
    )
    .build();
    let assassin = cards_09_on(&s, P0, &STALKING_ASSASSIN);
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    // An untapped creature can't be destroyed.
    assert!(cards_09_run(&s, assassin, "Destroy", vec![Target::Object(bears)]).is_err());
    let tapped = cards_09_run(&s, assassin, "Tap target", vec![Target::Object(bears)]).unwrap();
    assert!(tapped.object(bears).unwrap().tapped);
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[STALKING_ASSASSIN])
            .battlefield_tapped(P1, &[GRIZZLY_BEARS]),
        P0,
        "{3}{B}",
    )
    .build();
    let assassin = cards_09_on(&s, P0, &STALKING_ASSASSIN);
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_09_run(&s, assassin, "Destroy", vec![Target::Object(bears)]).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn inv_sterling_grove_shrouds_other_enchantments_and_tutors() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[STERLING_GROVE, GLORIOUS_ANTHEM])
            .battlefield(P1, &[GLORIOUS_ANTHEM])
            .library(P0, &[FOREST, PACIFISM, PLAINS]),
        P0,
        "{1}",
    )
    .build();
    let grove = cards_09_on(&s, P0, &STERLING_GROVE);
    let mine = cards_09_on(&s, P0, &GLORIOUS_ANTHEM);
    let theirs = cards_09_on(&s, P1, &GLORIOUS_ANTHEM);
    assert!(s.has_keyword(mine, Keyword::Shroud));
    assert!(!s.has_keyword(grove, Keyword::Shroud));
    assert!(!s.has_keyword(theirs, Keyword::Shroud));
    let s = cards_09_run(&s, grove, "Search", vec![]).unwrap();
    // The search may fail to find.
    assert!(choose(&s, P0, vec![]).pending.is_none());
    let pacifism = find_in_library(&s, P0, &PACIFISM).unwrap();
    let s = choose(&s, P0, vec![pacifism]);
    let library = &s.player(P0).library;
    let top = *library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(PACIFISM));
    assert!(s.find_on_battlefield(P0, &STERLING_GROVE).is_none());
}

fn cards_09_treva_hits() -> GameState {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TREVA_THE_RENEWER, LLANOWAR_ELVES, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let treva = cards_09_on(&s, P0, &TREVA_THE_RENEWER);
    let s = hit_unblocked(&s, treva);
    resolve_stack(&s)
}

#[test]
fn inv_treva_gains_life_for_each_permanent_of_the_color() {
    let s = cards_09_treva_hits();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(PLAINS))
        .map(|o| o.id)
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    // Green (the last color): Treva, the Elves and the opponent's Bears.
    let s = option(&s, P0, 4);
    assert_eq!(s.player(P0).life, 23);
    let s = cards_09_treva_hits();
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.pending.is_none());
}

#[test]
fn inv_tsabo_tavoc_destroys_only_legendary_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[TSABO_TAVOC])
            .battlefield(P1, &[TREVA_THE_RENEWER, GRIZZLY_BEARS, MOX_AMBER]),
        P0,
        "{B}{B}",
    )
    .build();
    let tsabo = cards_09_on(&s, P0, &TSABO_TAVOC);
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let mox = cards_09_on(&s, P1, &MOX_AMBER);
    let treva = cards_09_on(&s, P1, &TREVA_THE_RENEWER);
    assert!(cards_09_run(&s, tsabo, "Destroy", vec![Target::Object(bears)]).is_err());
    assert!(cards_09_run(&s, tsabo, "Destroy", vec![Target::Object(mox)]).is_err());
    let s = cards_09_run(&s, tsabo, "Destroy", vec![Target::Object(treva)]).unwrap();
    assert!(s.find_on_battlefield(P1, &TREVA_THE_RENEWER).is_none());
}

#[test]
fn inv_tsabo_tavoc_has_protection_from_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TSABO_TAVOC])
        .battlefield(P1, &[TREVA_THE_RENEWER, AIR_ELEMENTAL])
        .build();
    let tsabo = cards_09_on(&s, P0, &TSABO_TAVOC);
    let treva = cards_09_on(&s, P1, &TREVA_THE_RENEWER);
    let elemental = cards_09_on(&s, P1, &AIR_ELEMENTAL);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[tsabo], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(treva, tsabo)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(elemental, tsabo)]).is_ok());
}

#[test]
fn inv_undermine_counters_and_its_controller_loses_life() {
    let s = pool_for(
        pool_for(
            Scenario::new()
                .hand(P0, &[GRIZZLY_BEARS])
                .hand(P1, &[UNDERMINE]),
            P0,
            "{1}{G}",
        ),
        P1,
        "{U}{U}{B}",
    )
    .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &UNDERMINE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn inv_urborg_drake_has_to_attack() {
    let s = Scenario::new().battlefield(P0, &[URBORG_DRAKE]).build();
    let drake = cards_09_on(&s, P0, &URBORG_DRAKE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[drake], P1);
    assert!(s.object(drake).unwrap().tapped);
}

#[test]
fn inv_vicious_kavu_gets_two_power_when_it_attacks() {
    let s = Scenario::new().battlefield(P0, &[VICIOUS_KAVU]).build();
    let kavu = cards_09_on(&s, P0, &VICIOUS_KAVU);
    let s = to_declare_attackers(&s);
    let s = resolve_stack(&attack(&s, P0, &[kavu], P1));
    assert_eq!((s.power(kavu), s.toughness(kavu)), (Some(4), Some(2)));
}

#[test]
fn inv_vile_consumption_makes_each_player_pay_life_in_their_own_upkeep() {
    let base = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[VILE_CONSUMPTION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3);
    let at_upkeep = || {
        let s = base.clone().build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = pay(&at_upkeep(), P1, Some(Payment::default()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = pay(&at_upkeep(), P1, None);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn inv_protection_creatures_cant_be_targeted_by_their_color() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[VODALIAN_ZOMBIE, YAVIMAYA_BARBARIAN])
            .hand(P0, &[WAX_WANE, STAND_DELIVER]),
        P0,
        "{G}{U}{2}{W}",
    )
    .build();
    let zombie = cards_09_on(&s, P0, &VODALIAN_ZOMBIE);
    let elf = cards_09_on(&s, P0, &YAVIMAYA_BARBARIAN);
    let wax = |t| cards_09_half(&s, P0, &WAX_WANE, SplitHalf::Left, vec![Target::Object(t)]);
    let deliver = |t| {
        cards_09_half(
            &s,
            P0,
            &STAND_DELIVER,
            SplitHalf::Right,
            vec![Target::Object(t)],
        )
    };
    assert!(wax(zombie).is_err());
    assert!(wax(elf).is_ok());
    assert!(deliver(elf).is_err());
    assert!(deliver(zombie).is_ok());
}

#[test]
fn inv_voracious_cobra_destroys_what_it_damages() {
    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_COBRA])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let cobra = cards_09_on(&s, P0, &VORACIOUS_COBRA);
    let wurm = cards_09_on(&s, P1, &CRAW_WURM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[cobra], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, wurm, cobra);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // First strike: the Wurm is gone before it would deal damage.
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
    assert!(s.find_on_battlefield(P0, &VORACIOUS_COBRA).is_some());
}

#[test]
fn inv_wings_of_hope_pumps_and_gives_flying() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[WINGS_OF_HOPE]),
        P0,
        "{W}{U}",
    )
    .build();
    let bears = cards_09_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &WINGS_OF_HOPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn inv_yavimaya_kavu_counts_red_and_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[YAVIMAYA_KAVU, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let kavu = cards_09_on(&s, P0, &YAVIMAYA_KAVU);
    // Red: itself and the Piker. Green: itself, the Bears and the Elves.
    assert_eq!((s.power(kavu), s.toughness(kavu)), (Some(2), Some(3)));
}

#[test]
fn inv_stand_prevents_and_deliver_returns() {
    let base = pool_for(
        Scenario::new()
            .battlefield(P0, &[AIR_ELEMENTAL])
            .battlefield(P1, &[FOREST])
            .hand(P0, &[STAND_DELIVER, LIGHTNING_BOLT]),
        P0,
        "{W}{U}{R}{2}",
    );
    let s = base.clone().build();
    let elemental = cards_09_on(&s, P0, &AIR_ELEMENTAL);
    let s = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &STAND_DELIVER,
            SplitHalf::Left,
            vec![Target::Object(elemental)],
        )
        .unwrap(),
    );
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(elemental).unwrap().damage, 1);
    let s = base.build();
    let forest = cards_09_on(&s, P1, &FOREST);
    let s = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &STAND_DELIVER,
            SplitHalf::Right,
            vec![Target::Object(forest)],
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

#[test]
fn inv_spite_counters_only_noncreature_and_malice_kills_nonblack() {
    let s = pool_for(
        pool_for(
            Scenario::new()
                .battlefield(P1, &[GRIZZLY_BEARS, VODALIAN_ZOMBIE])
                .hand(P0, &[SPITE_MALICE]),
            P0,
            "{3}{B}",
        ),
        P1,
        "{1}{G}",
    )
    .build();
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let zombie = cards_09_on(&s, P1, &VODALIAN_ZOMBIE);
    let malice = |t| {
        cards_09_half(
            &s,
            P0,
            &SPITE_MALICE,
            SplitHalf::Right,
            vec![Target::Object(t)],
        )
    };
    assert!(malice(zombie).is_err());
    let s = resolve_stack(&malice(bears).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = pool_for(
        pool_for(
            Scenario::new()
                .hand(P0, &[GRIZZLY_BEARS, DIVINATION])
                .hand(P1, &[SPITE_MALICE]),
            P0,
            "{3}{G}{U}",
        ),
        P1,
        "{3}{U}",
    )
    .build();
    let spite = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let spell = spell_at(&s, 0);
        cards_09_half(
            &s,
            P1,
            &SPITE_MALICE,
            SplitHalf::Left,
            vec![Target::Object(spell)],
        )
    };
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(spite(&creature).is_err());
    let sorcery = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let after = resolve_stack(&spite(&sorcery).unwrap());
    assert!(after.stack.is_empty());
    assert!(after.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn inv_pain_discards_and_suffering_destroys_a_land() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[FOREST])
            .hand(P0, &[PAIN_SUFFERING])
            .hand(P1, &[GRIZZLY_BEARS]),
        P0,
        "{B}",
    )
    .build();
    let t = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &PAIN_SUFFERING,
            SplitHalf::Left,
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[FOREST])
            .hand(P0, &[PAIN_SUFFERING]),
        P0,
        "{3}{R}",
    )
    .build();
    let forest = cards_09_on(&s, P1, &FOREST);
    let s = resolve_stack(
        &cards_09_half(
            &s,
            P0,
            &PAIN_SUFFERING,
            SplitHalf::Right,
            vec![Target::Object(forest)],
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

#[test]
fn inv_wane_destroys_an_enchantment_only() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS])
            .hand(P0, &[WAX_WANE]),
        P0,
        "{W}",
    )
    .build();
    let anthem = cards_09_on(&s, P1, &GLORIOUS_ANTHEM);
    let bears = cards_09_on(&s, P1, &GRIZZLY_BEARS);
    let wane = |t| cards_09_half(&s, P0, &WAX_WANE, SplitHalf::Right, vec![Target::Object(t)]);
    assert!(wane(bears).is_err());
    let s = resolve_stack(&wane(anthem).unwrap());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
}

use mtg_engine::turn::Step;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

// ----- Barrin's Spite -----

/// Their controller sacrifices one of the two and the other goes to its
/// owner's hand.
#[test]
fn barrins_spite_sacrifices_one_and_returns_the_other() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{B}")
        .hand(P0, &[BARRINS_SPITE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, GIANT_SPIDER])
        .build();
    let on = |p, c: &OracleId| choices_on(&s, p, c);
    let (bears, giant) = (on(P1, &GRIZZLY_BEARS), on(P1, &HILL_GIANT));
    let angel = on(P0, &SERRA_ANGEL);
    let split = vec![Target::Object(bears), Target::Object(angel)];
    assert!(try_cast(&s, P0, &BARRINS_SPITE, split, Payment::from_pool()).is_err());
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let s = choices_cast(&s, &BARRINS_SPITE, both);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GIANT_SPIDER).is_some());
}

/// Ruling: with one target no longer legal, the other is sacrificed.
#[test]
fn barrins_spite_with_one_legal_target_sacrifices_it() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{B}")
        .hand(P0, &[BARRINS_SPITE])
        .hand(P1, &[UNSUMMON])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
        .build();
    let on = |c: &OracleId| choices_on(&s, P1, c);
    let (bears, giant, island) = (on(&GRIZZLY_BEARS), on(&HILL_GIANT), on(&ISLAND));
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let s = cast(&s, P0, &BARRINS_SPITE, both, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let bounce = vec![Target::Object(bears)];
    let s = cast(&s, P1, &UNSUMMON, bounce, Payment::tap(&[island]));
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Aether Rift -----

/// P0's upkeep trigger resolved with this one card in hand.
fn choices_rift(card: OracleId, life: i32) -> GameState {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::Untap)
        .life(P1, life)
        .battlefield(P0, &[AETHER_RIFT])
        .hand(P0, &[card])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    resolve_top(&s)
}

/// Rulings: the creature card is discarded, then each player in turn order
/// may pay 5 life; if none does, it returns.
#[test]
fn aether_rift_returns_the_creature_unless_a_player_pays() {
    let s = choices_rift(GRIZZLY_BEARS, 20);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = pay(&s, P0, None);
    let declined = pay(&s, P1, None);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let paid = pay(&s, P1, Some(Payment::default()));
    assert!(paid.pending.is_none());
    assert_eq!(paid.player(P1).life, 15);
    assert!(paid.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn aether_rift_asks_nothing_about_a_noncreature_card() {
    let s = choices_rift(SOL_RING, 20);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Kangee, Aerie Keeper: X feather counters if kicked with {X}{2}; each
/// gives other Birds +1/+1, an opponent's too, not Kangee.
#[test]
fn costs_kangee_feathers() {
    let run = |payment: Payment, x: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[BIRDS_OF_PARADISE, BEAR_CUB])
            .battlefield(P1, &[BIRDS_OF_PARADISE])
            .hand(P0, &[KANGEE_AERIE_KEEPER])
            .mana(P0, ManaType::White, 4)
            .mana(P0, ManaType::Blue, 5)
            .build();
        let s = resolve_stack(&cast_x(&s, P0, &KANGEE_AERIE_KEEPER, vec![], x, payment));
        let at = |p, c: &OracleId| costs_pt(&s, s.find_on_battlefield(p, c).unwrap());
        assert_eq!(at(P0, &KANGEE_AERIE_KEEPER), (2, 2));
        assert_eq!(at(P0, &BEAR_CUB), (2, 2));
        assert_eq!(at(P0, &BIRDS_OF_PARADISE), at(P1, &BIRDS_OF_PARADISE));
        (at(P0, &BIRDS_OF_PARADISE), s.player(P0).mana_pool.total())
    };
    assert_eq!(run(Payment::from_pool(), 0), ((0, 1), 5));
    assert_eq!(run(kicked(&[]), 3), ((3, 4), 0));
    assert_eq!(run(kicked(&[]), 0), ((0, 1), 3));
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn lands_of(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .filter(|id| s.characteristics(*id).unwrap().is_land())
        .collect()
}

#[test]
fn hunting_kavu_exiles_itself_and_an_attacker_without_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HUNTING_KAVU, MOUNTAIN, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL, HILL_GIANT])
        .build();
    let kavu = on_battlefield(&s, P0, &HUNTING_KAVU);
    let [bears, bird, giant] =
        [GRIZZLY_BEARS, AIR_ELEMENTAL, HILL_GIANT].map(|c| on_battlefield(&s, P1, &c));
    let s = act(&attack(&s, P1, &[bears, bird], P0), GameAction::pass(P1));
    let i = ability_index(&s, kavu, "Exile");
    let mana = Payment::tap(&lands_of(&s, P0));
    let hunt = |target| activate(&s, P0, kavu, i, vec![Target::Object(target)], mana.clone());
    assert!(hunt(bird).is_err(), "it flies");
    assert!(hunt(giant).is_err(), "it isn't attacking");
    let s = resolve_top(&hunt(bears).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Ruling: a target that's illegal as it resolves is neither sacrificed nor
/// returned; the other one must be sacrificed.
#[test]
fn barrins_spite_leaves_an_illegal_target_alone() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{B}")
        .hand(P0, &[BARRINS_SPITE])
        .battlefield(P1, &[ARMORED_GUARDIAN, HILL_GIANT])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let (guardian, giant) = (
        choices_on(&s, P1, &ARMORED_GUARDIAN),
        choices_on(&s, P1, &HILL_GIANT),
    );
    for both in [[guardian, giant], [giant, guardian]] {
        let s = cast(
            &s,
            P0,
            &BARRINS_SPITE,
            both.map(Target::Object).to_vec(),
            Payment::from_pool(),
        );
        let s = act(&s, GameAction::pass(P0));
        let i = ability_index(&s, guardian, "shroud");
        let s =
            resolve_stack(&activate(&s, P1, guardian, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.pending.is_none());
        assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
        assert!(s.find_on_battlefield(P1, &ARMORED_GUARDIAN).is_some());
    }
}

/// Rules 701.21a / 603.7c: whoever controls the creature from hand at the
/// end step sacrifices it, and the other goes back to its owner's hand from
/// under another player's control, but not from the graveyard.
#[test]
fn cauldron_dance_after_the_creatures_changed_sides() {
    let s = cards_07_dance_cast(&cards_07_dance(&[GRIZZLY_BEARS]));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let giant = cards_07_on(&s, P0, &HILL_GIANT);
    let bears = cards_07_on(&s, P0, &GRIZZLY_BEARS);
    let mut stolen = s.clone();
    for id in [giant, bears] {
        let o = stolen.object_mut(id).unwrap();
        o.controller = P1;
        o.base_controller = Some(P1);
    }
    let end = through_end_step(&stolen);
    assert!(end.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(end.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let mut dying = s;
    dying.object_mut(giant).unwrap().damage = 3;
    let end = through_end_step(&dying);
    assert!(end.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(end.find_in_hand(P0, &HILL_GIANT).is_none());
}

/// Ruling: a copy of a kicked spell is kicked too, with the same X.
#[test]
fn kangee_copied_on_the_stack_has_feathers_too() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRDS_OF_PARADISE])
        .hand(P0, &[KANGEE_AERIE_KEEPER, DOUBLE_MAJOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_x(&s, P0, &KANGEE_AERIE_KEEPER, vec![], 2, kicked(&[]));
    let spell = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &DOUBLE_MAJOR,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let birds = s.find_on_battlefield(P0, &BIRDS_OF_PARADISE).unwrap();
    assert_eq!(costs_pt(&s, birds), (4, 5));
}

/// Rule 608.2h: the mana value it had on the battlefield, as a copy.
#[test]
fn artifact_mutation_counts_a_copys_mana_value() {
    let s = pool_for(Scenario::new(), P0, "{R}{G}{3}")
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[ARTIFACT_MUTATION, SCULPTING_STEEL])
        .build();
    let stone = cards_07_on(&s, P1, &MIND_STONE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTING_STEEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![stone]);
    let steel = s.permanents().find(|o| o.controller == P0).unwrap().id;
    let s = cards_07_cast(&s, &ARTIFACT_MUTATION, vec![steel]);
    assert_eq!(cards_07_saprolings(&s), 2);
}

/// Rules 106.12a / 605.3b: a land that produced two types: its player
/// chooses which one is added, and is dealt 1 damage once.
#[test]
fn overabundance_adds_a_type_of_the_players_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERABUNDANCE, AZORIUS_CHANCERY])
        .build();
    let land = cards_08_bf(&s, P0, &AZORIUS_CHANCERY);
    let index = queries::mana_sources(&s, P0)[0].ability;
    let tap = |choice| {
        apply(
            &s,
            GameAction::activate(P0, land, index)
                .mana_choice(choice)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(tap(None).is_err());
    let s = tap(Some(ManaType::Blue)).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Rule 603.4: exiled in response, the ability does nothing: nothing is
/// asked for.
#[test]
fn pyre_zombie_no_longer_in_the_graveyard_asks_for_nothing() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .graveyard(P0, &[PYRE_ZOMBIE])
        .battlefield(P0, &[TORMODS_CRYPT, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let crypt = cards_08_bf(&s, P0, &TORMODS_CRYPT);
    let s = resolve_top(&cards_08_use(&s, crypt, "Exile", vec![Target::Player(P0)]).unwrap());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

/// Dueling Grounds: one creature attacks and one blocks, whoever controls them; a block
/// of two attackers by one creature is still one creature.
#[test]
fn dueling_grounds_allows_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DUELING_GROUNDS])
        .battlefield(P0, &[GRIZZLY_BEARS; 2])
        .battlefield(P1, &[HILL_GIANT; 2])
        .build();
    let s = to_declare_attackers(&s);
    let of = |p, name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let (bears, giants) = (of(P0, "Grizzly Bears"), of(P1, "Hill Giant"));
    assert!(try_declare_attack(&s, P0, &bears, P1).is_err());
    let s = to_declare_blockers(&attack(&s, P0, &bears[..1], P1));
    let blocks: Vec<_> = giants.iter().map(|g| (*g, bears[0])).collect();
    assert!(try_declare_blocks(&s, P1, &blocks).is_err());
    assert!(try_declare_blocks(&s, P1, &blocks[..1]).is_ok());
}

#[test]
fn meteor_storm_needs_two_cards_to_discard() {
    let shoot = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[METEOR_STORM])
            .hand(P0, hand)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Green, 2)
            .build();
        let storm = s.find_on_battlefield(P0, &METEOR_STORM).unwrap();
        activate(
            &s,
            P0,
            storm,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(shoot(&[FOREST]).is_err());
    let s = shoot(&[FOREST, SWAMP, ISLAND]).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}
